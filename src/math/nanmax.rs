//
// Project : Fir (西湖)
// File    : src/math/nanmax.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the max of two f64 that lets a NaN operand win
//

/// `f64::max` that lets a NaN operand win, so that a NaN is not hidden.
///
/// `a` and `b` are the two operands. The result differs from `f64::max`
/// when an operand is a NaN, and when `a` is a negative zero and `b` a
/// positive zero (the result is then `a`, not the positive zero);
/// `f64::maximum`, which propagates NaN this way, needs a nightly feature.
pub fn nan_max(a: f64, b: f64) -> f64 {
    if b.is_nan() || b > a { b } else { a }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `nan_max` lets a NaN operand win, unlike `f64::max`, and keeps a
    /// negative zero.
    #[test]
    fn nan_max_table() {
        assert_eq!(nan_max(1.0, 2.0), 2.0);
        assert_eq!(nan_max(2.0, 1.0), 2.0);
        assert!(nan_max(f64::NAN, 1.0).is_nan());
        assert!(nan_max(1.0, f64::NAN).is_nan());
        assert!(nan_max(-0.0, 0.0).is_sign_negative());
        assert!((-0.0f64).max(0.0).is_sign_positive());

        let v = [1.0, f64::NAN, 3.0];
        let with_nan_max = v.iter().fold(f64::NEG_INFINITY, |a, &b| nan_max(a, b));
        let with_max = v.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
        assert!(with_nan_max.is_nan());
        assert_eq!(with_max, 3.0);
    }
}
