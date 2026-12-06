//
// Project : Fir (西湖)
// File    : src/rng/traits.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the common interface of the deterministic pseudo-random generators
//

use std::f64::consts::PI;

use crate::complex::Complex;

/// The common interface of the deterministic pseudo-random generators.
///
/// The generators are deterministic: a seed fixes the whole stream, and
/// the streams are those of the three source projects, so that a ported
/// test draws the same values as before.
pub trait Rng {
    /// Advance the generator and return the next raw `u64`.
    fn next_u64(&mut self) -> u64;

    /// Uniform `f64` in `[0, 1)` carrying 53 random bits.
    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Standard normal `f64` (Box-Muller transform).
    fn randn(&mut self) -> f64 {
        let u1 = self.next_f64().max(1e-300);
        let u2 = self.next_f64();
        (-2.0 * u1.ln()).sqrt() * (2.0 * PI * u2).cos()
    }

    /// Uniform index in `0..n`: the top 31 bits of the next `u64`, taken
    /// modulo `n` (faithful to the Feynman helper). The distribution is
    /// exact when `n` divides `2^31`; otherwise the lower residues are
    /// slightly more likely (the modulo bias).
    ///
    /// `n` is the number of the admissible values.
    ///
    /// # Panics
    ///
    /// Panics when `n` is zero.
    fn random_usize(&mut self, n: usize) -> usize {
        assert!(n > 0, "random_usize: n must be positive");
        (self.next_u64() >> 33) as usize % n
    }

    /// Uniform complex number in the square `[-scale/2, scale/2)^2`; the
    /// real part is drawn first.
    ///
    /// `scale` is the width of the square.
    fn rand_complex(&mut self, scale: f64) -> Complex {
        let re = (self.next_f64() - 0.5) * scale;
        let im = (self.next_f64() - 0.5) * scale;
        Complex::new(re, im)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::rng::Lcg;
    use crate::rng::SplitMix64;

    /// The normal stream has zero mean and unit variance.
    #[test]
    fn randn_moments() {
        let mut s = SplitMix64::new(0x9E3779B97F4A7C15);
        let xs: Vec<f64> = (0..20_000).map(|_| s.randn()).collect();
        assert!(xs.iter().all(|x| x.is_finite()));
        let n = xs.len() as f64;
        let mean = xs.iter().sum::<f64>() / n;
        let var = xs.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / n;
        assert!(mean.abs() < 0.05, "mean {mean}");
        assert!((var - 1.0).abs() < 0.05, "variance {var}");
    }

    /// The unit stream stays in `[0, 1)` and is centered at one half.
    #[test]
    fn rand_unit_range_and_mean() {
        let mut s = SplitMix64::new(12345);
        let xs: Vec<f64> = (0..10_000).map(|_| s.next_f64()).collect();
        assert!(xs.iter().all(|&x| (0.0..1.0).contains(&x)));
        let mean = xs.iter().sum::<f64>() / xs.len() as f64;
        assert!((mean - 0.5).abs() < 0.02, "mean {mean}");
    }

    /// Both parts fill `[-scale/2, scale/2)` and are drawn from
    /// independent draws (the defect to catch is a stream with equal
    /// real and imaginary parts).
    #[test]
    fn rand_c64_scaled_range_and_independent_parts() {
        let mut s = SplitMix64::new(7);
        let xs: Vec<Complex> = (0..5000).map(|_| s.rand_complex(2.0)).collect();
        assert!(
            xs.iter()
                .all(|z| (-1.0..1.0).contains(&z.re) && (-1.0..1.0).contains(&z.im))
        );
        assert!(xs.iter().all(|z| z.re != z.im));
        let (mut re, mut im) = (0.0, 0.0);
        for z in &xs {
            re += z.re;
            im += z.im;
        }
        let n = xs.len() as f64;
        assert!(
            (re / n).abs() < 0.05 && (im / n).abs() < 0.05,
            "means {re} {im}"
        );
    }

    /// The complex draws are the sequence of the unit draws: six
    /// `rand_complex(2.0)` draws of one generator equal six manual
    /// `(u - 0.5) * 2.0` pairs built from `next_f64` of a second generator
    /// with the same seed, and the two generators are then in the same
    /// state.
    #[test]
    fn rand_block_is_the_sequence_of_draws() {
        let (mut a, mut b) = (SplitMix64::new(11), SplitMix64::new(11));
        let block: Vec<Complex> = (0..6).map(|_| a.rand_complex(2.0)).collect();
        let single: Vec<Complex> = (0..6)
            .map(|_| {
                let re = (b.next_f64() - 0.5) * 2.0;
                let im = (b.next_f64() - 0.5) * 2.0;
                Complex::new(re, im)
            })
            .collect();
        assert_eq!(block.len(), 6);
        assert!(block.iter().zip(&single).all(|(x, y)| x == y));
        assert_eq!(a.next_u64(), b.next_u64());
    }

    /// A zero range is rejected.
    #[test]
    #[should_panic(expected = "random_usize: n must be positive")]
    fn random_usize_rejects_zero() {
        let mut rng = Lcg::new(1);
        let _ = rng.random_usize(0);
    }
}
