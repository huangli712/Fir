//
// Project : Fir (西湖)
// File    : src/parallel/chunk.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the parallel loop over the chunks of a slice
//

use std::any::Any;
use std::ops::Range;
use std::panic::AssertUnwindSafe;
use std::sync::{Mutex, PoisonError};

use std::panic::{catch_unwind, resume_unwind};

use crate::parallel::pool::run;

/// The chunks a loop of the queue form cuts per worker: the workers take
/// them as they become free, so the longest worker exceeds the mean by
/// less than one chunk.
const CHUNKS_PER_WORKER: usize = 8;

/// The number of workers of a loop over `len` items: the smallest of
/// `threads` and `len`, and at least one.
///
/// `threads` is the number of the threads the loop may use and `len` the
/// number of the items.
pub fn n_workers(threads: usize, len: usize) -> usize {
    threads.max(1).min(len.max(1))
}

/// The contiguous chunks of `0..len`, one per worker: the first
/// `len mod n` carry one item more, with `n` the number of workers.
///
/// `threads` is the number of the threads the loop may use and `len` the
/// number of the items.
pub fn chunks(threads: usize, len: usize) -> Vec<Range<usize>> {
    partition(n_workers(threads, len), len)
}

/// The chunks the workers of the queue form pull from:
/// `CHUNKS_PER_WORKER` per worker, at most one per item.
fn pulled(threads: usize, len: usize) -> Vec<Range<usize>> {
    partition(CHUNKS_PER_WORKER * n_workers(threads, len), len)
}

/// The contiguous chunks of `0..len`, `n` of them: the first `len mod n`
/// carry one item more.
fn partition(n: usize, len: usize) -> Vec<Range<usize>> {
    let n = n.max(1).min(len.max(1));
    let (size, more) = (len / n, len % n);
    let mut start = 0;
    (0..n)
        .map(|i| {
            let s = size + usize::from(i < more);
            let r = start..start + s;
            start += s;
            r
        })
        .collect()
}

/// The chunks of `ranges` in `states` on a queue, the first of them on
/// the top: disjoint borrowings of the items, handed out one at a time.
fn queue_of<'a, T>(ranges: &[Range<usize>], states: &'a mut [T]) -> Vec<(usize, &'a mut [T])> {
    let mut queue = Vec::with_capacity(ranges.len());
    let mut rest = states;
    for range in ranges.iter().rev() {
        let (head, tail) = rest.split_at_mut(range.start);
        queue.push((range.start, tail));
        rest = head;
    }
    queue
}

/// The panic of the first chunk that panicked in the order of the items,
/// for the caller to resume once every chunk has run.
#[derive(Default)]
struct Panics(Mutex<Option<(usize, Box<dyn Any + Send>)>>);

impl Panics {
    /// Keeps the panic of the chunk at `start`, unless a chunk before it
    /// panicked already.
    ///
    /// `start` is the first item of the chunk and `payload` its panic.
    fn keep(&self, start: usize, payload: Box<dyn Any + Send>) {
        let mut first = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if first.as_ref().is_none_or(|(s, _)| start < *s) {
            *first = Some((start, payload));
        }
    }

    /// Takes the panic kept, if a chunk panicked.
    fn take(&self) -> Option<Box<dyn Any + Send>> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
            .map(|(_, payload)| payload)
    }
}

/// Runs the closure on one chunk, and returns whether it panicked: the
/// panic goes to `panics`.
///
/// `f` is the closure, `start` the first item of the chunk, `chunk` the
/// part of `states` that starts there, `workspace` the workspace of the
/// worker and `panics` where the panic goes.
fn step<F, T, W>(f: &F, start: usize, chunk: &mut [T], workspace: &mut W, panics: &Panics) -> bool
where
    F: Fn(usize, &mut [T], &mut W),
{
    match catch_unwind(AssertUnwindSafe(|| f(start, chunk, workspace))) {
        Ok(()) => false,
        Err(payload) => {
            panics.keep(start, payload);
            true
        }
    }
}

/// The loop of a worker: the chunks of the queue until it is empty, each
/// with the workspace of the worker; the loop ends with the chunk that
/// panics, its panic going to `panics`.
fn pull<F, T: Send, W: Send>(
    queue: &Mutex<Vec<(usize, &mut [T])>>,
    f: &F,
    workspace: &mut W,
    panics: &Panics,
) where
    F: Fn(usize, &mut [T], &mut W) + Sync + Send,
{
    loop {
        let next = queue.lock().unwrap().pop();
        let Some((start, chunk)) = next else {
            break;
        };
        if step(f, start, chunk, workspace, panics) {
            break;
        }
    }
}

/// [`for_chunks_with`] whose work may fail: `f` returns the failure of
/// its chunk, and the failure of the first failing chunk in the order of
/// the items is returned once every chunk has run; the other chunks are
/// not interrupted.
///
/// `threads` is the number of the threads the loop may use, `states` the
/// items of the loop, `workspaces` one workspace per worker and `f` the
/// fallible closure. A single worker runs inline, without a thread;
/// otherwise the closure runs on the calling thread and on the threads of
/// a pool shared by the whole process.
///
/// # Panics
///
/// Panics when `workspaces` holds fewer than `n_workers(threads,
/// states.len())` elements.
pub fn try_for_chunks_with<T: Send, W: Send, E: Send>(
    threads: usize,
    states: &mut [T],
    workspaces: &mut [W],
    f: impl Fn(usize, &mut [T], &mut W) -> Result<(), E> + Sync + Send,
) -> Result<(), E> {
    let failure = Mutex::new(None);
    for_chunks_with(threads, states, workspaces, |start, chunk, workspace| {
        if let Err(err) = f(start, chunk, workspace) {
            let mut first = failure.lock().unwrap();
            if first.as_ref().is_none_or(|(s, _)| start < *s) {
                *first = Some((start, err));
            }
        }
    });
    match failure.into_inner().unwrap() {
        Some((_, err)) => Err(err),
        None => Ok(()),
    }
}

/// Runs `f(start, chunk, workspace)` for every chunk of `states`.
///
/// `threads` is the number of the threads the loop may use, `states` the
/// items of the loop, `workspaces` one workspace per worker and `f` the
/// closure. The items are cut into `CHUNKS_PER_WORKER` chunks per worker,
/// disjoint and in the order of the items, and `chunk` is the part of
/// `states` that starts at the item `start`. A worker takes a chunk as
/// soon as it is free, with the workspace of its index; a single worker
/// runs inline, without a thread. Otherwise the closure runs on the
/// calling thread and on the threads of a pool shared by the whole
/// process.
///
/// # Panics
///
/// Panics when `workspaces` holds fewer than `n_workers(threads,
/// states.len())` elements. The panic of a chunk is resumed here once
/// every chunk has run: the one of the first chunk in the order of the
/// items when several panicked.
pub fn for_chunks_with<T: Send, W: Send>(
    threads: usize,
    states: &mut [T],
    workspaces: &mut [W],
    f: impl Fn(usize, &mut [T], &mut W) + Sync + Send,
) {
    let workers = n_workers(threads, states.len());
    assert!(
        workspaces.len() >= workers,
        "for_chunks_with: one workspace per worker"
    );
    let workspaces = &mut workspaces[..workers];
    if workers == 1 {
        f(0, states, &mut workspaces[0]);
        return;
    }
    let f = &f;
    let queue = Mutex::new(queue_of(&pulled(threads, states.len()), states));
    let (spawned, calling) = workspaces.split_at_mut(workers - 1);
    let panics = Panics::default();
    let jobs: Vec<Box<dyn FnOnce() + Send>> = spawned
        .iter_mut()
        .map(|workspace| {
            let (queue, f, panics) = (&queue, f, &panics);
            Box::new(move || pull(queue, f, workspace, panics)) as Box<dyn FnOnce() + Send + '_>
        })
        .collect();
    run(jobs, || pull(&queue, f, &mut calling[0], &panics));
    if let Some(payload) = panics.take() {
        resume_unwind(payload);
    }
}

/// [`for_chunks_with`] without a workspace: `f(start, chunk)` runs for
/// every chunk of `states`, on a worker per thread.
///
/// `threads` is the number of the threads the loop may use, `states` the
/// items of the loop and `f` the closure. A single worker runs inline,
/// without a thread; otherwise the closure runs on the calling thread and
/// on the threads of a pool shared by the whole process.
pub fn for_chunks<T: Send>(
    threads: usize,
    states: &mut [T],
    f: impl Fn(usize, &mut [T]) + Sync + Send,
) {
    let mut workspaces = vec![(); n_workers(threads, states.len())];
    for_chunks_with(threads, states, &mut workspaces, |start, chunk, _| {
        f(start, chunk);
    });
}

/// The fixed form of [`for_chunks_with`]: the chunks are those of
/// [`chunks`], one per worker, each with the workspace of the index of
/// the chunk.
///
/// `threads` is the number of the threads the loop may use, `states` the
/// items of the loop, `workspaces` one workspace per chunk and `f` the
/// closure. For a loop whose closure builds, once per call, an object
/// that every item of its chunk reads: the build is paid per chunk, so
/// the chunks are not cut finer. A single chunk runs inline, without a
/// thread. Otherwise the chunks run on the threads of a pool shared by
/// the whole process and, meanwhile, on the calling thread.
///
/// # Panics
///
/// Panics when `workspaces` holds fewer than `n_workers(threads,
/// states.len())` elements. The panic of a chunk is resumed here once
/// every chunk has run: the one of the first chunk in the order of the
/// items when several panicked.
pub fn for_fixed_chunks_with<T: Send, W: Send>(
    threads: usize,
    states: &mut [T],
    workspaces: &mut [W],
    f: impl Fn(usize, &mut [T], &mut W) + Sync + Send,
) {
    let ranges = chunks(threads, states.len());
    assert!(
        workspaces.len() >= ranges.len(),
        "for_fixed_chunks_with: one workspace per chunk"
    );
    let workspaces = &mut workspaces[..ranges.len()];
    if ranges.len() == 1 {
        f(0, states, &mut workspaces[0]);
        return;
    }
    let f = &f;
    let panics = Panics::default();
    let mut rest = states;
    let mut workspaces = workspaces.chunks_mut(1);
    let mut jobs = Vec::with_capacity(ranges.len());
    for range in &ranges {
        let (chunk, tail) = rest.split_at_mut(range.len());
        rest = tail;
        let w = &mut workspaces.next().expect("one workspace per chunk")[0];
        let (start, f, panics) = (range.start, f, &panics);
        jobs.push(Box::new(move || {
            step(f, start, chunk, w, panics);
        }) as Box<dyn FnOnce() + Send + '_>);
    }
    run(jobs, || {});
    if let Some(payload) = panics.take() {
        resume_unwind(payload);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::HashSet;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    /// The fixed chunks cover `0..len` without overlap, in order, with
    /// sizes differing by one at most.
    #[test]
    fn chunks_partition() {
        for (threads, len) in [(1, 1), (1, 7), (4, 7), (4, 4), (4, 3), (4, 1), (8, 0)] {
            let ranges = chunks(threads, len);
            assert_eq!(ranges.len(), n_workers(threads, len));
            let mut next = 0;
            for r in &ranges {
                assert_eq!(r.start, next);
                assert!(r.len() >= len / ranges.len());
                next = r.end;
            }
            assert_eq!(next, len);
        }
        assert_eq!(chunks(4, 11), [0..3, 3..6, 6..9, 9..11]);
    }

    /// The pulled chunks are `CHUNKS_PER_WORKER` per worker, at most one
    /// per item, and cover `0..len` in the same way.
    #[test]
    fn pulled_chunks_partition() {
        for (threads, len) in [
            (1, 1),
            (1, 7),
            (2, 7),
            (4, 7),
            (4, 32),
            (4, 4),
            (4, 1),
            (8, 0),
        ] {
            let ranges = pulled(threads, len);
            assert_eq!(
                ranges.len(),
                (CHUNKS_PER_WORKER * n_workers(threads, len)).min(len.max(1))
            );
            let mut next = 0;
            for r in &ranges {
                assert_eq!(r.start, next);
                assert!(r.len() >= len / ranges.len());
                next = r.end;
            }
            assert_eq!(next, len);
        }
    }

    /// The number of workers is at least one and at most the number of
    /// the items.
    #[test]
    fn n_workers_bounds() {
        assert_eq!(n_workers(0, 0), 1);
        assert_eq!(n_workers(0, 10), 1);
        assert_eq!(n_workers(4, 2), 2);
        assert_eq!(n_workers(4, 9), 4);
    }

    /// The fallible loop returns the failure of the first failing chunk
    /// in the order of the items and runs every chunk.
    #[test]
    fn try_for_chunks_with_returns_the_first_failure() {
        let len = 12;
        for threads in [1, 3, 4] {
            for fail_from in [0, 5, 9, len] {
                let mut states = vec![0usize; len];
                let mut workspaces = vec![(); n_workers(threads, len)];
                let result = try_for_chunks_with(
                    threads,
                    &mut states,
                    &mut workspaces,
                    |start, chunk, _| {
                        for (offset, x) in chunk.iter_mut().enumerate() {
                            *x = start + offset + 1;
                        }
                        if start >= fail_from {
                            Err(start)
                        } else {
                            Ok(())
                        }
                    },
                );
                // every chunk ran, and the failure is the first failing chunk
                assert_eq!(
                    states,
                    (1..=len).collect::<Vec<_>>(),
                    "threads {threads}, fail from {fail_from}"
                );
                // a single worker takes everything in one call
                let expected = if n_workers(threads, len) == 1 {
                    (fail_from == 0).then_some(0)
                } else {
                    pulled(threads, len)
                        .iter()
                        .find(|r| r.start >= fail_from)
                        .map(|r| r.start)
                };
                assert_eq!(
                    result.err(),
                    expected,
                    "threads {threads}, fail from {fail_from}"
                );
            }
        }
    }

    /// A failure in the middle of a chunk leaves the rest of that chunk
    /// to the failure: the items before it ran, the others ran or not,
    /// and none of them twice.
    #[test]
    fn try_for_chunks_with_stops_the_failing_chunk() {
        let (len, fail_at) = (12, 5);
        for threads in [2, 4] {
            let mut states = vec![0usize; len];
            let mut workspaces = vec![(); n_workers(threads, len)];
            let result =
                try_for_chunks_with(threads, &mut states, &mut workspaces, |start, chunk, _| {
                    for (offset, x) in chunk.iter_mut().enumerate() {
                        let i = start + offset;
                        if i == fail_at {
                            return Err(i);
                        }
                        *x = i + 1;
                    }
                    Ok(())
                });
            assert_eq!(result, Err(fail_at), "threads {threads}");
            for (i, &x) in states.iter().enumerate() {
                assert!(x == 0 || x == i + 1, "threads {threads}: {i} written twice");
                if i < fail_at {
                    assert_eq!(x, i + 1, "threads {threads}: {i} did not run");
                }
            }
        }
    }

    /// The loop without a workspace sees every item once, in its chunk.
    #[test]
    fn for_chunks_covers_every_item() {
        let len = 10;
        let seen = Mutex::new(Vec::new());
        let mut states = vec![(); len];
        for_chunks(3, &mut states, |start, chunk| {
            for offset in 0..chunk.len() {
                seen.lock().unwrap().push(start + offset);
            }
        });
        let mut seen = seen.into_inner().unwrap();
        seen.sort_unstable();
        assert_eq!(seen, (0..len).collect::<Vec<_>>());
    }

    /// Every item is written once, by one of the workspaces of the
    /// workers, and the closure runs once per chunk.
    #[test]
    fn for_chunks_with_covers_every_item_once() {
        let len = 23;
        for threads in [1, 2, 4] {
            let workers = n_workers(threads, len);
            let mut states = vec![None; len];
            let mut workspaces: Vec<Vec<usize>> = (0..workers).map(|i| vec![i]).collect();
            let calls = AtomicUsize::new(0);
            for_chunks_with(threads, &mut states, &mut workspaces, |start, chunk, w| {
                calls.fetch_add(1, Ordering::Relaxed);
                for (offset, x) in chunk.iter_mut().enumerate() {
                    *x = Some(w[0]);
                    w.push(start + offset);
                }
            });
            if workers > 1 {
                assert_eq!(calls.load(Ordering::Relaxed), pulled(threads, len).len());
            }
            let mut all = HashSet::new();
            for (i, w) in workspaces.iter().enumerate() {
                assert_eq!(w[0], i);
                for &x in &w[1..] {
                    assert!(all.insert(x), "{x} written twice");
                }
            }
            assert_eq!(all.len(), len);
            for (i, &x) in states.iter().enumerate() {
                let worker = x.unwrap();
                assert!(worker < workers, "{i} by {worker}");
            }
        }
    }

    /// The items take uneven time, so the workers take the chunks in any
    /// order: every item is written once, exactly as by one worker.
    #[test]
    fn for_chunks_with_does_not_depend_on_who_takes_an_item() {
        let len = 16;
        let work = |i: usize| (i % 3) * 2;
        let mut reference = vec![0usize; len];
        let mut one = vec![(); 1];
        for_chunks_with(1, &mut reference, &mut one, |start, chunk, _| {
            for (offset, x) in chunk.iter_mut().enumerate() {
                std::thread::sleep(Duration::from_millis(work(start + offset) as u64));
                *x = (start + offset) * (start + offset);
            }
        });
        for threads in [2, 4] {
            let mut states = vec![0usize; len];
            let mut workspaces = vec![(); n_workers(threads, len)];
            for_chunks_with(threads, &mut states, &mut workspaces, |start, chunk, _| {
                for (offset, x) in chunk.iter_mut().enumerate() {
                    std::thread::sleep(Duration::from_millis(work(start + offset) as u64));
                    *x = (start + offset) * (start + offset);
                }
            });
            assert_eq!(states, reference, "threads {threads}");
        }
    }

    /// Fewer workspaces than workers is rejected, by both forms.
    #[test]
    #[should_panic(expected = "for_chunks_with: one workspace per worker")]
    fn for_chunks_with_without_a_workspace_per_worker_panics() {
        let mut states = vec![0usize; 8];
        let mut workspaces = vec![(); 1];
        for_chunks_with(4, &mut states, &mut workspaces, |_, _, _| {});
    }

    /// The fixed form gives every chunk the workspace of its index, and
    /// the start index is the first item of the chunk.
    #[test]
    fn for_fixed_chunks_with_gives_a_chunk_its_workspace() {
        let len = 23;
        for threads in [1, 2, 4] {
            let mut states = vec![0usize; len];
            let mut workspaces: Vec<Vec<usize>> =
                (0..n_workers(threads, len)).map(|i| vec![i]).collect();
            for_fixed_chunks_with(threads, &mut states, &mut workspaces, |start, chunk, w| {
                for (offset, x) in chunk.iter_mut().enumerate() {
                    *x = w[0] + 1;
                    w.push(start + offset);
                }
            });
            let mut all = HashSet::new();
            for (i, w) in workspaces.iter().enumerate() {
                assert_eq!(w[0], i);
                for &x in &w[1..] {
                    assert!(all.insert(x), "{x} written twice");
                }
            }
            assert_eq!(all.len(), len);
            for (i, &x) in states.iter().enumerate() {
                let owner = chunks(threads, len)
                    .iter()
                    .position(|r| r.contains(&i))
                    .unwrap();
                assert_eq!(x, owner + 1);
            }
        }
    }

    /// Fewer workspaces than chunks is rejected, by the fixed form.
    #[test]
    #[should_panic(expected = "for_fixed_chunks_with: one workspace per chunk")]
    fn for_fixed_chunks_with_without_a_workspace_per_chunk_panics() {
        let mut states = vec![0usize; 8];
        let mut workspaces = vec![(); 1];
        for_fixed_chunks_with(4, &mut states, &mut workspaces, |_, _, _| {});
    }

    /// A loop nested in every chunk of a loop, itself nested in the fixed
    /// form, completes: the jobs of the inner loops run on the threads
    /// that wait for them.
    #[test]
    fn nested_loops_complete() {
        let (done, wait) = mpsc::channel();
        thread::spawn(move || {
            let mut states = vec![vec![vec![0usize; 5]; 18]; 324];
            for_chunks_with(18, &mut states, &mut [(); 18], |start, outer, _| {
                for (offset, inner) in outer.iter_mut().enumerate() {
                    let i = start + offset;
                    for_chunks_with(18, inner, &mut [(); 18], |j, items, _| {
                        for item in items.iter_mut() {
                            for_fixed_chunks_with(4, item, &mut [(); 4], |k, part, _| {
                                for (n, x) in part.iter_mut().enumerate() {
                                    *x = (i * 18 + j) * 5 + k + n;
                                }
                            });
                        }
                    });
                }
            });
            done.send(states).unwrap();
        });
        // the watchdog: a deadlock shows as the timeout below
        let states = wait
            .recv_timeout(Duration::from_secs(60))
            .expect("deadlock: the nested loops did not complete");
        for (i, outer) in states.iter().enumerate() {
            for (j, inner) in outer.iter().enumerate() {
                for (k, &x) in inner.iter().enumerate() {
                    assert_eq!(x, (i * 18 + j) * 5 + k, "({i}, {j}, {k})");
                }
            }
        }
    }

    /// A loop nested in every chunk of a loop with as many workers as
    /// the pool has threads completes: every thread of the pool is busy
    /// with an outer chunk while the inner jobs wait in the queue.
    #[test]
    fn nested_loops_complete_when_the_pool_is_full() {
        let (done, wait) = mpsc::channel();
        thread::spawn(move || {
            let threads = thread::available_parallelism().map_or(1, usize::from);
            let mut states = vec![vec![0usize; threads]; 8 * threads];
            for_chunks_with(
                threads,
                &mut states,
                &mut vec![(); threads],
                |start, chunk, _| {
                    for item in chunk.iter_mut() {
                        for_fixed_chunks_with(
                            threads,
                            item,
                            &mut vec![(); threads],
                            |j, part, _| {
                                // the sleep keeps every outer job waiting for
                                // its inner jobs
                                std::thread::sleep(Duration::from_micros(100));
                                for x in part.iter_mut() {
                                    *x = start + j + 1;
                                }
                            },
                        );
                    }
                },
            );
            done.send(states).unwrap();
        });
        let states = wait
            .recv_timeout(Duration::from_secs(60))
            .expect("deadlock: the loops did not complete on a full pool");
        for (i, inner) in states.iter().enumerate() {
            for (j, &x) in inner.iter().enumerate() {
                assert_eq!(x, i + j + 1, "({i}, {j})");
            }
        }
    }

    /// At most `min(threads, len)` chunks run at the same time, and more
    /// than one does, in both forms.
    #[test]
    fn at_most_the_workers_run_at_the_same_time() {
        for threads in [2, 3, 5, 18] {
            let len = 4 * threads;
            let (active, peak) = (AtomicUsize::new(0), AtomicUsize::new(0));
            let measure = |start: usize, chunk: &mut [usize]| {
                let now = active.fetch_add(1, Ordering::SeqCst) + 1;
                peak.fetch_max(now, Ordering::SeqCst);
                std::thread::sleep(Duration::from_micros(50));
                for (n, x) in chunk.iter_mut().enumerate() {
                    *x = start + n + 1;
                }
                active.fetch_sub(1, Ordering::SeqCst);
            };
            let mut states = vec![0usize; len];
            for_chunks_with(
                threads,
                &mut states,
                &mut vec![(); threads],
                |start, chunk, _| {
                    measure(start, chunk);
                },
            );
            for_fixed_chunks_with(
                threads,
                &mut states,
                &mut vec![(); threads],
                |start, chunk, _| {
                    measure(start, chunk);
                },
            );
            let workers = n_workers(threads, len);
            let peak = peak.load(Ordering::SeqCst);
            assert!(peak <= workers, "threads {threads}: {peak} at a time");
            assert!(peak > 1, "threads {threads}: nothing ran in parallel");
            assert_eq!(states, (1..=len).collect::<Vec<_>>(), "threads {threads}");
        }
    }

    /// The panic of a chunk reaches the calling thread with its payload,
    /// once the other chunks have run, and the pool still works.
    #[test]
    fn the_panic_of_a_chunk_reaches_the_caller() {
        let (len, boom) = (144usize, 72usize);
        let ran = AtomicUsize::new(0);
        let mut states = vec![0usize; len];
        let result = catch_unwind(AssertUnwindSafe(|| {
            for_chunks(18, &mut states, |start, chunk| {
                ran.fetch_add(1, Ordering::SeqCst);
                std::thread::sleep(Duration::from_micros(50));
                if start == boom {
                    panic!("boom");
                }
                for x in chunk.iter_mut() {
                    *x = 1;
                }
            });
        }));
        let payload = result.expect_err("the loop panics");
        assert_eq!(payload.downcast_ref::<&str>(), Some(&"boom"));
        // every chunk ran once, and all the items but the panicking one
        // are written
        assert_eq!(ran.load(Ordering::SeqCst), pulled(18, len).len());
        for (i, &x) in states.iter().enumerate() {
            assert_eq!(x, usize::from(i != boom), "{i}");
        }
        // the pool still works
        for_chunks(18, &mut states, |start, chunk| {
            for (n, x) in chunk.iter_mut().enumerate() {
                *x = start + n + 1;
            }
        });
        assert_eq!(states, (1..=len).collect::<Vec<_>>());
    }

    /// When several chunks panic, the panic resumed is the one of the
    /// first chunk in the order of the items, in both forms: the fixed
    /// form runs every chunk, and the other form runs the chunks before
    /// the first one that panics.
    #[test]
    fn the_first_panicking_chunk_in_order_is_resumed() {
        let (len, from) = (144usize, 72usize);
        let (ran, mut states) = (AtomicUsize::new(0), vec![0usize; len]);
        let chunk = |start: usize, part: &mut [usize]| {
            ran.fetch_add(1, Ordering::SeqCst);
            if start >= from {
                panic!("chunk {start}");
            }
            part.fill(1);
        };
        // the fixed form: one job per chunk, so every chunk runs
        let result = catch_unwind(AssertUnwindSafe(|| {
            for_fixed_chunks_with(18, &mut states, &mut [(); 18], |start, part, _| {
                chunk(start, part);
            });
        }));
        let expected = chunks(18, len)
            .iter()
            .find(|r| r.start >= from)
            .unwrap()
            .start;
        let message = format!("chunk {expected}");
        assert_eq!(
            result
                .expect_err("the loop panics")
                .downcast_ref::<String>(),
            Some(&message)
        );
        assert_eq!(ran.load(Ordering::SeqCst), chunks(18, len).len());
        assert!(states[..from].iter().all(|&x| x == 1));

        // the other form: a worker that panics takes no more chunks, as a
        // thread that panicked
        ran.store(0, Ordering::SeqCst);
        states.fill(0);
        let result = catch_unwind(AssertUnwindSafe(|| {
            for_chunks(18, &mut states, |start, part| chunk(start, part));
        }));
        let expected = pulled(18, len)
            .iter()
            .find(|r| r.start >= from)
            .unwrap()
            .start;
        let message = format!("chunk {expected}");
        assert_eq!(
            result
                .expect_err("the loop panics")
                .downcast_ref::<String>(),
            Some(&message)
        );
        assert!(states[..from].iter().all(|&x| x == 1));
        assert!(ran.load(Ordering::SeqCst) <= from + 18);
    }

    /// The partial sum of every chunk, added in the order of the chunks,
    /// is the single-worker result bit for bit.
    #[test]
    fn the_result_is_the_same_bit_for_bit() {
        let len = 1024usize;
        let items: Vec<f64> = (0..len).map(|i| i as f64 / 1024.0).collect();
        let sum = |threads: usize| {
            let mut states = items.clone();
            for_chunks_with(
                threads,
                &mut states,
                &mut vec![0f64; n_workers(threads, len)],
                |_, chunk: &mut [f64], _| {
                    let partial: f64 = chunk.iter().sum();
                    chunk[0] = partial;
                },
            );
            if threads == 1 {
                states[0]
            } else {
                pulled(threads, len)
                    .iter()
                    .fold(0f64, |acc, r| acc + states[r.start])
            }
        };
        for threads in [2, 3, 18] {
            assert_eq!(
                sum(threads).to_bits(),
                sum(1).to_bits(),
                "threads {threads}"
            );
        }
    }

    /// Thirty-two threads calling the loop a hundred times each all get
    /// every item written.
    #[test]
    fn many_callers_get_their_items_written() {
        thread::scope(|s| {
            for caller in 0..32 {
                s.spawn(move || {
                    for _ in 0..100 {
                        let len = 37;
                        let mut states = vec![0usize; len];
                        for_chunks(8, &mut states, |start, chunk| {
                            for (n, x) in chunk.iter_mut().enumerate() {
                                *x = caller * 1000 + start + n + 1;
                            }
                        });
                        for (i, &x) in states.iter().enumerate() {
                            assert_eq!(x, caller * 1000 + i + 1, "caller {caller}");
                        }
                    }
                });
            }
        });
    }
}
