//
// Project : Fir (西湖)
// File    : src/combinatorics/gcd.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : greatest common divisors and least common multiples
//

//!
//! Greatest common divisors and least common multiples.
//!

/// The greatest common divisor of `a` and `b`.
///
/// `a` and `b` are the two integers.
pub fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// The least common multiple of `a` and `b`.
///
/// `a` and `b` are the two integers; the multiple of two zeros is 0.
///
/// # Panics
/// Panics when the result is not representable as a `usize`.
pub fn lcm(a: usize, b: usize) -> usize {
    if a == 0 && b == 0 {
        return 0;
    }
    (a / gcd(a, b))
        .checked_mul(b)
        .unwrap_or_else(|| panic!("lcm: {a} * {b} overflows usize"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A product beyond `usize` is rejected instead of wrapping.
    #[test]
    #[should_panic(expected = "lcm: 4294967296 * 4294967297 overflows usize")]
    fn lcm_overflow_panics() {
        lcm(4294967296, 4294967297);
    }

    /// The table of the task, and `gcd * lcm == a * b`.
    #[test]
    fn gcd_and_lcm_table() {
        assert_eq!(gcd(12, 18), 6);
        assert_eq!(gcd(18, 12), 6);
        assert_eq!(gcd(0, 5), 5);
        assert_eq!(gcd(5, 0), 5);
        assert_eq!(gcd(0, 0), 0);
        assert_eq!(lcm(4, 6), 12);
        assert_eq!(lcm(6, 4), 12);
        assert_eq!(lcm(0, 7), 0);
        assert_eq!(lcm(0, 0), 0);
        for a in 1..=20 {
            for b in 1..=20 {
                assert_eq!(gcd(a, b) * lcm(a, b), a * b, "a = {a}, b = {b}");
            }
        }
    }
}
