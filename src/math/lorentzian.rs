//
// Project : Fir (西湖)
// File    : src/math/lorentzian.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the Lorentzian of unit area
//

use std::f64::consts::PI;

/// The Lorentzian of half width `gamma` centred at `x0`, evaluated at
/// `x`: `gamma / (PI * ((x - x0)^2 + gamma^2))`, which integrates to one
/// over the real axis.
///
/// `x` is the evaluation point, `x0` the centre and `gamma` the half
/// width at half maximum.
pub fn lorentzian(x: f64, x0: f64, gamma: f64) -> f64 {
    gamma / (PI * ((x - x0) * (x - x0) + gamma * gamma))
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::f64::consts::PI;

    use crate::math::{linspace, trapezoid};

    /// Verbatim copy of the KadanoffBaym test helper
    /// (`tests/fourier/spectral.rs:29-31`), the reference of `lorentzian`.
    fn lorentz_reference(w: f64, eps: f64, eta: f64) -> f64 {
        eta / (PI * ((w - eps) * (w - eps) + eta * eta))
    }

    /// Verbatim copy of the nQIST test helper (`src/spectral.rs:449-451`).
    fn lorentz_powi_reference(x: f64, eps: f64, gamma: f64) -> f64 {
        gamma / (PI * ((x - eps).powi(2) + gamma * gamma))
    }

    /// Peak value `1 / (PI * gamma)`, half maximum at `x0 +- gamma`,
    /// symmetry, and two hand-computed values.
    #[test]
    fn lorentzian_shape() {
        let peak = lorentzian(2.0, 2.0, 0.5);
        assert_eq!(peak, 2.0 / PI);
        let half = lorentzian(2.5, 2.0, 0.5);
        assert!((half - 0.5 * peak).abs() < 1e-15 * peak);
        let left = lorentzian(1.5, 2.0, 0.5);
        assert!((left - half).abs() < 1e-15 * peak);
        assert_eq!(lorentzian(1.0, 0.0, 1.0), 1.0 / (2.0 * PI));
        assert_eq!(lorentzian(3.0, 2.0, 0.5), 0.5 / (PI * 1.25));
    }

    /// Bit-identical to the KadanoffBaym helper and within rounding of
    /// the nQIST one.
    #[test]
    fn lorentzian_matches_the_references() {
        for x in linspace(-3.0, 5.0, 17) {
            for gamma in [0.1, 0.5, 2.0] {
                assert_eq!(lorentzian(x, 1.0, gamma), lorentz_reference(x, 1.0, gamma));
                let reference = lorentz_powi_reference(x, 1.0, gamma);
                assert!((lorentzian(x, 1.0, gamma) - reference).abs() <= 1e-14 * reference);
            }
        }
    }

    /// The integral between two points is the difference of the
    /// arctangent antiderivative, divided by `PI`.
    #[test]
    fn lorentzian_integrates_to_the_arctangent() {
        let (x0, gamma) = (0.75, 0.4);
        let x = linspace(-40.0, 50.0, 18001);
        let step = 90.0 / 18000.0;
        let y: Vec<f64> = x.iter().map(|&t| lorentzian(t, x0, gamma)).collect();
        let integral = trapezoid(&y, step);
        let exact = (((50.0 - x0) / gamma).atan() - ((-40.0 - x0) / gamma).atan()) / PI;
        assert!(
            (integral - exact).abs() < 1e-6,
            "integral {integral}, exact {exact}"
        );
    }
}
