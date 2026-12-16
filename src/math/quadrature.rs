//
// Project : Fir (西湖)
// File    : src/math/quadrature.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : Gauss-Legendre nodes and weights
//

use std::f64::consts::PI;

use crate::math::legendre;

/// Gauss-Legendre nodes and weights on `[-1, 1]` (Newton iteration from
/// the Chebyshev initial guess).
///
/// `n` is the number of points. The nodes come in ascending order and the
/// weights sum to 2.
///
/// # Panics
///
/// Panics when `n` is zero, or when the Newton iteration does not
/// converge.
pub fn gauss_legendre(n: usize) -> (Vec<f64>, Vec<f64>) {
    assert!(n >= 1, "gauss_legendre: n must be positive");
    let (mut x, mut w) = (vec![0.0; n], vec![0.0; n]);
    for i in 0..n / 2 {
        let mut xi = ((2 * i + 1) as f64 * PI / (2 * n) as f64).cos();
        let mut small_steps = 0;
        for _ in 0..200 {
            let (p, dp) = legendre(n, xi);
            let dx = -p / dp;
            xi += dx;
            if dx.abs() < 1e-14 {
                small_steps += 1;
            }
            if small_steps == 3 {
                break;
            }
        }
        assert_eq!(
            small_steps, 3,
            "the Gauss-Legendre Newton iteration did not converge"
        );
        x[i] = -xi;
        x[n - i - 1] = xi;
    }
    for i in 0..n / 2 + 1 {
        let (_, dp) = legendre(n, x[i]);
        let (p, _) = legendre(n + 1, x[i]);
        w[i] = -2.0 / ((n as f64 + 1.0) * dp * p);
        w[n - i - 1] = w[i];
    }
    (x, w)
}

/// Gauss-Legendre nodes and weights on `[a, b]`, the rule of
/// `gauss_legendre(n)` mapped onto the interval.
///
/// `n` is the number of points, `a` the lower end and `b` the upper end
/// of the interval. A node `x` of the rule on `[-1, 1]` becomes
/// `((b - a) x + a + b) / 2` and its weight is multiplied by `(b - a) / 2`,
/// so the weights sum to `b - a`; `a > b` gives descending nodes and
/// negative weights.
///
/// # Panics
///
/// Panics when `a` or `b` is not finite, when `n` is zero, or when the
/// Newton iteration does not converge.
pub fn gauss_legendre_on(n: usize, a: f64, b: f64) -> (Vec<f64>, Vec<f64>) {
    assert!(
        a.is_finite() && b.is_finite(),
        "gauss_legendre_on: the ends must be finite"
    );
    let (x, w) = gauss_legendre(n);
    let (half, mid) = ((b - a) / 2.0, (a + b) / 2.0);
    (
        x.iter().map(|xi| mid + half * xi).collect(),
        w.iter().map(|wi| half * wi).collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Number of Gauss-Legendre points used by the first test.
    const P: usize = 24;

    /// Symmetric nodes and weights, and exactness for polynomials up to degree
    /// `2 P - 1`.
    #[test]
    fn gauss_legendre_nodes_and_weights() {
        let (x, w) = gauss_legendre(P);
        for i in 0..P {
            assert!(
                (x[i] + x[P - 1 - i]).abs() < 1e-14,
                "the nodes must be symmetric"
            );
            assert!(
                (w[i] - w[P - 1 - i]).abs() < 1e-14,
                "the weights must be symmetric"
            );
        }
        // a P-point Gauss-Legendre rule is exact up to degree 2P - 1
        for degree in [0usize, 1, 20, 2 * P - 1] {
            let exact = if degree % 2 == 1 {
                0.0
            } else {
                2.0 / (degree as f64 + 1.0)
            };
            let got: f64 = x
                .iter()
                .zip(&w)
                .map(|(&xi, &wi)| wi * xi.powi(degree as i32))
                .sum();
            assert!(
                (got - exact).abs() < 1e-13,
                "degree {degree}: {got} instead of {exact}"
            );
        }
    }

    /// The one-point rule is the midpoint with the weight 2.
    #[test]
    fn gauss_legendre_one_point() {
        let (x, w) = gauss_legendre(1);
        assert_eq!(x.len(), 1);
        assert_eq!(w.len(), 1);
        assert!(x[0] == 0.0, "node {x:?} instead of [0.0]");
        assert!(w[0] == 2.0, "weight {w:?} instead of [2.0]");
    }

    /// A rule with 4 points integrates `x^k` on `[-1, 1]` exactly for
    /// `k` in `0..=7`.
    #[test]
    fn gauss_legendre_is_exact_for_polynomials() {
        let (x, w) = gauss_legendre(4);
        for k in 0..=7 {
            let got: f64 = x.iter().zip(&w).map(|(&xi, &wi)| wi * xi.powi(k)).sum();
            let want = (1.0 - (-1.0f64).powi(k + 1)) / (k + 1) as f64;
            assert!((got - want).abs() < 1e-14, "x^{k}: {got} instead of {want}");
        }
    }

    /// Nodes are mirror symmetric, weights come in equal pairs and the
    /// weights sum to 2.
    #[test]
    fn gauss_legendre_symmetric_and_normalized() {
        for n in 1..=12 {
            let (x, w) = gauss_legendre(n);
            for i in 0..n {
                assert!(
                    (x[i] + x[n - 1 - i]).abs() < 1e-15,
                    "n = {n}: the nodes must be symmetric"
                );
                assert!(
                    (w[i] - w[n - 1 - i]).abs() < 1e-15,
                    "n = {n}: the weights must be symmetric"
                );
            }
            let sum: f64 = w.iter().sum();
            assert!(
                (sum - 2.0).abs() < 1e-14,
                "n = {n}: the weights sum to {sum} instead of 2"
            );
        }
    }

    /// A rule without points is rejected.
    #[test]
    #[should_panic(expected = "gauss_legendre: n must be positive")]
    fn gauss_legendre_zero_points_panics() {
        gauss_legendre(0);
    }

    /// The one-point rule on `[a, b]`: the midpoint of the interval with
    /// its length as the weight.
    #[test]
    fn gauss_legendre_on_one_point() {
        assert_eq!(gauss_legendre_on(1, 0.0, 1.0), (vec![0.5], vec![1.0]));
        assert_eq!(gauss_legendre_on(1, 2.0, 5.0), (vec![3.5], vec![3.0]));
    }

    /// A rule with 4 points integrates `x^k` on `[2, 5]` exactly for `k`
    /// in `0..=7`, and its weights sum to the length of the interval.
    #[test]
    fn gauss_legendre_on_is_exact_for_polynomials() {
        let (x, w) = gauss_legendre_on(4, 2.0, 5.0);
        for k in 0..=7 {
            let got: f64 = x.iter().zip(&w).map(|(&xi, &wi)| wi * xi.powi(k)).sum();
            let want = (5.0f64.powi(k + 1) - 2.0f64.powi(k + 1)) / (k + 1) as f64;
            let error = (got - want).abs() / want.abs().max(1.0);
            assert!(error < 1e-13, "x^{k}: {got} instead of {want}");
        }
        let sum: f64 = w.iter().sum();
        assert!((sum - 3.0).abs() < 1e-14, "the weights sum to {sum}");
    }

    /// The rule on `[0, 1]` is the rule on `[-1, 1]` mapped by hand, and
    /// swapping the ends maps every node to its mirror image with the
    /// weight negated.
    #[test]
    fn gauss_legendre_on_is_the_mapped_rule() {
        let (x, w) = gauss_legendre_on(5, 0.0, 1.0);
        let (m, wm) = gauss_legendre(5);
        for i in 0..5 {
            assert!((x[i] - (m[i] + 1.0) / 2.0).abs() < 1e-15);
            assert!((w[i] - wm[i] / 2.0).abs() < 1e-15);
        }
        let (xr, wr) = gauss_legendre_on(5, 1.0, 0.0);
        for i in 0..5 {
            assert!((x[i] + xr[i] - 1.0).abs() < 1e-15);
            assert!((w[i] + wr[i]).abs() < 1e-15);
        }
    }

    /// A rule without points is rejected on an interval too.
    #[test]
    #[should_panic(expected = "gauss_legendre: n must be positive")]
    fn gauss_legendre_on_zero_points_panics() {
        gauss_legendre_on(0, 0.0, 1.0);
    }

    /// An end that is not finite is rejected.
    #[test]
    #[should_panic(expected = "gauss_legendre_on: the ends must be finite")]
    fn gauss_legendre_on_non_finite_end_panics() {
        gauss_legendre_on(2, 0.0, f64::INFINITY);
    }
}
