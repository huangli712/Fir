//
// Project : Fir (西湖)
// File    : src/combinatorics/binomial.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : binomial coefficients
//

/// The binomial coefficient `C(n, k)`.
///
/// `n` and `k` are the two arguments; the coefficient is 0 when `k > n`.
///
/// # Panics
///
/// Panics when the result is not representable as a `usize`.
pub fn binomial(n: usize, k: usize) -> usize {
    if k > n {
        return 0;
    }
    let r = k.min(n - k);
    let mut c = 1u128;
    for i in 1..=r {
        c = c * (n - r + i) as u128 / i as u128;
        assert!(
            c <= usize::MAX as u128,
            "binomial: C({n}, {k}) overflows usize"
        );
    }
    c as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Table values and the trivial cases.
    #[test]
    fn binomial_known_values() {
        assert_eq!(binomial(0, 0), 1);
        assert_eq!(binomial(10, 3), 120);
        assert_eq!(binomial(49, 6), 13983816);
        assert_eq!(binomial(50, 25), 126410606437752);
        assert_eq!(binomial(60, 30), 118264581564861424);
        assert_eq!(binomial(5, 7), 0);
        for n in 0..=40 {
            assert_eq!(binomial(n, 0), 1, "C({n}, 0)");
        }
    }

    /// Pascal's rule.
    #[test]
    fn binomial_pascal_identity() {
        for n in 2..=30 {
            for k in 1..n {
                assert_eq!(
                    binomial(n, k),
                    binomial(n - 1, k - 1) + binomial(n - 1, k),
                    "C({n}, {k})"
                );
            }
        }
    }

    /// The symmetry `C(n, k) == C(n, n - k)`.
    #[test]
    fn binomial_symmetry() {
        for n in 0..=62 {
            for k in 0..=n {
                assert_eq!(binomial(n, k), binomial(n, n - k), "n = {n}, k = {k}");
            }
        }
    }

    /// The first central binomial coefficient beyond `usize` is rejected.
    #[test]
    #[should_panic(expected = "binomial: C(68, 34) overflows usize")]
    fn binomial_overflow_panics() {
        binomial(68, 34);
    }

    /// A coefficient far beyond `usize` is rejected at its first overflowing
    /// step.
    #[test]
    #[should_panic(expected = "binomial: C(1000, 500) overflows usize")]
    fn binomial_huge_overflow_panics() {
        binomial(1000, 500);
    }
}
