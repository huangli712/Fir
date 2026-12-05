//
// Project : Fir (西湖)
// File    : src/math/gauss_legendre.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : Legendre recurrence and Gauss-Legendre rules
//

//!
//! The Legendre recurrence and Gauss-Legendre rules.
//!

use std::f64::consts::PI;

/// Legendre polynomial `P_n(x)` and its derivative, by the three-term recurrence.
///
/// `n` is the degree and `x` the evaluation point.
///
/// At `x = 1` or `x = -1` and `n >= 2` the derivative is a NaN (the 0 / 0
/// of the source formula, kept on purpose).
pub fn legendre(n: usize, x: f64) -> (f64, f64) {
    if n == 0 {
        return (1.0, 0.0);
    }
    if n == 1 {
        return (x, 1.0);
    }
    // (p_prev2, p_prev1) = (P_{i-1}, P_i) starting from (P_0, P_1); the
    // recurrence evaluates P_{i+1} with the same operations as cppdlr.
    let (mut p_prev2, mut p_prev1) = (1.0, x);
    for i in 1..n {
        let p = ((2 * i + 1) as f64 * x * p_prev1 - i as f64 * p_prev2) / (i + 1) as f64;
        p_prev2 = p_prev1;
        p_prev1 = p;
    }
    (p_prev1, n as f64 * (x * p_prev1 - p_prev2) / (x * x - 1.0))
}

/// Gauss-Legendre nodes and weights on `[-1, 1]` (Newton iteration from
/// the Chebyshev initial guess, as in cppdlr).
///
/// `n` is the number of points. The nodes come in ascending order and the
/// weights sum to 2.
///
/// # Panics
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Number of Gauss-Legendre points used by the ported test.
    const P: usize = 24;

    /// nQIST `gauss_legendre_nodes_and_weights`: symmetric nodes and weights,
    /// and exactness for polynomials up to degree `2 P - 1`.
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
        // Gauss-Legendre quadrature is exact for polynomials up to degree 2P - 1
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
        println!(
            "gauss_legendre({P}): sum of weights - 2 = {:.3e}",
            w.iter().sum::<f64>() - 2.0
        );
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

    /// `P_0` to `P_5` against the explicit formulas, and the derivative
    /// column against a central difference.
    #[test]
    fn legendre_recurrence_values() {
        let x = 0.3;
        let (p, dp) = legendre(0, x);
        assert!(p == 1.0 && dp == 0.0);
        let (p, dp) = legendre(1, x);
        assert!(p == x && dp == 1.0);
        let p2 = (3.0 * x * x - 1.0) / 2.0;
        let p3 = (5.0 * x * x * x - 3.0 * x) / 2.0;
        let p4 = (35.0 * x * x * x * x - 30.0 * x * x + 3.0) / 8.0;
        let p5 = (63.0 * x * x * x * x * x - 70.0 * x * x * x + 15.0 * x) / 8.0;
        for (n, want) in [(2, p2), (3, p3), (4, p4), (5, p5)] {
            let (p, dp) = legendre(n, x);
            assert!(
                (p - want).abs() < 1e-15,
                "P_{n}({x}): {p} instead of {want}"
            );
            // central difference of the recurrence values as the reference
            let h = 1e-6;
            let reference = (legendre(n, x + h).0 - legendre(n, x - h).0) / (2.0 * h);
            assert!(
                (dp - reference).abs() < 1e-6,
                "P'{n}({x}): {dp} instead of {reference}"
            );
        }
    }

    /// A rule without points is rejected.
    #[test]
    #[should_panic(expected = "gauss_legendre: n must be positive")]
    fn gauss_legendre_zero_points_panics() {
        gauss_legendre(0);
    }
}
