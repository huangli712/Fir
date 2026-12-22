//
// Project : Fir (西湖)
// File    : src/parallel/fixed.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the fixed form of the parallel loop over the chunks of a slice
//

use std::panic::resume_unwind;

use crate::parallel::panics::Panics;

use crate::parallel::panics::step;
use crate::parallel::partition::chunks;
use crate::parallel::pool::run;

/// The fixed form of [`for_chunks_with`](crate::parallel::for_chunks_with):
/// the chunks are those of [`chunks`], one per worker, each with the
/// workspace of the index of the chunk.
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

    use crate::parallel::partition::n_workers;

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
