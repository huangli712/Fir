//
// Project : Fir (西湖)
// File    : src/linalg/slice.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : slice-level kernels on complex vectors
//

use crate::complex::Complex;

/// `dst += src` element-wise.
///
/// `dst` is the destination and `src` the vector added.
///
/// # Panics
///
/// Panics when the lengths of `dst` and `src` differ.
pub fn slice_incr_by(dst: &mut [Complex], src: &[Complex]) {
    assert_eq!(dst.len(), src.len(), "slice_incr_by: length mismatch");
    for (d, s) in dst.iter_mut().zip(src) {
        *d += *s;
    }
}

/// `dst += alpha * src` element-wise.
///
/// `dst` is the destination, `src` the vector added and `alpha` the
/// complex factor.
///
/// # Panics
///
/// Panics when the lengths of `dst` and `src` differ.
pub fn slice_incr_scaled(dst: &mut [Complex], src: &[Complex], alpha: Complex) {
    assert_eq!(dst.len(), src.len(), "slice_incr_scaled: length mismatch");
    for (d, s) in dst.iter_mut().zip(src) {
        *d += *s * alpha;
    }
}

/// `dst *= a` element-wise.
///
/// `dst` is the slice to scale and `a` the complex factor.
pub fn slice_scale(dst: &mut [Complex], a: Complex) {
    for z in dst.iter_mut() {
        *z *= a;
    }
}

/// Inner product `sum_i conj(x_i) y_i`.
///
/// `x` and `y` are the two vectors; an empty slice gives `Complex::ZERO`.
///
/// # Panics
///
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
pub fn slice_norm_sqr(x: &[Complex]) -> f64 {
    x.iter().fold(0.0, |s, &a| s + a.abs_sqr())
}

/// Norm `sqrt(sum_i |x_i|^2)`.
///
/// `x` is the vector; an empty slice gives `0.0`.
pub fn slice_norm(x: &[Complex]) -> f64 {
    slice_norm_sqr(x).sqrt()
}

/// `dst` scaled to the unit norm, in place.
///
/// `dst` is the vector to normalize. Every element is multiplied by the
/// reciprocal of the norm of `dst`; an empty slice is left as it is.
///
/// # Panics
///
/// Panics when the norm of `dst` is zero or not finite.
pub fn slice_normalize(dst: &mut [Complex]) {
    if dst.is_empty() {
        return;
    }
    let norm = slice_norm(dst);
    assert!(
        norm.is_finite() && norm > 0.0,
        "slice_normalize: the norm must be finite and positive, got {norm}"
    );
    slice_scale(dst, Complex::from(norm.recip()));
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::rng::{Lcg, Rng};

    /// Reference inner product written as a fold over the zipped vectors,
    /// the comparison target of `slice_dotc`.
    fn dotc_reference(x: &[Complex], y: &[Complex]) -> Complex {
        x.iter()
            .zip(y)
            .fold(Complex::ZERO, |s, (&a, &b)| s + a.conj() * b)
    }

    /// Reference squared norm written as a fold, the comparison target of
    /// `slice_norm_sqr`.
    fn norm_sqr_reference(x: &[Complex]) -> f64 {
        x.iter().fold(0.0, |s, &a| s + a.abs_sqr())
    }

    /// The kernels on literal vectors, against hand-computed results; empty
    /// slices are a no-op.
    #[test]
    fn slice_incr_by_slice_incr_scaled_and_slice_scale_match_hand_computation() {
        let u = [Complex::new(1.0, 1.0), Complex::new(-2.0, 0.5)];
        let v = [Complex::new(0.5, -1.0), Complex::new(2.0, 2.0)];
        let mut d = u;
        slice_incr_by(&mut d, &v);
        assert_eq!(d, [Complex::new(1.5, 0.0), Complex::new(0.0, 2.5)]);
        let mut d = u;
        slice_incr_scaled(&mut d, &v, Complex::new(0.0, 1.0));
        assert_eq!(d, [Complex::new(2.0, 1.5), Complex::new(-4.0, 2.5)]);
        let mut d = u;
        slice_scale(&mut d, Complex::new(2.0, 0.0));
        assert_eq!(d, [Complex::new(2.0, 2.0), Complex::new(-4.0, 1.0)]);
        let mut e: [Complex; 0] = [];
        slice_incr_by(&mut e, &[]);
        slice_incr_scaled(&mut e, &[], Complex::I);
        slice_scale(&mut e, Complex::I);
        assert_eq!(e, []);
    }

    /// `slice_incr_by` rejects vectors of different lengths.
    #[test]
    #[should_panic(expected = "slice_incr_by: length mismatch")]
    fn slice_incr_by_length_mismatch_panics() {
        slice_incr_by(&mut [Complex::ZERO], &[Complex::ZERO, Complex::ZERO]);
    }

    /// `slice_dotc` rejects vectors of different lengths.
    #[test]
    #[should_panic(expected = "slice_dotc: length mismatch")]
    fn slice_dotc_length_mismatch_panics() {
        let _ = slice_dotc(&[Complex::ZERO], &[]);
    }

    /// The inner product and the squared norm on literal vectors, the empty
    /// slice included.
    #[test]
    fn slice_dotc_and_slice_norm_sqr_match_hand_computation() {
        let x = [Complex::new(1.0, 1.0), Complex::new(-2.0, 0.5)];
        let y = [Complex::new(0.5, -1.0), Complex::new(2.0, 2.0)];
        // conj(x0) y0 = (1 - i)(0.5 - i) = -0.5 - 1.5i
        // conj(x1) y1 = (-2 - 0.5i)(2 + 2i) = -3 - 5i
        assert_eq!(slice_dotc(&x, &y), Complex::new(-3.5, -6.5));
        // |x0|^2 = 2 and |x1|^2 = 4.25
        assert_eq!(slice_norm_sqr(&x), 6.25);
        assert_eq!(slice_dotc(&[], &[]), Complex::ZERO);
        assert_eq!(slice_norm_sqr(&[]), 0.0);
    }

    /// `slice_dotc` and `slice_norm_sqr` are bit for bit the references on
    /// 500 pseudo-random values.
    #[test]
    fn slice_dotc_and_slice_norm_sqr_match_the_reference() {
        let mut rng = Lcg::new(3);
        let x: Vec<Complex> = (0..500).map(|_| rng.rand_complex(4.0)).collect();
        let y: Vec<Complex> = (0..500).map(|_| rng.rand_complex(4.0)).collect();
        assert_eq!(slice_dotc(&x, &y), dotc_reference(&x, &y));
        assert_eq!(slice_norm_sqr(&x), norm_sqr_reference(&x));
        assert_eq!(slice_norm_sqr(&y), norm_sqr_reference(&y));
    }

    /// The norm on literal vectors, the empty slice included.
    #[test]
    fn slice_norm_matches_hand_computation() {
        assert_eq!(slice_norm(&[Complex::new(3.0, 4.0)]), 5.0);
        assert_eq!(
            slice_norm(&[Complex::new(1.0, 1.0), Complex::new(1.0, -1.0)]),
            2.0
        );
        assert_eq!(slice_norm(&[]), 0.0);
    }

    /// `slice_normalize` brings a vector to the unit norm: a norm that is
    /// a power of two exactly, a pseudo-random vector element for element,
    /// and leaves an empty slice empty.
    #[test]
    fn slice_normalize_brings_a_vector_to_the_unit_norm() {
        let mut v = [Complex::new(1.0, 1.0), Complex::new(1.0, -1.0)];
        slice_normalize(&mut v);
        assert_eq!(v, [Complex::new(0.5, 0.5), Complex::new(0.5, -0.5)]);
        assert_eq!(slice_norm(&v), 1.0);
        let mut rng = Lcg::new(5);
        let mut w: Vec<Complex> = (0..200).map(|_| rng.rand_complex(4.0)).collect();
        let before = w.clone();
        slice_normalize(&mut w);
        let factor = Complex::from(norm_sqr_reference(&before).sqrt().recip());
        for (a, b) in w.iter().zip(&before) {
            assert_eq!(*a, *b * factor);
        }
        assert!((slice_norm(&w) - 1.0).abs() < 1e-15);
        let mut e: Vec<Complex> = Vec::new();
        slice_normalize(&mut e);
        assert!(e.is_empty());
    }

    /// A zero norm is rejected.
    #[test]
    #[should_panic(expected = "slice_normalize: the norm must be finite and positive, got 0")]
    fn slice_normalize_zero_norm_panics() {
        slice_normalize(&mut [Complex::ZERO]);
    }

    /// A norm that is not finite is rejected.
    #[test]
    #[should_panic(expected = "slice_normalize: the norm must be finite and positive, got inf")]
    fn slice_normalize_non_finite_norm_panics() {
        slice_normalize(&mut [Complex::new(f64::INFINITY, 0.0)]);
    }
}
