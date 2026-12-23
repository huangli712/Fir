//
// Project : Fir (西湖)
// File    : src/math/pade.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : Pade continued fractions through complex samples
//

use crate::complex::Complex;

/// The coefficients of the continued fraction of Vidberg and Serene
/// through the samples `values` at the points `points`.
///
/// `points` and `values` are the samples, of the same length `n >= 2`.
/// The fraction
/// `a[0] / (1 + a[1] (z - z[0]) / (1 + ... / (1 + a[n - 1] (z - z[n - 2]))))`
/// takes the value `values[k]` at `points[k]`; it is a rational function
/// with a numerator of degree `(n - 1) / 2` and a denominator of degree
/// `n / 2`, both rounded down. [`pade_evaluate`] evaluates it.
///
/// Returns `None` when a sample is not finite, two points coincide or
/// the samples cannot be interpolated by a fraction of this form: the
/// first value is zero while another is not, or a reciprocal difference
/// vanishes before the end. A fraction that ends early, a constant or
/// a single pole, gives zero coefficients from there on.
///
/// # Panics
///
/// Panics when `points` and `values` differ in length or hold fewer than
/// two samples.
pub fn pade_coefficients(points: &[Complex], values: &[Complex]) -> Option<Vec<Complex>> {
    assert_eq!(
        points.len(),
        values.len(),
        "pade_coefficients: {} points against {} values",
        points.len(),
        values.len()
    );
    let n = points.len();
    assert!(n >= 2, "pade_coefficients: at least two samples are needed");
    if points.iter().chain(values).any(|z| !z.is_finite()) {
        return None;
    }
    let mut coefficients = vec![Complex::ZERO; n];
    coefficients[0] = values[0];
    // g[i] is the reciprocal difference of the sample i after the levels
    // taken so far
    let mut g = values.to_vec();
    for p in 2..=n {
        let (base, anchor) = (points[p - 2], g[p - 2]);
        if anchor == Complex::ZERO {
            // the last coefficient vanishes, so the fraction ends there: it
            // takes the remaining samples only when their reciprocal
            // differences vanish as well
            return if g[p - 1..].iter().any(|x| *x != Complex::ZERO) {
                None
            } else {
                Some(coefficients)
            };
        }
        for i in (p - 1..n).rev() {
            let denominator = (points[i] - base) * g[i];
            if denominator == Complex::ZERO {
                return None;
            }
            g[i] = (anchor - g[i]) / denominator;
        }
        coefficients[p - 1] = g[p - 1];
    }
    Some(coefficients)
}

/// The value at `z` of the continued fraction of the coefficients
/// `coefficients` through the points `points`.
///
/// `points` and `coefficients` are those of [`pade_coefficients`], of the
/// same non-empty length, and `z` the point of evaluation.
///
/// Returns `None` when a denominator of the fraction vanishes at `z`.
///
/// # Panics
///
/// Panics when `points` and `coefficients` differ in length or are empty.
pub fn pade_evaluate(points: &[Complex], coefficients: &[Complex], z: Complex) -> Option<Complex> {
    assert_eq!(
        points.len(),
        coefficients.len(),
        "pade_evaluate: {} points against {} coefficients",
        points.len(),
        coefficients.len()
    );
    let n = coefficients.len();
    assert!(n >= 1, "pade_evaluate: at least one coefficient is needed");
    if n == 1 {
        return Some(coefficients[0]);
    }
    let mut denominator = Complex::ONE;
    for j in (1..n).rev() {
        if denominator == Complex::ZERO {
            return None;
        }
        denominator = Complex::ONE + coefficients[j] * (z - points[j - 1]) / denominator;
    }
    if denominator == Complex::ZERO {
        return None;
    }
    Some(coefficients[0] / denominator)
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::f64::consts::PI;

    use crate::rng::{Rng, Xorshift64};

    use crate::testing::{assert_close, assert_close_complex};

    /// The Matsubara points `i pi (m + 1/2)` and the values there of
    /// `1 / (z - a)`.
    fn pole_samples(n: usize, a: Complex) -> (Vec<Complex>, Vec<Complex>) {
        let points: Vec<Complex> = (0..n)
            .map(|m| Complex::new(0.0, PI * (2 * m + 1) as f64 / 2.0))
            .collect();
        let values: Vec<Complex> = points.iter().map(|&z| Complex::ONE / (z - a)).collect();
        (points, values)
    }

    /// `n` points on the positive imaginary axis and pseudo-random
    /// values of modulus below one.
    fn random_samples(n: usize, rng: &mut Xorshift64) -> (Vec<Complex>, Vec<Complex>) {
        let points: Vec<Complex> = (0..n)
            .map(|m| Complex::new(0.0, (2 * m + 1) as f64 * 0.37))
            .collect();
        let values: Vec<Complex> = (0..n).map(|_| rng.rand_complex(1.0)).collect();
        (points, values)
    }

    /// Coefficients in the form of Thiele's inverse differences, the
    /// comparison target of `pade_coefficients`: through an odd number
    /// of samples both fractions are the same rational function.
    fn thiele_coefficients_reference(points: &[Complex], values: &[Complex]) -> Vec<Complex> {
        let n = values.len();
        let mut a = vec![Complex::ZERO; n];
        a[0] = values[0];
        let mut work = values.to_vec();
        for r in 1..n {
            for i in r..n {
                work[i] = (points[i] - points[r - 1]) / (work[i] - a[r - 1]);
            }
            a[r] = work[r];
        }
        a
    }

    /// The fraction of the Thiele reference at `x`:
    /// `a[0] + (x - z[0]) / (a[1] + (x - z[1]) / (... / a[n - 1]))`.
    fn thiele_evaluate_reference(points: &[Complex], a: &[Complex], x: Complex) -> Complex {
        let n = a.len();
        let mut r = a[n - 1];
        for k in (1..n - 1).rev() {
            r = a[k] + (x - points[k]) / r;
        }
        a[0] + (x - points[0]) / r
    }

    /// The fraction takes the value of every sample, for several lengths.
    #[test]
    fn pade_interpolates_the_samples() {
        let mut rng = Xorshift64::new(0x1234_5678_9abc_def0);
        for n in [2, 3, 8, 15] {
            let (points, values) = random_samples(n, &mut rng);
            let coefficients = pade_coefficients(&points, &values).expect("coefficients");
            assert_eq!(coefficients.len(), n);
            for (z, g) in points.iter().zip(&values) {
                let got = pade_evaluate(&points, &coefficients, *z).expect("value");
                assert_close_complex(got, *g, 1e-13, 1e-13, "sample");
            }
        }
    }

    /// The samples of `1 / (z - a)` give that function back at other
    /// points; the third coefficient vanishes.
    #[test]
    fn pade_reproduces_a_single_pole() {
        let a = Complex::new(0.75, -0.3);
        let (points, values) = pole_samples(9, a);
        let coefficients = pade_coefficients(&points, &values).expect("coefficients");
        for z in [
            Complex::new(1.0, 0.05),
            Complex::new(-2.0, 0.1),
            Complex::new(0.0, 0.5),
        ] {
            let got = pade_evaluate(&points, &coefficients, z).expect("value");
            assert_close_complex(got, Complex::ONE / (z - a), 1e-13, 1e-13, "pole");
        }
        assert_close(coefficients[2].abs(), 0.0, 1e-13, 0.0, "coefficient");
    }

    /// Through an odd number of samples the fraction is that of the
    /// Thiele reference, at points off the samples.
    #[test]
    fn pade_matches_the_thiele_reference() {
        let mut rng = Xorshift64::new(0xfeed_beef);
        for n in [3, 5, 7, 9] {
            let (points, values) = random_samples(n, &mut rng);
            let coefficients = pade_coefficients(&points, &values).expect("coefficients");
            let reference = thiele_coefficients_reference(&points, &values);
            for _ in 0..4 {
                let x = rng.rand_complex(0.5);
                let got = pade_evaluate(&points, &coefficients, x).expect("value");
                let want = thiele_evaluate_reference(&points, &reference, x);
                assert_close_complex(got, want, 1e-11, 1e-11, "thiele");
            }
        }
    }

    /// Constant samples end the fraction: the coefficients after the first
    /// vanish and so does the evaluation, away from the samples.
    #[test]
    fn pade_constant_samples_end_the_fraction() {
        let value = Complex::new(2.0, -1.0);
        let points: Vec<Complex> = (0..5)
            .map(|m| Complex::new(m as f64, 0.5 * m as f64))
            .collect();
        let values = vec![value; 5];
        let coefficients = pade_coefficients(&points, &values).expect("coefficients");
        assert_eq!(coefficients[0], value);
        assert!(coefficients[1..].iter().all(|a| *a == Complex::ZERO));
        assert_eq!(
            pade_evaluate(&points, &coefficients, Complex::new(7.0, 3.0)),
            Some(value)
        );
    }

    /// Samples that are not finite, two equal points, a vanishing
    /// reciprocal difference and a zero first value before nonzero ones
    /// give no coefficients.
    #[test]
    fn pade_degenerate_samples_give_none() {
        let point = |re: f64, im: f64| Complex::new(re, im);
        // the first and the last value are equal, so the reciprocal
        // difference of the last sample vanishes after the second level
        let points = [point(0.0, 0.0), point(1.0, 0.0), point(2.0, 0.0)];
        let values = [point(1.0, 0.0), point(2.0, 0.0), point(1.0, 0.0)];
        assert_eq!(pade_coefficients(&points, &values), None);
        // two equal points
        let points = [point(0.0, 1.0), point(0.0, 1.0), point(0.0, 2.0)];
        let values = [point(1.0, 0.0), point(2.0, 0.0), point(3.0, 0.0)];
        assert_eq!(pade_coefficients(&points, &values), None);
        // a NaN value and an infinite point
        let points = [point(0.0, 1.0), point(0.0, 2.0)];
        let values = [point(f64::NAN, 0.0), point(2.0, 0.0)];
        assert_eq!(pade_coefficients(&points, &values), None);
        let points = [point(0.0, f64::INFINITY), point(0.0, 2.0)];
        let values = [point(1.0, 0.0), point(2.0, 0.0)];
        assert_eq!(pade_coefficients(&points, &values), None);
        // a zero first value before a nonzero one
        let points = [point(0.0, 1.0), point(0.0, 2.0), point(0.0, 3.0)];
        let values = [point(0.0, 0.0), point(2.0, 0.0), point(3.0, 0.0)];
        assert_eq!(pade_coefficients(&points, &values), None);
    }

    /// A single coefficient is the constant; with two coefficients the
    /// denominator vanishes at one point and only there.
    #[test]
    fn pade_evaluate_cases() {
        let constant = Complex::new(2.0, -1.0);
        assert_eq!(
            pade_evaluate(&[Complex::I], &[constant], Complex::ZERO),
            Some(constant)
        );
        // 1 / (1 + z): the second point is beyond the fraction
        let points = [Complex::ZERO, Complex::I];
        let coefficients = [Complex::ONE, Complex::ONE];
        assert_eq!(
            pade_evaluate(&points, &coefficients, Complex::ONE),
            Some(Complex::from(0.5))
        );
        assert_eq!(pade_evaluate(&points, &coefficients, -Complex::ONE), None);
    }

    /// Two samples are the least, and as many points as values.
    #[test]
    #[should_panic(expected = "pade_coefficients: at least two samples are needed")]
    fn pade_coefficients_fewer_than_two_samples_panics() {
        assert_eq!(
            pade_coefficients(&[Complex::I], &[Complex::ONE]),
            Some(vec![Complex::ONE])
        );
    }

    /// The lengths of the samples must agree.
    #[test]
    #[should_panic(expected = "pade_coefficients: 2 points against 3 values")]
    fn pade_coefficients_length_mismatch_panics() {
        let _ = pade_coefficients(&[Complex::I; 2], &[Complex::ONE; 3]);
    }

    /// The lengths of the points and the coefficients must agree.
    #[test]
    #[should_panic(expected = "pade_evaluate: 2 points against 1 coefficients")]
    fn pade_evaluate_length_mismatch_panics() {
        let _ = pade_evaluate(&[Complex::I; 2], &[Complex::ONE], Complex::ZERO);
    }
}
