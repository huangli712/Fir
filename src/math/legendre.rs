//
// Project : Fir (西湖)
// File    : src/math/legendre.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : Legendre polynomial and derivative by the three-term recurrence
//

/// Legendre polynomial `P_n(x)` and its derivative, by the three-term
/// recurrence.
///
/// `n` is the degree and `x` the evaluation point.
///
/// At `x = 1` or `x = -1` and `n >= 2` the derivative is a NaN: the
/// numerator and the denominator `x * x - 1.0` both vanish there, and this
/// is not guarded on purpose.
pub fn legendre(n: usize, x: f64) -> (f64, f64) {
    if n == 0 {
        return (1.0, 0.0);
    }
    if n == 1 {
        return (x, 1.0);
    }
    // (p_prev2, p_prev1) = (P_{i-1}, P_i) starting from (P_0, P_1); the
    // recurrence evaluates P_{i+1}.
    let (mut p_prev2, mut p_prev1) = (1.0, x);
    for i in 1..n {
        let p = ((2 * i + 1) as f64 * x * p_prev1 - i as f64 * p_prev2) / (i + 1) as f64;
        p_prev2 = p_prev1;
        p_prev1 = p;
    }
    (p_prev1, n as f64 * (x * p_prev1 - p_prev2) / (x * x - 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
