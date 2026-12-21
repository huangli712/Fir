//
// Project : Fir (西湖)
// File    : src/math/gaussian.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the Gaussian of unit area
//

use std::f64::consts::PI;

/// The Gaussian of standard deviation `sigma` centered at `x0`, evaluated
/// at `x`: `exp(-(x - x0)^2 / (2 sigma^2)) / (sigma sqrt(2 pi))`, which
/// integrates to one over the real axis.
///
/// `x` is the evaluation point, `x0` the center and `sigma` the standard
/// deviation.
pub fn gaussian(x: f64, x0: f64, sigma: f64) -> f64 {
    (-((x - x0) * (x - x0)) / (2.0 * sigma * sigma)).exp() / (sigma * (2.0 * PI).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::math::{gauss_legendre_on, linspace};

    /// Reference Gaussian in the scaled form, the comparison target of
    /// `gaussian`.
    fn gaussian_reference(x: f64, x0: f64, sigma: f64) -> f64 {
        (-0.5 * ((x - x0) / sigma).powi(2)).exp() / (sigma * (2.0 * PI).sqrt())
    }

    /// Peak value `1 / (sigma sqrt(2 pi))`, the `exp(-1/2)` points at
    /// `x0 +- sigma`, symmetry, and a hand-computed value.
    #[test]
    fn gaussian_shape() {
        let (x0, sigma) = (2.0, 0.5);
        let peak = gaussian(x0, x0, sigma);
        assert_eq!(peak, 2.0 / (2.0 * PI).sqrt());
        let right = gaussian(2.5, x0, sigma);
        assert!((right / peak - (-0.5f64).exp()).abs() < 1e-15);
        let left = gaussian(1.5, x0, sigma);
        assert_eq!(left, right);
        assert_eq!(gaussian(1.0, 0.0, 1.0), (-0.5f64).exp() / (2.0 * PI).sqrt());
    }

    /// Within rounding of the reference over a grid of points, centers
    /// and widths.
    #[test]
    fn gaussian_matches_the_reference() {
        for x in linspace(-3.0, 5.0, 17) {
            for (x0, sigma) in [(1.0, 0.5), (1.0, 2.0), (-1.0, 0.25)] {
                let reference = gaussian_reference(x, x0, sigma);
                assert!((gaussian(x, x0, sigma) - reference).abs() <= 1e-14 * reference);
            }
        }
    }

    /// The integral over twelve standard deviations on each side is one,
    /// by the Gauss-Legendre rule.
    #[test]
    fn gaussian_integrates_to_one() {
        for (x0, sigma) in [(0.75, 0.4), (-3.0, 2.0)] {
            let (x, w) = gauss_legendre_on(64, x0 - 12.0 * sigma, x0 + 12.0 * sigma);
            let integral: f64 = x
                .iter()
                .zip(&w)
                .map(|(&t, &wt)| gaussian(t, x0, sigma) * wt)
                .sum();
            assert!((integral - 1.0).abs() < 1e-12, "integral {integral}");
        }
    }
}
