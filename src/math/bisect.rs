//
// Project : Fir (西湖)
// File    : src/math/bisect.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : bisection on a monotone predicate
//

/// Bisection on a monotone predicate.
///
/// `lo` and `hi` bound the bracket, `below` tells whether the target lies
/// above its argument and `iterations` is the number of halvings.
///
/// The bracket must satisfy `lo <= hi`, both ends must be finite, `lo + hi`
/// must be free of overflow and `below` must be monotone from `true` to
/// `false` on the bracket. These preconditions are documented, not checked
/// (each evaluation may be expensive).
///
/// The predicate is called exactly `iterations` times; with zero iterations
/// the midpoint is returned without a call.
pub fn bisect(lo: f64, hi: f64, mut below: impl FnMut(f64) -> bool, iterations: usize) -> f64 {
    let (mut lo, mut hi) = (lo, hi);
    for _ in 0..iterations {
        let mid = 0.5 * (lo + hi);
        if below(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::cell::Cell;

    /// Feynman `tests/kanamori.rs:538-546`: the bisection loop of
    /// `half_filling_mu`, verbatim.
    fn loop_reference(
        mut lo: f64,
        mut hi: f64,
        mut below: impl FnMut(f64) -> bool,
        iterations: usize,
    ) -> f64 {
        for _ in 0..iterations {
            let mid = 0.5 * (lo + hi);
            if below(mid) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi)
    }

    /// The square root of 2 is bracketed to rounding precision.
    #[test]
    fn bisect_finds_the_square_root_of_two() {
        let below = |x| x * x < 2.0;
        let root = bisect(0.0, 2.0, below, 60);
        assert!((root - 2.0f64.sqrt()).abs() < 1e-15, "{root}");
        assert!(below(root), "{root} is not below the root");
    }

    /// The predicate runs once per iteration, and not at all for zero
    /// iterations.
    #[test]
    fn bisect_calls_the_predicate_once_per_iteration() {
        let calls = Cell::new(0u32);
        let mut below = |x: f64| {
            calls.set(calls.get() + 1);
            x * x < 2.0
        };
        bisect(0.0, 2.0, &mut below, 60);
        assert_eq!(calls.get(), 60);

        calls.set(0);
        let mid = bisect(0.0, 2.0, &mut below, 0);
        assert_eq!(calls.get(), 0);
        assert!(mid == 0.5 * (0.0 + 2.0));
    }

    /// Bit for bit the loop of the Feynman `half_filling_mu` bisection.
    #[test]
    fn bisect_matches_the_loop_reference() {
        let below = |x: f64| x * x * x - 3.0 < 0.0;
        let got = bisect(-10.0, 10.0, below, 60);
        let want = loop_reference(-10.0, 10.0, below, 60);
        assert_eq!(got.to_bits(), want.to_bits());
    }

    /// A bracket inside a range converges to the interior point.
    #[test]
    fn bisect_bracket_inside_a_range() {
        let root = bisect(2.0, 4.0, |x| x < 3.0, 60);
        assert!((root - 3.0).abs() < 1e-15, "{root}");
    }
}
