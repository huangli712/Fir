//
// Project : Fir (西湖)
// File    : src/math/linspace.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : equidistant points
//

//!
//! Equidistant points.
//!

/// `n` equidistant points from `a` to `b`.
///
/// `a` is the first point, `b` the last one and `n` the number of points.
/// The `n - 1` first points follow `a + (b - a) * i as f64 / (n - 1) as f64`
/// (the operation order of the KadanoffBaym inline `linspace`) and the last
/// point is exactly `b`.
///
/// # Panics
/// Panics when `n` is zero.
pub fn linspace(a: f64, b: f64, n: usize) -> Vec<f64> {
    assert!(n >= 1, "linspace: n must be positive");
    if n == 1 {
        return vec![a];
    }
    let mut x: Vec<f64> = (0..n - 1)
        .map(|i| a + (b - a) * i as f64 / (n - 1) as f64)
        .collect();
    x.push(b);
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::f64::consts::TAU;

    /// KadanoffBaym `tests/fourier/integrals.rs:57-61`: the inline `linspace`
    /// of the integral tests, verbatim.
    fn kb_linspace(a: f64, b: f64, n: usize) -> Vec<f64> {
        (0..n)
            .map(|i| a + (b - a) * i as f64 / (n - 1) as f64)
            .collect()
    }

    /// The first `n - 1` points follow the formula and the last one is
    /// exactly `b`.
    #[test]
    fn linspace_endpoints_and_interior() {
        let x = linspace(0.0, 1.0, 5);
        assert_eq!(x.len(), 5);
        for (got, want) in x.iter().zip([0.0, 0.25, 0.5, 0.75, 1.0]) {
            assert!(got == &want, "{x:?}");
        }

        let x = linspace(0.1, 0.3, 7);
        assert_eq!(x.len(), 7);
        assert!(x[0] == 0.1, "{x:?}");
        assert!(x[6] == 0.3, "{x:?}");
        for (i, got) in x.iter().enumerate().take(6).skip(1) {
            let want = 0.1 + (0.3 - 0.1) * i as f64 / 6.0;
            assert!(
                (got - want).abs() < 1e-15,
                "x[{i}] = {got} instead of {want}"
            );
        }
    }

    /// A single point is the start.
    #[test]
    fn linspace_single_point() {
        assert_eq!(linspace(4.0, 9.0, 1), vec![4.0]);
    }

    /// Bit for bit the inline formula of KadanoffBaym on all points but the
    /// last.
    #[test]
    fn linspace_matches_the_inline_formula() {
        for (a, b, n) in [
            (-1.0, 1.0, 33),
            (0.0, TAU, 100),
            (2.5, -2.5, 17),
            (1e-3, 5e-3, 9),
        ] {
            let x = linspace(a, b, n);
            let want = kb_linspace(a, b, n);
            assert_eq!(x.len(), n);
            for i in 0..n - 1 {
                assert_eq!(x[i].to_bits(), want[i].to_bits(), "({a}, {b}, {n})[{i}]");
            }
        }
    }

    /// A rule without points is rejected.
    #[test]
    #[should_panic(expected = "linspace: n must be positive")]
    fn linspace_zero_points_panics() {
        linspace(0.0, 1.0, 0);
    }
}
