//
// Project : Fir (西湖)
// File    : src/math/trapezoid.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the composite trapezoidal rule
//

/// Composite trapezoidal rule over equidistant samples.
///
/// `y` holds the samples of the integrand and `step` is the spacing of
/// the sampling points. The result is
/// `step * (sum(y) - (y[0] + y_last) / 2)` in the operation order of the
/// RustED test helper; a single sample integrates to `0.0`.
///
/// # Panics
/// Panics when `y` is empty.
pub fn trapezoid(y: &[f64], step: f64) -> f64 {
    assert!(!y.is_empty(), "trapezoid: the slice is empty");
    step * (y.iter().sum::<f64>() - 0.5 * (y[0] + y[y.len() - 1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::f64::consts::PI;

    use crate::math::linspace;

    /// Verbatim copy of the RustED test helper
    /// (`src/spectroscopy/xas.rs:421-424`, `src/spectroscopy/rixs.rs:369-372`),
    /// the reference of `trapezoid`.
    fn rusted_trapezoid(y: &[f64], step: f64) -> f64 {
        step * (y.iter().sum::<f64>() - 0.5 * (y[0] + y[y.len() - 1]))
    }

    /// Hand-computed values on literal samples; a single sample
    /// integrates to zero.
    #[test]
    fn trapezoid_literal_samples() {
        assert_eq!(trapezoid(&[1.0, 2.0, 3.0], 0.5), 2.0);
        assert_eq!(trapezoid(&[3.0, 5.0], 2.0), 8.0);
        assert_eq!(trapezoid(&[7.0], 1.0), 0.0);
        assert_eq!(trapezoid(&[-1.0, 4.0, -2.0], 1.0), 2.5);
    }

    /// The rule is exact for a linear function and bit-identical to the
    /// RustED helper on sine samples.
    #[test]
    fn trapezoid_linear_and_rusted_reference() {
        let x = linspace(0.0, 1.0, 11);
        assert!((trapezoid(&x, 0.1) - 0.5).abs() < 1e-12);
        let w = linspace(0.0, PI, 1001);
        let step = PI / 1000.0;
        let y: Vec<f64> = w.iter().map(|t| t.sin()).collect();
        assert_eq!(trapezoid(&y, step), rusted_trapezoid(&y, step));
    }

    /// Halving the step divides the error of the sine integral by four
    /// (second order).
    #[test]
    fn trapezoid_second_order() {
        let error = |n: usize| {
            let y: Vec<f64> = linspace(0.0, PI, n + 1).iter().map(|t| t.sin()).collect();
            (trapezoid(&y, PI / n as f64) - 2.0).abs()
        };
        let ratio = error(100) / error(200);
        assert!((ratio - 4.0).abs() < 0.01, "error ratio {ratio}");
    }

    /// An empty sample slice is rejected.
    #[test]
    #[should_panic(expected = "trapezoid: the slice is empty")]
    fn trapezoid_empty_panics() {
        let _ = trapezoid(&[], 1.0);
    }
}
