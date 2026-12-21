//
// Project : Fir (西湖)
// File    : src/parallel/chunk.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the parallel loop over the chunks of a slice
//

use std::ops::Range;
use std::sync::Mutex;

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

/// The loop of a worker: the chunks of the queue until it is empty, each
/// with the workspace of the worker.
fn pull<F, T: Send, W: Send>(queue: &Mutex<Vec<(usize, &mut [T])>>, f: &F, workspace: &mut W)
where
    F: Fn(usize, &mut [T], &mut W) + Sync + Send,
{
    loop {
        let next = queue.lock().unwrap().pop();
        let Some((start, chunk)) = next else {
            break;
        };
        f(start, chunk, workspace);
    }
}

/// [`for_chunks_with`] whose work may fail: `f` returns the failure of
/// its chunk, and the failure of the first failing chunk in the order of
/// the items is returned once every chunk has run; the other chunks are
/// not interrupted.
///
/// `threads` is the number of the threads the loop may use, `states` the
/// items of the loop, `workspaces` one workspace per worker and `f` the
/// fallible closure. A single worker runs inline, without a thread.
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
/// runs inline, without a thread.
///
/// # Panics
///
/// Panics when `workspaces` holds fewer than `n_workers(threads,
/// states.len())` elements.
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
    std::thread::scope(|s| {
        for workspace in spawned {
            let (queue, f) = (&queue, f);
            s.spawn(move || pull(queue, f, workspace));
        }
        pull(&queue, f, &mut calling[0]);
    });
}

/// [`for_chunks_with`] without a workspace: `f(start, chunk)` runs for
/// every chunk of `states`, on a worker per thread.
///
/// `threads` is the number of the threads the loop may use, `states` the
/// items of the loop and `f` the closure. A single worker runs inline,
/// without a thread.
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
/// [`chunks`], one per worker, a thread per chunk with the workspace of
/// the index of the chunk.
///
/// `threads` is the number of the threads the loop may use, `states` the
/// items of the loop, `workspaces` one workspace per chunk and `f` the
/// closure. For a loop whose closure builds, once per call, an object
/// that every item of its chunk reads: the build is paid per chunk, so
/// the chunks are not cut finer. A single chunk runs inline, without a
/// thread.
///
/// # Panics
///
/// Panics when `workspaces` holds fewer than `n_workers(threads,
/// states.len())` elements.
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
    let mut rest = states;
    let mut workspaces = workspaces.chunks_mut(1);
    std::thread::scope(|s| {
        for range in &ranges {
            let (chunk, tail) = rest.split_at_mut(range.len());
            rest = tail;
            let w = &mut workspaces.next().expect("one workspace per chunk")[0];
            let start = range.start;
            s.spawn(move || f(start, chunk, w));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::HashSet;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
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
}
