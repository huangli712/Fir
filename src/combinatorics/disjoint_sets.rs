//
// Project : Fir (西湖)
// File    : src/combinatorics/disjoint_sets.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : a disjoint-set forest
//

//!
//! A disjoint-set forest.
//!

use std::mem::swap;

/// A disjoint-set forest: path halving and union by rank.
pub struct DisjointSets {
    /// The parent of every element, itself for a root.
    parent: Vec<usize>,

    /// The rank of every root.
    rank: Vec<usize>,
}

impl DisjointSets {
    /// Creates `n` singleton sets.
    ///
    /// `n` is the number of elements.
    pub fn new(n: usize) -> DisjointSets {
        DisjointSets {
            parent: (0..n).collect(),
            rank: vec![0; n],
        }
    }

    /// The representative of the set of `i`.
    ///
    /// `i` is an element.
    ///
    /// # Panics
    /// Panics when `i` is not smaller than the number of elements.
    pub fn find(&mut self, mut i: usize) -> usize {
        while self.parent[i] != i {
            let grand = self.parent[self.parent[i]];
            self.parent[i] = grand;
            i = grand;
        }
        i
    }

    /// Join the sets of `i` and `j`; whether they were apart.
    ///
    /// `i` and `j` are elements.
    ///
    /// # Panics
    /// Panics when `i` or `j` is not smaller than the number of elements.
    pub fn union(&mut self, i: usize, j: usize) -> bool {
        let (mut a, mut b) = (self.find(i), self.find(j));
        if a == b {
            return false;
        }
        if self.rank[a] < self.rank[b] {
            swap(&mut a, &mut b);
        }
        self.parent[b] = a;
        if self.rank[a] == self.rank[b] {
            self.rank[a] += 1;
        }
        true
    }

    /// The number of elements.
    pub fn len(&self) -> usize {
        self.parent.len()
    }

    /// Whether there are no elements.
    pub fn is_empty(&self) -> bool {
        self.parent.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::rng::{Rng, SplitMix64};

    /// Eight unions on twelve elements, with hand-traced representatives.
    #[test]
    fn union_joins_and_find_follows() {
        let mut sets = DisjointSets::new(12);
        for (i, j) in [
            (0, 1),
            (2, 3),
            (0, 2),
            (4, 5),
            (6, 7),
            (4, 6),
            (8, 9),
            (0, 8),
        ] {
            assert!(sets.union(i, j), "union({i}, {j}) must report apart");
        }
        let want = [0, 0, 0, 0, 4, 4, 4, 4, 0, 0, 10, 11];
        for (i, want) in want.iter().enumerate() {
            assert_eq!(sets.find(i), *want, "find({i})");
        }
    }

    /// `union` tells whether the two elements were in different sets.
    #[test]
    fn union_reports_whether_apart() {
        let mut sets = DisjointSets::new(4);
        assert!(sets.union(1, 2));
        assert!(!sets.union(1, 2));
        assert!(sets.union(2, 3));
        assert_eq!(sets.find(1), sets.find(3));
    }

    /// `len` is the element count; only the empty forest is empty.
    #[test]
    fn len_and_is_empty_report_the_size() {
        assert!(DisjointSets::new(0).is_empty());
        let sets = DisjointSets::new(12);
        assert_eq!(sets.len(), 12);
        assert!(!sets.is_empty());
    }

    /// The same partition as a plain labelled array, under random
    /// operations.
    #[test]
    fn matches_a_labelled_array_oracle() {
        let mut rng = SplitMix64::new(2024);
        let mut sets = DisjointSets::new(12);
        let mut label: Vec<usize> = (0..12).collect();
        for _ in 0..2000 {
            let (i, j) = (rng.random_usize(12), rng.random_usize(12));
            if rng.next_u64().is_multiple_of(3) {
                let apart = sets.union(i, j);
                let were_apart = label[i] != label[j];
                assert_eq!(apart, were_apart, "union({i}, {j})");
                if were_apart {
                    let (old, new) = (label[i], label[j]);
                    for entry in &mut label {
                        if *entry == old {
                            *entry = new;
                        }
                    }
                }
            } else {
                sets.find(i);
            }
            for a in 0..12 {
                for b in 0..12 {
                    assert_eq!(
                        sets.find(a) == sets.find(b),
                        label[a] == label[b],
                        "({a}, {b})"
                    );
                }
            }
        }
    }

    /// An index beyond the elements panics through indexing.
    #[test]
    #[should_panic]
    fn out_of_range_index_panics() {
        let mut sets = DisjointSets::new(12);
        sets.find(12);
    }
}
