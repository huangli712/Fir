//
// Project : Fir (西湖)
// File    : src/testing/closeness.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : closeness predicates and assertions
//

use crate::complex::Complex;

/// Rejects a tolerance that is negative or not finite.
///
/// `atol` and `rtol` are the tolerances and `name` the function named in
/// the message.
pub(super) fn check_tolerances(atol: f64, rtol: f64, name: &str) {
    assert!(
        atol.is_finite() && atol >= 0.0 && rtol.is_finite() && rtol >= 0.0,
        "{name}: tolerances must be finite and non-negative"
    );
}

/// Whether `a` is close to the reference `b`.
///
/// `a` and `b` are the two values, `atol` the absolute and `rtol` the
/// relative tolerance.
///
/// Close means `a == b` or, when both operands are finite,
/// `|a - b| <= atol + rtol * |b|`. Equal infinities are therefore close,
/// unequal infinities and any NaN are not; the finiteness requirement is
/// essential, because `rtol * |b|` is infinite for an infinite `b`. When
/// the difference or the tolerance is not finite, both operands are
/// halved (exact for normal values) and the halved values are compared.
///
/// # Panics
///
/// Panics when a tolerance is negative or not finite.
pub fn is_close(a: f64, b: f64, atol: f64, rtol: f64) -> bool {
    check_tolerances(atol, rtol, "is_close");
    if a == b {
        return true;
    }
    if !a.is_finite() || !b.is_finite() {
        return false;
    }
    let diff = (a - b).abs();
    let tol = atol + rtol * b.abs();
    if diff.is_finite() && tol.is_finite() {
        return diff <= tol;
    }
    // overflow guard: the difference of the halved operands is finite
    let diff = (a / 2.0 - b / 2.0).abs();
    let tol = atol / 2.0 + rtol * (b / 2.0).abs();
    diff <= tol
}

/// Whether `a` is close to the reference `b`.
///
/// `a` and `b` are the two values, `atol` the absolute and `rtol` the
/// relative tolerance.
///
/// Close means `a == b` or, when both operands are finite,
/// `|a - b| <= atol + rtol * |b|` with the modulus. Equal infinities are
/// therefore close, unequal infinities and any NaN are not. When the
/// modulus of `a - b`, that of `b`, or the tolerance is not finite, both
/// operands and `atol` are scaled by 0.25 and compared again: halving is
/// not enough, because the modulus of a halved difference can still
/// overflow.
///
/// # Panics
///
/// Panics when a tolerance is negative or not finite.
pub fn is_close_complex(a: Complex, b: Complex, atol: f64, rtol: f64) -> bool {
    check_tolerances(atol, rtol, "is_close_complex");
    if a == b {
        return true;
    }
    if !a.is_finite() || !b.is_finite() {
        return false;
    }
    let diff = (a - b).abs();
    let tol = atol + rtol * b.abs();
    if diff.is_finite() && tol.is_finite() {
        return diff <= tol;
    }
    // overflow guard: the modulus of the scaled difference is finite
    let a = a.scale(0.25);
    let b = b.scale(0.25);
    let diff = (a - b).abs();
    let tol = atol * 0.25 + rtol * b.abs();
    diff <= tol
}

/// Whether two slices of the same length agree element by element.
///
/// `a` and `b` are the two slices, `atol` the absolute and `rtol` the
/// relative tolerance. Every element of `a` is compared with
/// [`is_close`] to its counterpart; slices of different lengths never
/// agree, and empty slices do.
///
/// # Panics
///
/// Panics when a tolerance is negative or not finite.
pub fn is_close_slices(a: &[f64], b: &[f64], atol: f64, rtol: f64) -> bool {
    check_tolerances(atol, rtol, "is_close_slices");
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| is_close(*x, *y, atol, rtol))
}

/// Whether two slices of the same length agree element by element.
///
/// `a` and `b` are the two slices, `atol` the absolute and `rtol` the
/// relative tolerance. Every element of `a` is compared with
/// [`is_close_complex`] to its counterpart; slices of different lengths
/// never agree, and empty slices do.
///
/// # Panics
///
/// Panics when a tolerance is negative or not finite.
pub fn is_close_complex_slices(a: &[Complex], b: &[Complex], atol: f64, rtol: f64) -> bool {
    check_tolerances(atol, rtol, "is_close_complex_slices");
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| is_close_complex(*x, *y, atol, rtol))
}

/// Asserts that `a` is close to the reference `b`.
///
/// `a` and `b` are the two values, `atol` the absolute and `rtol` the
/// relative tolerance, and `what` the label of the comparison in the
/// message.
///
/// # Panics
///
/// Panics when a tolerance is negative or not finite, or when `a` is not
/// close to `b`.
pub fn assert_close(a: f64, b: f64, atol: f64, rtol: f64, what: &str) {
    check_tolerances(atol, rtol, "assert_close");
    assert!(
        is_close(a, b, atol, rtol),
        "{what}: got {a}, expected {b}, |diff| = {} > {}",
        (a - b).abs(),
        atol + rtol * b.abs()
    );
}

/// Asserts that `a` is close to the reference `b`.
///
/// `a` and `b` are the two values, `atol` the absolute and `rtol` the
/// relative tolerance, and `what` the label of the comparison in the
/// message.
///
/// # Panics
///
/// Panics when a tolerance is negative or not finite, or when `a` is not
/// close to `b`.
pub fn assert_close_complex(a: Complex, b: Complex, atol: f64, rtol: f64, what: &str) {
    check_tolerances(atol, rtol, "assert_close_complex");
    assert!(
        is_close_complex(a, b, atol, rtol),
        "{what}: got {a}, expected {b}, |diff| = {} > {}",
        (a - b).abs(),
        atol + rtol * b.abs()
    );
}

/// Asserts that two slices of the same length agree element by element.
///
/// `a` and `b` are the two slices, `atol` the absolute and `rtol` the
/// relative tolerance, and `what` the label of the comparison; the first
/// failing element is reported as `{what}[{k}]`. Empty slices are close.
///
/// # Panics
///
/// Panics when a tolerance is negative or not finite, when the lengths
/// differ, or when an element of `a` is not close to its counterpart.
pub fn assert_close_slices(a: &[f64], b: &[f64], atol: f64, rtol: f64, what: &str) {
    check_tolerances(atol, rtol, "assert_close_slices");
    assert_eq!(
        a.len(),
        b.len(),
        "{what}: length mismatch, got {} and {}",
        a.len(),
        b.len()
    );
    for (k, (x, y)) in a.iter().zip(b).enumerate() {
        assert_close(*x, *y, atol, rtol, &format!("{what}[{k}]"));
    }
}

/// Asserts that two slices of the same length agree element by element.
///
/// `a` and `b` are the two slices, `atol` the absolute and `rtol` the
/// relative tolerance, and `what` the label of the comparison; the first
/// failing element is reported as `{what}[{k}]`. Empty slices are close.
///
/// # Panics
///
/// Panics when a tolerance is negative or not finite, when the lengths
/// differ, or when an element of `a` is not close to its counterpart.
pub fn assert_close_complex_slices(a: &[Complex], b: &[Complex], atol: f64, rtol: f64, what: &str) {
    check_tolerances(atol, rtol, "assert_close_complex_slices");
    assert_eq!(
        a.len(),
        b.len(),
        "{what}: length mismatch, got {} and {}",
        a.len(),
        b.len()
    );
    for (k, (x, y)) in a.iter().zip(b).enumerate() {
        assert_close_complex(*x, *y, atol, rtol, &format!("{what}[{k}]"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table of cases for the real predicate.
    #[test]
    fn is_close_table() {
        let table = [
            ((1.0, 1.0, 0.0, 0.0), true),
            ((1.0, 1.0 + 1e-12, 1e-10, 0.0), true),
            ((1.0, 1.1, 0.0, 0.05), false),
            ((1.0, 1.1, 0.0, 0.2), true),
            ((f64::INFINITY, f64::INFINITY, 0.0, 0.0), true),
            ((f64::INFINITY, f64::NEG_INFINITY, 1.0, 1.0), false),
            ((f64::NAN, f64::NAN, 1.0, 1.0), false),
            ((-0.0, 0.0, 0.0, 0.0), true),
            ((f64::MAX, -f64::MAX, 0.0, 1.5), false),
            ((f64::MAX, -f64::MAX, 0.0, 2.5), true),
            ((f64::MAX, f64::MAX * 0.6, 0.0, 1.5), true),
        ];
        for ((a, b, atol, rtol), want) in table {
            assert_eq!(
                is_close(a, b, atol, rtol),
                want,
                "is_close({a}, {b}, {atol}, {rtol})"
            );
        }
    }

    /// A table of cases for the complex predicate.
    #[test]
    fn is_close_complex_table() {
        let z = Complex::new(1.0, 2.0);
        assert!(is_close_complex(z, z, 0.0, 0.0));
        assert!(is_close_complex(
            Complex::new(0.0, 3.0),
            Complex::new(0.0, 4.0),
            0.0,
            0.25
        ));
        assert!(!is_close_complex(
            Complex::new(1.0, 0.0),
            Complex::new(f64::NAN, 0.0),
            1.0,
            1.0
        ));
        let a = Complex::new(f64::MAX, f64::MAX);
        let b = Complex::new(-f64::MAX, -f64::MAX);
        assert!(!is_close_complex(a, b, 0.0, 1.5));
        assert!(is_close_complex(a, b, 0.0, 4.0));
        let c = Complex::new(f64::MAX * 0.6, f64::MAX * 0.6);
        assert!(is_close_complex(a, c, 0.0, 1.5));
    }

    /// Equal and tolerance-close slices agree, a single off element and
    /// slices of different lengths do not, and empty slices do.
    #[test]
    fn is_close_slices_table() {
        assert!(is_close_slices(&[1.0, 2.0], &[1.0, 2.0], 0.0, 0.0));
        assert!(is_close_slices(
            &[1.0, 2.0],
            &[1.0 + 1e-12, 2.0],
            1e-10,
            0.0
        ));
        assert!(is_close_slices(
            &[f64::INFINITY],
            &[f64::INFINITY],
            0.0,
            0.0
        ));
        assert!(is_close_slices(&[], &[], 0.0, 0.0));
        assert!(!is_close_slices(&[1.0, 2.0], &[1.0, 2.5], 0.0, 0.0));
        assert!(!is_close_slices(&[f64::NAN], &[f64::NAN], 1.0, 1.0));
        assert!(!is_close_slices(&[1.0], &[1.0, 2.0], 1.0, 1.0));
        assert!(!is_close_slices(&[1.0, 2.0], &[1.0], 1.0, 1.0));
    }

    /// The complex predicate follows the same cases, with the modulus.
    #[test]
    fn is_close_complex_slices_table() {
        let a = [Complex::new(0.0, 3.0), Complex::ONE];
        let b = [Complex::new(0.0, 4.0), Complex::ONE];
        assert!(is_close_complex_slices(&a, &b, 0.0, 0.25));
        assert!(is_close_complex_slices(&a, &a, 0.0, 0.0));
        assert!(is_close_complex_slices(&[], &[], 0.0, 0.0));
        assert!(!is_close_complex_slices(&a, &b, 0.0, 0.2));
        assert!(!is_close_complex_slices(
            &[Complex::ONE],
            &[Complex::new(f64::NAN, 0.0)],
            1.0,
            1.0
        ));
        assert!(!is_close_complex_slices(&a, &b[..1], 1.0, 1.0));
    }

    /// A negative tolerance is rejected before the lengths are compared.
    #[test]
    #[should_panic(expected = "is_close_slices: tolerances must be finite and non-negative")]
    fn is_close_slices_negative_tolerance_panics() {
        is_close_slices(&[1.0], &[], -1.0, 0.0);
    }

    /// A negative tolerance is rejected.
    #[test]
    #[should_panic(expected = "is_close: tolerances must be finite and non-negative")]
    fn is_close_negative_tolerance_panics() {
        is_close(0.0, 0.0, -1.0, 0.0);
    }

    /// A NaN tolerance is rejected by the complex predicate.
    #[test]
    #[should_panic(
        expected = "is_close_complex_slices: tolerances must be finite and non-negative"
    )]
    fn is_close_complex_slices_nan_tolerance_panics() {
        is_close_complex_slices(&[Complex::ONE], &[], 0.0, f64::NAN);
    }

    /// A NaN tolerance is rejected.
    #[test]
    #[should_panic(expected = "is_close: tolerances must be finite and non-negative")]
    fn is_close_nan_tolerance_panics() {
        is_close(0.0, 0.0, 0.0, f64::NAN);
    }

    /// The message names the label, the values and the tolerance.
    #[test]
    #[should_panic(expected = "solver error: got 1.25, expected 1, |diff| = 0.25 > 0")]
    fn assert_close_reports_the_label() {
        assert_close(1.25, 1.0, 0.0, 0.0, "solver error");
    }

    /// The first failing element is reported with its index.
    #[test]
    #[should_panic(expected = "values[2]: got")]
    fn assert_close_slices_reports_the_first_index() {
        assert_close_slices(&[1.0, 2.0, 3.0], &[1.0, 2.0, 3.5], 0.0, 0.0, "values");
    }

    /// Slices of different lengths are rejected before any comparison.
    #[test]
    #[should_panic(expected = "values: length mismatch, got 2 and 3")]
    fn assert_close_slices_reports_a_length_mismatch() {
        assert_close_slices(&[1.0, 2.0], &[1.0, 2.0, 3.0], 0.0, 0.0, "values");
    }

    /// Empty slices are close, and the passing path of every assertion
    /// stays silent.
    #[test]
    fn empty_slices_are_close() {
        assert_close_slices(&[], &[], 0.0, 0.0, "empty");
        assert_close_complex_slices(&[], &[], 0.0, 0.0, "empty");
        assert_close(1.0, 1.0 + 1e-12, 1e-10, 0.0, "scalars");
        assert_close_complex(
            Complex::new(0.0, 3.0),
            Complex::new(0.0, 4.0),
            0.0,
            0.25,
            "complex",
        );
        assert_close_slices(&[1.0, 2.0], &[1.0, 2.0], 0.0, 0.0, "slices");
        assert_close_complex_slices(&[Complex::ONE], &[Complex::ONE], 0.0, 0.0, "complex slices");
    }
}
