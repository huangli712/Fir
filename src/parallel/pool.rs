//
// Project : Fir (西湖)
// File    : src/parallel/pool.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the pool of the threads the parallel loops run on
//

#![allow(unsafe_code)]

use std::any::Any;
use std::collections::VecDeque;
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, Once, PoisonError};
use std::thread::{Builder, Thread};

use std::mem::transmute;
use std::panic::{catch_unwind, resume_unwind};
use std::thread::{available_parallelism, current, park};

/// A job of the pool: a closure that may borrow the data of its submitter,
/// which waits for the job before it returns.
type Job = Box<dyn FnOnce() + Send + 'static>;

/// The pool of the process: its threads are started by the first loop that
/// needs more than one worker and never stop.
static POOL: Pool = Pool {
    queue: Mutex::new(VecDeque::new()),
    ready: Condvar::new(),
};

/// Whether the threads of the pool have been started.
static STARTED: Once = Once::new();

/// A job in the queue: the closure and the submission it belongs to.
struct Queued {
    /// The closure to run.
    run: Job,

    /// The submission of the job, counted as finished once the closure has
    /// run.
    ticket: Arc<Ticket>,
}

/// The queue of the jobs, shared by the whole process.
struct Pool {
    /// The jobs to run, the first pushed the first taken.
    queue: Mutex<VecDeque<Queued>>,

    /// The condition the threads of the pool wait on for a job.
    ready: Condvar,
}

impl Pool {
    /// Takes the first job of the queue, if there is one.
    fn take(&self) -> Option<Queued> {
        self.queue
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front()
    }
}

/// What the submitter of jobs holds until they have finished.
struct Ticket {
    /// The number of the jobs not finished yet.
    left: AtomicUsize,

    /// The thread of the submitter, woken when the last job has finished.
    thread: Thread,

    /// The panic of a job, for the submitter to resume.
    panic: Mutex<Option<Box<dyn Any + Send>>>,
}

impl Ticket {
    /// Counts the job as finished and wakes the submitter when it was the
    /// last, keeping the panic of the job for it.
    ///
    /// `outcome` is what the job returned: its panic, or nothing.
    fn finish(&self, outcome: Result<(), Box<dyn Any + Send>>) {
        if let Err(payload) = outcome {
            let mut panic = self.panic.lock().unwrap_or_else(PoisonError::into_inner);
            if panic.is_none() {
                *panic = Some(payload);
            }
        }
        if self.left.fetch_sub(1, Ordering::AcqRel) == 1 {
            self.thread.unpark();
        }
    }
}

/// The submission of a caller: its drop waits for the jobs, so that they
/// never outlive the data they borrow, whatever the caller does.
struct Waiting(Arc<Ticket>);

impl Waiting {
    /// Waits for the jobs and resumes the panic of one of them.
    fn wait(&self) {
        self.join();
        let payload = self
            .0
            .panic
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(payload) = payload {
            resume_unwind(payload);
        }
    }

    /// Waits for the jobs, taking the jobs of the queue meanwhile.
    fn join(&self) {
        let ticket = &self.0;
        while ticket.left.load(Ordering::Acquire) != 0 {
            // parks only when the queue is empty: a job pushed meanwhile
            // is taken by the thread that pushed it, or by a thread of the
            // pool, woken by the push
            match POOL.take() {
                Some(job) => execute(job),
                None => park(),
            }
        }
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        self.join();
    }
}

/// The threads available to the loops: one per processor the process may
/// run on, at least one. The pool starts that many threads.
pub fn available_threads() -> usize {
    available_parallelism().map_or(1, usize::from)
}

/// Runs `own` on the calling thread and the closures `jobs` on the pool,
/// and returns once every job has finished.
///
/// `jobs` are the closures to run on the threads of the pool and `own` the
/// work of the calling thread, started once the jobs are pushed. A thread
/// that waits for its jobs takes the jobs of the queue itself, so a job
/// may call this function. A job that panics is counted as finished, and
/// its panic is resumed by the calling thread once every job has finished.
pub(super) fn run<'a>(jobs: Vec<Box<dyn FnOnce() + Send + 'a>>, own: impl FnOnce()) {
    let waiting = Waiting(submit(jobs));
    own();
    waiting.wait();
}

/// Pushes the jobs to the queue of the pool and returns the ticket of the
/// submission.
///
/// `jobs` are the closures to push, which borrow the data of the caller.
fn submit<'a>(jobs: Vec<Box<dyn FnOnce() + Send + 'a>>) -> Arc<Ticket> {
    STARTED.call_once(start);
    let ticket = Arc::new(Ticket {
        left: AtomicUsize::new(jobs.len()),
        thread: current(),
        panic: Mutex::new(None),
    });
    let mut queue = POOL.queue.lock().unwrap_or_else(PoisonError::into_inner);
    for run in jobs {
        // SAFETY: the closure borrows the data of the caller of `run`,
        // which lives until `run` returns, and `run` returns only once
        // `left` has reached zero, which happens in `execute` after the
        // closure and its captures are dropped: no borrowed data is
        // touched after the wait.
        let run = unsafe { transmute::<Box<dyn FnOnce() + Send + 'a>, Job>(run) };
        queue.push_back(Queued {
            run,
            ticket: Arc::clone(&ticket),
        });
    }
    drop(queue);
    POOL.ready.notify_all();
    ticket
}

/// Starts the threads of the pool, one per available processor.
fn start() {
    let threads = available_threads();
    for i in 0..threads {
        // a thread that fails to start leaves a smaller pool: the jobs
        // still run, on the threads left and on the submitters
        let _ = Builder::new().name(format!("fir-pool-{i}")).spawn(worker);
    }
}

/// The loop of a thread of the pool: the jobs of the queue, one at a time,
/// blocking on the condition of the pool while there is none.
fn worker() {
    loop {
        execute(next_job());
    }
}

/// Runs the closure of the job and counts the job as finished, keeping a
/// panic of the closure for its submitter.
///
/// `job` is the job to run.
fn execute(job: Queued) {
    // the captures of the closure are dropped by the call, before the job
    // counts as finished
    let outcome = catch_unwind(AssertUnwindSafe(job.run));
    job.ticket.finish(outcome);
}

/// The first job of the queue, the first pushed: the thread waits on the
/// condition of the pool until there is one.
fn next_job() -> Queued {
    let mut queue = POOL.queue.lock().unwrap_or_else(PoisonError::into_inner);
    loop {
        if let Some(job) = queue.pop_front() {
            return job;
        }
        queue = POOL
            .ready
            .wait(queue)
            .unwrap_or_else(PoisonError::into_inner);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// At least one thread is available to the loops.
    #[test]
    fn available_threads_is_at_least_one() {
        assert!(available_threads() >= 1);
    }
}
