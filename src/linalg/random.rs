//
// Project : Fir (西湖)
// File    : src/linalg/random.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : pseudo-random Hermitian matrices and unit vectors
//

use crate::complex::Complex;
use crate::linalg::DenseMat;
use crate::rng::Rng;

use crate::linalg::slice_norm_sqr;

/// A pseudo-random complex vector of unit norm.
///
/// The `dim` elements draw their real and imaginary parts independently
/// from `[-0.5, 0.5)` and are all scaled by the reciprocal of the Euclidean
/// norm.
///
/// `dim` is the number of elements and `rng` the generator; the real
/// part of an element is drawn first, so `2 * dim` values are consumed.
/// `dim = 0` gives an empty vector.
pub fn random_unit_vector(dim: usize, rng: &mut impl Rng) -> Vec<Complex> {
    let mut v: Vec<Complex> = (0..dim)
        .map(|_| Complex::new(rng.next_f64() - 0.5, rng.next_f64() - 0.5))
        .collect();
    let factor = slice_norm_sqr(&v).sqrt().recip();
    for x in v.iter_mut() {
        *x = x.scale(factor);
    }
    v
}

/// A pseudo-random Hermitian `n x n` matrix.
///
/// The entries lie in `[-0.5, 0.5)`: the upper triangle is filled with
/// independent draws, the lower triangle holds their conjugates and the
/// diagonal is real.
///
/// `n` is the matrix size, `real` selects a real symmetric matrix (no
/// imaginary part is drawn) and `rng` the generator. For every element
/// of the upper triangle the imaginary part is drawn first, then the
/// real part; the diagonal draws the real part only, so `n * n` values
/// are consumed in the complex and `n * (n + 1) / 2` in the real case.
///
/// # Panics
///
/// Panics when `n` is zero.
pub fn random_hermitian_matrix(n: usize, real: bool, rng: &mut impl Rng) -> DenseMat {
    let mut a = DenseMat::zeros(n);
    for i in 0..n {
        a.set(i, i, Complex::new(rng.next_f64() - 0.5, 0.0));
        for j in (i + 1)..n {
            let im = if real { 0.0 } else { rng.next_f64() - 0.5 };
            let z = Complex::new(rng.next_f64() - 0.5, im);
            a.set(i, j, z);
            a.set(j, i, if real { z } else { z.conj() });
        }
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::rng::{Lcg, SplitMix64, Xorshift64};

    use crate::linalg::slice_norm_sqr;

    /// Reference unit vector that normalizes with a complex multiplication,
    /// the comparison target of `random_unit_vector`.
    fn random_unit_vector_reference(dim: usize, rng: &mut Xorshift64) -> Vec<Complex> {
        let mut v: Vec<Complex> = (0..dim)
            .map(|_| Complex::new(rng.next_f64() - 0.5, rng.next_f64() - 0.5))
            .collect();
        let factor = Complex::from(slice_norm_sqr(&v).sqrt().recip());
        for x in v.iter_mut() {
            *x *= factor;
        }
        v
    }

    /// The golden values of `Xorshift64` seeded with `0x123456789abcdef0`
    /// for `dim = 3`, and the six draws consumed.
    #[test]
    fn random_unit_vector_golden() {
        let mut rng = Xorshift64::new(0x1234_5678_9abc_def0);
        let v = random_unit_vector(3, &mut rng);
        let want = [
            Complex::new(0.6486465149614706, -0.5901630607678829),
            Complex::new(-0.3185598900256122, -0.09769169644219909),
            Complex::new(-0.33770894473702023, 0.07677146534452899),
        ];
        assert_eq!(v, want);
        assert_eq!(rng.next_f64(), 0.19497932028647413);
    }

    /// Equal to the reference, and of unit norm for several dimensions, seeds
    /// and generators.
    #[test]
    fn random_unit_vector_has_unit_norm_and_matches_the_reference() {
        for seed in [1u64, 2, 3, 0xfeed_beef] {
            for dim in 1..=9 {
                let (mut a, mut b) = (Xorshift64::new(seed), Xorshift64::new(seed));
                let v = random_unit_vector(dim, &mut a);
                assert_eq!(v, random_unit_vector_reference(dim, &mut b));
                assert_eq!(a.next_u64(), b.next_u64());
                assert!((slice_norm_sqr(&v) - 1.0).abs() < 1e-14);
            }
            let mut rng = Lcg::new(seed);
            let v = random_unit_vector(5, &mut rng);
            assert_eq!(v.len(), 5);
            assert!((slice_norm_sqr(&v) - 1.0).abs() < 1e-14);
        }
    }

    /// A zero length gives an empty vector.
    #[test]
    fn random_unit_vector_of_zero_length_is_empty() {
        let mut rng = Xorshift64::new(1);
        assert!(random_unit_vector(0, &mut rng).is_empty());
    }

    /// The draw order: for every element of the upper triangle the imaginary
    /// part first, then the real part, and only the real part on the diagonal;
    /// the golden values are those of `Xorshift64` seeded with
    /// `0x123456789abcdef0`.
    #[test]
    fn random_hermitian_matrix_golden() {
        let mut rng = Xorshift64::new(0x1234_5678_9abc_def0);
        let a = random_hermitian_matrix(3, false, &mut rng);
        let upper = [
            ((0, 0), Complex::new(0.49414142347266254, 0.0)),
            (
                (0, 1),
                Complex::new(-0.2426801561215528, -0.4495885019071558),
            ),
            (
                (0, 2),
                Complex::new(-0.25726798005183804, -0.0744219121323344),
            ),
            ((1, 1), Complex::new(0.05848479918169469, 0.0)),
            (
                (1, 2),
                Complex::new(0.12110258236735927, -0.30502067971352587),
            ),
            ((2, 2), Complex::new(-0.37728923513377643, 0.0)),
        ];
        for ((i, j), want) in upper {
            assert_eq!(a.get(i, j), want);
            if i != j {
                assert_eq!(a.get(j, i), want.conj());
            }
        }
        // nine draws were consumed
        assert_eq!(rng.next_f64(), 0.5350590168186123);
    }

    /// With `real` set no imaginary part is drawn: the matrix is real
    /// symmetric and six draws are consumed for `n = 3`.
    #[test]
    fn random_hermitian_matrix_real_golden() {
        let mut rng = Xorshift64::new(0x1234_5678_9abc_def0);
        let a = random_hermitian_matrix(3, true, &mut rng);
        let upper = [
            ((0, 0), Complex::new(0.49414142347266254, 0.0)),
            ((0, 1), Complex::new(-0.4495885019071558, 0.0)),
            ((0, 2), Complex::new(-0.2426801561215528, 0.0)),
            ((1, 1), Complex::new(-0.0744219121323344, 0.0)),
            ((1, 2), Complex::new(-0.25726798005183804, 0.0)),
            ((2, 2), Complex::new(0.05848479918169469, 0.0)),
        ];
        for ((i, j), want) in upper {
            assert_eq!(a.get(i, j), want);
            assert_eq!(a.get(j, i), want);
        }
        assert_eq!(rng.next_f64(), 0.19497932028647413);
    }

    /// For several sizes and generators the matrix is Hermitian with
    /// entries in `[-0.5, 0.5)`, real on the diagonal, and symmetric
    /// with zero imaginary parts when `real` is set.
    #[test]
    fn random_hermitian_matrix_is_hermitian() {
        for n in 1..=6 {
            let a = random_hermitian_matrix(n, false, &mut Lcg::new(0x51ed_270b));
            assert_eq!((a.nrows(), a.ncols()), (n, n));
            assert!(a.is_hermitian(0.0));
            for i in 0..n {
                for j in 0..n {
                    let z = a.get(i, j);
                    assert!((-0.5..0.5).contains(&z.re) && (-0.5..0.5).contains(&z.im));
                    assert_eq!(a.get(j, i), z.conj());
                }
                assert_eq!(a.get(i, i).im.to_bits(), 0);
            }
            let b = random_hermitian_matrix(n, true, &mut SplitMix64::new(99));
            assert!(b.is_hermitian(0.0));
            assert_eq!(b, b.transpose());
            for i in 0..n {
                for j in 0..n {
                    assert_eq!(b.get(i, j).im.to_bits(), 0);
                }
            }
        }
    }

    /// A zero size is rejected.
    #[test]
    #[should_panic(expected = "DenseMat shape must be >= 1, got 0x0")]
    fn random_hermitian_matrix_zero_size_panics() {
        let _ = random_hermitian_matrix(0, false, &mut Xorshift64::new(1));
    }
}
