//
// Project : Fir (西湖)
// File    : src/parallel/map.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the parallel maps over the indices and over the items
//

use crate::parallel::chunk::for_chunks;

/// [`map_items`] whose work may fail: `f` returns the failure of its
/// item, and the failure of the first failing item in the order of the
/// items is returned once every item has run; the other items are not
/// interrupted.
///
/// `threads` is the number of the threads the loop may use, `items` the
/// items and `f` the fallible closure.
pub fn try_map_items<I: Send, T: Send, E: Send>(
    threads: usize,
    items: Vec<I>,
    f: impl Fn(usize, I) -> Result<T, E> + Sync + Send,
) -> Result<Vec<T>, E> {
    map_items(threads, items, f).into_iter().collect()
}

/// `f(i)` for every index `i` of `0..count`: the results in the order of
/// the indices.
///
/// `threads` is the number of the threads the loop may use, `count`
/// the number of the indices and `f` the closure. The indices run as
/// the items of [`for_chunks`]: a single worker runs inline, without a
/// thread; otherwise the closure runs on the calling thread and on the
/// threads of a pool shared by the whole process. The panic of an index
/// is resumed as by [`for_chunks`].
pub fn map_indices<T: Send>(
    threads: usize,
    count: usize,
    f: impl Fn(usize) -> T + Sync + Send,
) -> Vec<T> {
    let mut out: Vec<Option<T>> = (0..count).map(|_| None).collect();
    for_chunks(threads, &mut out, |start, chunk| {
        for (offset, slot) in chunk.iter_mut().enumerate() {
            *slot = Some(f(start + offset));
        }
    });
    filled(out)
}

/// `f(i, items[i])` for every item of `items`, the item handed over to
/// the closure: the results in the order of the items.
///
/// `threads` is the number of the threads the loop may use, `items`
/// the items, of which nothing is left, and `f` the closure. The items
/// run as those of [`for_chunks`]; the panic of an item is resumed as by
/// it.
pub fn map_items<I: Send, T: Send>(
    threads: usize,
    items: Vec<I>,
    f: impl Fn(usize, I) -> T + Sync + Send,
) -> Vec<T> {
    let mut slots: Vec<(Option<I>, Option<T>)> =
        items.into_iter().map(|item| (Some(item), None)).collect();
    for_chunks(threads, &mut slots, |start, chunk| {
        for (offset, (item, slot)) in chunk.iter_mut().enumerate() {
            let i = start + offset;
            *slot = Some(f(i, item.take().expect("every item is handed over once")));
        }
    });
    slots
        .into_iter()
        .map(|(_, slot)| slot.expect("every item is mapped"))
        .collect()
}

/// The results of the slots of [`map_indices`], every one of them filled.
fn filled<T>(out: Vec<Option<T>>) -> Vec<T> {
    out.into_iter()
        .map(|slot| slot.expect("every index is mapped"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::panic::AssertUnwindSafe;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use std::panic::catch_unwind;

    /// The fallible map returns the failure of the first failing item in
    /// the order of the items and runs every item; without a failure it
    /// gives every result.
    #[test]
    fn try_map_items_returns_the_first_failure() {
        let count = 300;
        for threads in [1, 3, 4] {
            let run = AtomicUsize::new(0);
            let items: Vec<usize> = (0..count).collect();
            let result = try_map_items(threads, items, |i, item| {
                assert_eq!(i, item, "threads {threads}");
                run.fetch_add(1, Ordering::SeqCst);
                if [3, 7, 150].contains(&i) {
                    Err(i)
                } else {
                    Ok(2 * i)
                }
            });
            assert_eq!(result, Err(3), "threads {threads}");
            assert_eq!(run.into_inner(), count, "threads {threads}");
            let items: Vec<usize> = (0..count).collect();
            let expected: Vec<usize> = (0..count).map(|i| 2 * i).collect();
            let doubled: Result<Vec<usize>, usize> =
                try_map_items(threads, items, |_, item| Ok(2 * item));
            assert_eq!(doubled, Ok(expected), "threads {threads}");
        }
    }

    /// Every index gives its result, in the order of the indices, with
    /// one worker and with several; no index gives nothing.
    #[test]
    fn map_indices_gives_every_index_its_result() {
        for (count, threads) in [(0, 1), (1, 1), (1, 4), (7, 3), (1000, 4)] {
            let out = map_indices(threads, count, |i| i.to_string());
            let expected: Vec<String> = (0..count).map(|i| i.to_string()).collect();
            assert_eq!(out, expected, "count {count}, threads {threads}");
        }
    }

    /// Every item is handed over once, to the closure of its index, and
    /// the results follow the order of the items.
    #[test]
    fn map_items_hands_every_item_over_once() {
        for (count, threads) in [(0, 1), (1, 4), (7, 3), (1000, 4)] {
            let items: Vec<String> = (0..count).map(|i| i.to_string()).collect();
            let out = map_items(threads, items, |i, item| {
                assert_eq!(item, i.to_string(), "threads {threads}");
                format!("{i}!")
            });
            let expected: Vec<String> = (0..count).map(|i| format!("{i}!")).collect();
            assert_eq!(out, expected, "count {count}, threads {threads}");
        }
    }

    /// The panic of an item reaches the calling thread with its payload.
    #[test]
    fn the_panic_of_an_item_reaches_the_caller() {
        let (count, boom) = (300usize, 150usize);
        let items: Vec<usize> = (0..count).collect();
        let result = catch_unwind(AssertUnwindSafe(|| {
            map_items(4, items, |i, _| {
                if i == boom {
                    panic!("boom");
                }
            });
        }));
        let payload = result.expect_err("the map panics");
        assert_eq!(payload.downcast_ref::<&str>(), Some(&"boom"));
    }
}
