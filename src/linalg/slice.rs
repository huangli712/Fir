//
// Project : Fir (西湖)
// File    : src/linalg/slice.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : slice-level kernels on complex vectors, and the max-abs
//           reductions of complex and real slices
//

//!
//! Slice-level kernels and max-abs reductions.
//!

use crate::complex::Complex;

/// `dst += src` element-wise.
///
/// # Panics
/// Panics when the lengths of `dst` and `src` differ.
pub fn slice_incr_by(dst: &mut [Complex], src: &[Complex]) {
    assert_eq!(dst.len(), src.len(), "incr: length mismatch");
    for (d, s) in dst.iter_mut().zip(src) {
        *d += *s;
    }
}

/// `dst += alpha * src` element-wise.
///
/// `alpha` is the complex factor.
///
/// # Panics
/// Panics when the lengths of `dst` and `src` differ.
pub fn slice_incr_scaled(dst: &mut [Complex], src: &[Complex], alpha: Complex) {
    assert_eq!(dst.len(), src.len(), "incr: length mismatch");
    for (d, s) in dst.iter_mut().zip(src) {
        *d += *s * alpha;
    }
}

/// `dst *= a` element-wise.
///
/// `dst` is the slice to scale and `a` the complex factor.
pub fn slice_smul(dst: &mut [Complex], a: Complex) {
    for z in dst.iter_mut() {
        *z *= a;
    }
}

/// Inner product `sum_i conj(x_i) y_i`.
///
/// `x` and `y` are the two vectors; an empty slice gives `Complex::ZERO`.
///
/// # Panics
/// Panics when the lengths of `x` and `y` differ.
pub fn slice_dotc(x: &[Complex], y: &[Complex]) -> Complex {
    assert_eq!(x.len(), y.len(), "slice_dotc: length mismatch");
    x.iter()
        .zip(y)
        .fold(Complex::ZERO, |s, (&a, &b)| s + a.conj() * b)
}

/// Squared norm `sum_i |x_i|^2`.
///
/// `x` is the vector; an empty slice gives `0.0`.
pub fn slice_normsq(x: &[Complex]) -> f64 {
    x.iter().fold(0.0, |s, &a| s + a.abs_sqr())
}

/// Largest modulus of the elements of `x`; an empty slice gives `0.0`.
///
/// The fold uses `f64::max`, so a NaN element is ignored (contrast
/// `fir::math::nan_max`, which propagates NaN).
pub fn max_abs(x: &[Complex]) -> f64 {
    x.iter().map(|c| c.abs()).fold(0.0, f64::max)
}

/// Largest modulus of the element-wise differences of `a` and `b`; an
/// empty slice gives `0.0`. A NaN difference is ignored, as in `max_abs`.
///
/// # Panics
/// Panics when the lengths of `a` and `b` differ.
pub fn max_abs_diff(a: &[Complex], b: &[Complex]) -> f64 {
    assert_eq!(a.len(), b.len(), "max_abs_diff: length mismatch");
    a.iter()
        .zip(b)
        .map(|(x, y)| (*x - *y).abs())
        .fold(0.0, f64::max)
}

/// Largest absolute value of the elements of `x`; an empty slice gives
/// `0.0`. A NaN element is ignored, as in `max_abs`.
pub fn max_abs_f64(x: &[f64]) -> f64 {
    x.iter().map(|v| v.abs()).fold(0.0, f64::max)
}

/// Largest absolute value of the element-wise differences of `a` and `b`;
/// an empty slice gives `0.0`. A NaN difference is ignored, as in `max_abs`.
///
/// # Panics
/// Panics when the lengths of `a` and `b` differ.
pub fn max_abs_diff_f64(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len(), "max_abs_diff_f64: length mismatch");
    a.iter()
        .zip(b)
        .map(|(x, y)| (*x - *y).abs())
        .fold(0.0, f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::rng::{Lcg, Rng};

    /// Verbatim copy of the nQIST `dotc` (`src/xca_dlr/grid.rs:217-221`,
    /// `impl Scalar for Complex`), the reference of `slice_dotc`.
    fn nqist_dotc(x: &[Complex], y: &[Complex]) -> Complex {
        x.iter()
            .zip(y)
            .fold(Complex::ZERO, |s, (&a, &b)| s + a.conj() * b)
    }

    /// Verbatim copy of the nQIST `normsq` (`src/xca_dlr/grid.rs:222-224`),
    /// the reference of `slice_normsq`.
    fn nqist_normsq(x: &[Complex]) -> f64 {
        x.iter().fold(0.0, |s, &a| s + a.abs_sqr())
    }

    /// The kernels on literal vectors, against hand-computed results; empty
    /// slices are a no-op.
    #[test]
    fn incr_and_smul() {
        let u = [Complex::new(1.0, 1.0), Complex::new(-2.0, 0.5)];
        let v = [Complex::new(0.5, -1.0), Complex::new(2.0, 2.0)];
        let mut d = u;
        slice_incr_by(&mut d, &v);
        assert_eq!(d, [Complex::new(1.5, 0.0), Complex::new(0.0, 2.5)]);
        let mut d = u;
        slice_incr_scaled(&mut d, &v, Complex::new(0.0, 1.0));
        assert_eq!(d, [Complex::new(2.0, 1.5), Complex::new(-4.0, 2.5)]);
        let mut d = u;
        slice_smul(&mut d, Complex::new(2.0, 0.0));
        assert_eq!(d, [Complex::new(2.0, 2.0), Complex::new(-4.0, 1.0)]);
        let mut e: [Complex; 0] = [];
        slice_incr_by(&mut e, &[]);
        slice_incr_scaled(&mut e, &[], Complex::I);
        slice_smul(&mut e, Complex::I);
        assert_eq!(e, []);
    }

    /// The inner product and the squared norm on literal vectors, the empty
    /// slice included.
    #[test]
    fn dotc_and_normsq() {
        let x = [Complex::new(1.0, 1.0), Complex::new(-2.0, 0.5)];
        let y = [Complex::new(0.5, -1.0), Complex::new(2.0, 2.0)];
        // conj(x0) y0 = (1 - i)(0.5 - i) = -0.5 - 1.5i
        // conj(x1) y1 = (-2 - 0.5i)(2 + 2i) = -3 - 5i
        assert_eq!(slice_dotc(&x, &y), Complex::new(-3.5, -6.5));
        // |x0|^2 = 2 and |x1|^2 = 4.25
        assert_eq!(slice_normsq(&x), 6.25);
        assert_eq!(slice_dotc(&[], &[]), Complex::ZERO);
        assert_eq!(slice_normsq(&[]), 0.0);
    }

    /// The max-abs family on literal slices, a NaN and the empty slice
    /// included.
    #[test]
    fn max_abs_family() {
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
        assert_eq!(max_abs_f64(&r), 5.0);
        assert_eq!(max_abs_f64(&[]), 0.0);
        assert_eq!(max_abs_f64(&[1.0, f64::NAN]), 1.0);
        assert_eq!(max_abs_diff_f64(&r, &[3.0, -3.0, 2.25]), 2.0);
        assert_eq!(max_abs_diff_f64(&[], &[]), 0.0);
    }

    /// `slice_incr_by` rejects vectors of different lengths.
    #[test]
    #[should_panic(expected = "incr: length mismatch")]
    fn length_mismatch_panics_incr_by() {
        slice_incr_by(&mut [Complex::ZERO], &[Complex::ZERO, Complex::ZERO]);
    }

    /// `max_abs_diff` rejects vectors of different lengths.
    #[test]
    #[should_panic(expected = "max_abs_diff: length mismatch")]
    fn length_mismatch_panics_max_abs_diff() {
        let _ = max_abs_diff(&[Complex::ZERO], &[]);
    }

    /// `slice_dotc` rejects vectors of different lengths.
    #[test]
    #[should_panic(expected = "slice_dotc: length mismatch")]
    fn length_mismatch_panics_slice_dotc() {
        let _ = slice_dotc(&[Complex::ZERO], &[]);
    }

    /// `slice_dotc` and `slice_normsq` are bit for bit the nQIST bodies on
    /// 500 pseudo-random values.
    #[test]
    fn matches_nqist_scalar() {
        let mut rng = Lcg::new(3);
        let x: Vec<Complex> = (0..500).map(|_| rng.rand_complex(4.0)).collect();
        let y: Vec<Complex> = (0..500).map(|_| rng.rand_complex(4.0)).collect();
        assert_eq!(slice_dotc(&x, &y), nqist_dotc(&x, &y));
        assert_eq!(slice_normsq(&x), nqist_normsq(&x));
        assert_eq!(slice_normsq(&y), nqist_normsq(&y));
    }
}
