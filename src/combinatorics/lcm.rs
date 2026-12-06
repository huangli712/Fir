//
// Project : Fir (西湖)
// File    : src/combinatorics/lcm.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : least common multiples
//

use crate::combinatorics::gcd;

/// The least common multiple of `a` and `b`.
///
/// `a` and `b` are the two integers; the multiple of two zeros is 0.
///
/// # Panics
///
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
}
