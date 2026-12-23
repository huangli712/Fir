//
// Project : Fir (西湖)
// File    : src/parallel/shard.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : one of the round-robin shards a calculation is cut into
//

/// One of the `count` shards a calculation is cut into: the shard
/// `(index, count)` holds the items at the positions `i` of the complete
/// list of items with `i % count == index`, so that every item belongs to
/// exactly one shard and a shard needs no knowledge of the length of the
/// list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shard {
    /// The index of the shard, `0..count`.
    index: usize,

    /// The number of the shards the calculation is cut into.
    count: usize,
}

impl Shard {
    /// The shard `index` of `count` shards.
    ///
    /// `index` is the index of the shard and `count` the number of the
    /// shards.
    ///
    /// # Panics
    ///
    /// Panics when `count` is zero or `index` is not below `count`.
    pub fn new(index: usize, count: usize) -> Shard {
        assert!(
            count != 0,
            "Shard::new: a sharded calculation needs at least one shard"
        );
        assert!(
            index < count,
            "Shard::new: the shard {index} is not below the number {count} of shards"
        );
        Shard { index, count }
    }

    /// Whether the item at the position `i` of the complete list belongs
    /// to this shard.
    ///
    /// `i` is the position of the item.
    pub fn holds(&self, i: usize) -> bool {
        i % self.count == self.index
    }

    /// The index of the shard, `0..count`.
    pub fn index(&self) -> usize {
        self.index
    }

    /// The number of the shards the calculation is cut into.
    pub fn count(&self) -> usize {
        self.count
    }

    /// The shard that holds every item.
    pub fn whole() -> Shard {
        Shard { index: 0, count: 1 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shard holds the positions of its residue class, and each
    /// position belongs to exactly one shard of a partition; the shard
    /// of a single one holds every position.
    #[test]
    fn holds_the_positions_of_its_residue_class() {
        let count = 3;
        for index in 0..count {
            let shard = Shard::new(index, count);
            for i in 0..20 {
                assert_eq!(shard.holds(i), i % count == index, "index {index}, i {i}");
            }
            assert_eq!(shard.index(), index);
            assert_eq!(shard.count(), count);
        }
        let single = Shard::new(0, 1);
        assert!((0..10).all(|i| single.holds(i)));
    }

    /// The whole shard holds every position.
    #[test]
    fn whole_holds_every_position() {
        let whole = Shard::whole();
        assert_eq!(whole, Shard::new(0, 1));
        assert!((0..100).all(|i| whole.holds(i)));
    }

    /// A calculation without shards is rejected.
    #[test]
    #[should_panic(expected = "Shard::new: a sharded calculation needs at least one shard")]
    fn new_with_zero_shards_panics() {
        Shard::new(0, 0);
    }

    /// A shard beyond the list of shards is rejected.
    #[test]
    #[should_panic(expected = "Shard::new: the shard 2 is not below the number 2 of shards")]
    fn new_with_an_index_beyond_the_shards_panics() {
        Shard::new(2, 2);
    }
}
