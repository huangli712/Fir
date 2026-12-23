//
// Project : Fir (西湖)
// File    : src/combinatorics/permutation.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the sign of an index sequence
//

/// The sign of the index sequence `order`.
///
/// `order` is the sequence. The sign is `1` when the number of pairs `a < b`
/// with `order[a] > order[b]` is even and `-1` otherwise; the sequence
/// need not be a permutation, and the empty sequence has the sign 1.
pub fn permutation_sign(order: &[usize]) -> i32 {
    let inversions = (0..order.len())
        .flat_map(|a| (a + 1..order.len()).map(move |b| usize::from(order[a] > order[b])))
        .sum::<usize>();
    if inversions.is_multiple_of(2) { 1 } else { -1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reference sign of a pairing from the inversions of its flattened
    /// pairs, the comparison target of `permutation_sign`.
    fn pairing_sign_reference(pairs: &[(usize, usize)]) -> i32 {
        let flat: Vec<usize> = pairs.iter().flat_map(|&(i, j)| [i, j]).collect();
        let inversions = (0..flat.len())
            .map(|a| (a + 1..flat.len()).filter(|&b| flat[a] > flat[b]).count())
            .sum::<usize>();
        if inversions % 2 == 0 { 1 } else { -1 }
    }

    /// Even and odd sequences up to length 4.
    #[test]
    fn permutation_sign_table() {
        let table = [
            (&[][..], 1),
            (&[0, 1, 2][..], 1),
            (&[0, 2, 1][..], -1),
            (&[1, 0, 2][..], -1),
            (&[2, 1, 0][..], -1),
            (&[2, 0, 1][..], 1),
            (&[3, 0, 2, 1][..], 1),
            (&[2, 0, 3, 1][..], -1),
            (&[0, 1, 2, 3][..], 1),
        ];
        for (order, want) in table {
            assert_eq!(permutation_sign(order), want, "{order:?}");
        }
    }

    /// Repeated entries are allowed: the sign counts the inversions.
    #[test]
    fn permutation_sign_accepts_a_repeated_sequence() {
        assert_eq!(permutation_sign(&[1, 1, 0]), 1);
        assert_eq!(permutation_sign(&[1, 1, 1]), 1);
    }

    /// The same sign as the pairing reference on flattened pairs.
    #[test]
    fn permutation_sign_matches_the_pairing_sign_reference() {
        for pairs in [[(0, 3), (1, 2)], [(2, 0), (1, 3)], [(0, 1), (2, 3)]] {
            let flat: Vec<usize> = pairs.iter().flat_map(|&(i, j)| [i, j]).collect();
            assert_eq!(
                permutation_sign(&flat),
                pairing_sign_reference(&pairs),
                "{pairs:?}"
            );
        }
    }
}
