//
// Project : Fir (西湖)
// File    : src/math/maxabs.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : max-abs reductions of complex and real slices
//

use crate::complex::Complex;

/// Largest modulus of the elements of `x`; an empty slice gives `0.0`.
///
/// The fold uses `f64::max`, so a NaN element is ignored (contrast
/// [`nan_max`](crate::math::nan_max), which propagates NaN).
pub fn max_abs(x: &[Complex]) -> f64 {
    x.iter().map(|c| c.abs()).fold(0.0, f64::max)
}

/// Largest absolute value of the elements of `x`; an empty slice gives
/// `0.0`. A NaN element is ignored, as in `max_abs`.
pub fn max_abs_real(x: &[f64]) -> f64 {
    x.iter().map(|v| v.abs()).fold(0.0, f64::max)
}

/// Largest modulus of the element-wise differences of `a` and `b`; an
/// empty slice gives `0.0`. A NaN difference is ignored, as in `max_abs`.
///
/// # Panics
///
/// Panics when the lengths of `a` and `b` differ.
pub fn max_abs_diff(a: &[Complex], b: &[Complex]) -> f64 {
    assert_eq!(a.len(), b.len(), "max_abs_diff: length mismatch");
    a.iter()
        .zip(b)
        .map(|(x, y)| (*x - *y).abs())
        .fold(0.0, f64::max)
}

/// Largest absolute value of the element-wise differences of `a` and `b`;
/// an empty slice gives `0.0`. A NaN difference is ignored, as in `max_abs`.
///
/// # Panics
///
/// Panics when the lengths of `a` and `b` differ.
pub fn max_abs_diff_real(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len(), "max_abs_diff_real: length mismatch");
    a.iter()
        .zip(b)
        .map(|(x, y)| (*x - *y).abs())
        .fold(0.0, f64::max)
}

/// Largest modulus of the element-wise differences of `a` and `b`,
/// relative to the largest modulus of the elements of `b`.
///
/// `a` and `b` are the two slices; the result is
/// `max_abs_diff(a, b) / max(max_abs(b), 1e-300)`. Two all-zero slices
/// give `0.0`, and the floor keeps the quotient finite when `b` is all
/// zero and `a` is not. A NaN element is ignored, as in `max_abs`.
///
/// # Panics
///
/// Panics when the lengths of `a` and `b` differ.
pub fn max_abs_diff_rel(a: &[Complex], b: &[Complex]) -> f64 {
    max_abs_diff(a, b) / max_abs(b).max(1e-300)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The max-abs family on literal slices, a NaN and the empty slice
    /// included.
    #[test]
    fn the_max_abs_family_matches_the_literal_slices() {
        let z = [
            Complex::new(3.0, 4.0),
            Complex::new(-1.0, 0.0),
            Complex::new(0.0, 2.0),
        ];
        assert_eq!(max_abs(&z), 5.0);
        assert_eq!(max_abs(&[]), 0.0);
        assert_eq!(
            max_abs(&[Complex::new(1.0, 0.0), Complex::new(f64::NAN, 0.0)]),
            1.0
        );
        assert_eq!(max_abs_diff(&z, &z), 0.0);
        let w = [
            Complex::new(3.0, 4.0),
            Complex::new(1.0, 0.0),
            Complex::new(0.0, 2.0),
        ];
        assert_eq!(max_abs_diff(&z, &w), 2.0);
        assert_eq!(max_abs_diff(&[], &[]), 0.0);
        let r = [3.0, -5.0, 0.25];
        assert_eq!(max_abs_real(&r), 5.0);
        assert_eq!(max_abs_real(&[]), 0.0);
        assert_eq!(max_abs_real(&[1.0, f64::NAN]), 1.0);
        assert_eq!(max_abs_diff_real(&r, &[3.0, -3.0, 2.25]), 2.0);
        assert_eq!(max_abs_diff_real(&[], &[]), 0.0);
    }

    /// `max_abs_diff_rel` is the absolute deviation over the largest
    /// modulus of the reference, `0.0` for two all-zero slices and huge
    /// for a departure from an all-zero reference.
    #[test]
    fn max_abs_diff_rel_cases() {
        let a = [Complex::new(1.0, 0.0), Complex::new(0.0, 5.0)];
        let b = [Complex::new(1.0, 0.0), Complex::new(0.0, 4.0)];
        assert_eq!(max_abs_diff_rel(&a, &b), 1.0 / 4.0);
        assert_eq!(max_abs_diff_rel(&a, &a), 0.0);
        assert_eq!(max_abs_diff_rel(&[], &[]), 0.0);
        let zero = [Complex::ZERO, Complex::ZERO];
        assert_eq!(max_abs_diff_rel(&zero, &zero), 0.0);
        assert!(max_abs_diff_rel(&[Complex::ONE], &[Complex::ZERO]) > 1e299);
    }

    /// `max_abs_diff` rejects vectors of different lengths.
    #[test]
    #[should_panic(expected = "max_abs_diff: length mismatch")]
    fn max_abs_diff_length_mismatch_panics() {
        let _ = max_abs_diff(&[Complex::ZERO], &[]);
    }

    /// `max_abs_diff_rel` rejects vectors of different lengths.
    #[test]
    #[should_panic(expected = "max_abs_diff: length mismatch")]
    fn max_abs_diff_rel_length_mismatch_panics() {
        let _ = max_abs_diff_rel(&[Complex::ZERO], &[]);
    }
}
