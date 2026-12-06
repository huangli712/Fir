//
// Project : Fir (西湖)
// File    : src/combinatorics/gcd.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : greatest common divisors
//

/// The greatest common divisor of `a` and `b`.
///
/// `a` and `b` are the two integers.
pub fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::combinatorics::lcm;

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
