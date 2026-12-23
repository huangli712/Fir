//
// Project : Fir (西湖)
// File    : src/parallel/partition.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the chunks a parallel loop cuts a slice into
//

use std::ops::Range;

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

/// The contiguous chunks of `0..len`, `n` of them: the first `len mod n`
/// carry one item more.
pub(super) fn partition(n: usize, len: usize) -> Vec<Range<usize>> {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The fixed chunks cover `0..len` without overlap, in order, with
    /// sizes differing by one at most.
    #[test]
    fn chunks_cover_the_items_without_overlap() {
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

    /// The number of workers is at least one and at most the number of
    /// the items.
    #[test]
    fn n_workers_stays_between_one_and_the_number_of_items() {
        assert_eq!(n_workers(0, 0), 1);
        assert_eq!(n_workers(0, 10), 1);
        assert_eq!(n_workers(4, 2), 2);
        assert_eq!(n_workers(4, 9), 4);
    }
}
