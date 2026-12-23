//
// Project : Fir (西湖)
// File    : src/testing/matrix.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : closeness predicates and assertions for dense matrices
//

use crate::linalg::DenseMat;

use crate::testing::closeness::check_tolerances;
use crate::testing::is_close_complex;

/// Whether two dense matrices of the same shape agree element by element.
///
/// `a` and `b` are the two matrices, `atol` the absolute and `rtol` the
/// relative tolerance. Every element of `a` is compared with
/// [`is_close_complex`] to its counterpart; matrices of different shapes
/// never agree.
///
/// # Panics
///
/// Panics when a tolerance is negative or not finite.
pub fn is_close_mat(a: &DenseMat, b: &DenseMat, atol: f64, rtol: f64) -> bool {
    check_tolerances(atol, rtol, "is_close_mat");
    (a.nrows(), a.ncols()) == (b.nrows(), b.ncols())
        && a.as_slice()
            .iter()
            .zip(b.as_slice())
            .all(|(x, y)| is_close_complex(*x, *y, atol, rtol))
}

/// Asserts that two dense matrices of the same shape agree element by
/// element.
///
/// `a` and `b` are the two matrices, `atol` the absolute and `rtol` the
/// relative tolerance, and `what` the label of the comparison; the first
/// failing element is reported as `{what}[{i}][{j}]`.
///
/// # Panics
///
/// Panics when a tolerance is negative or not finite, when the shapes
/// differ, or when an element of `a` is not close to its counterpart.
pub fn assert_close_mat(a: &DenseMat, b: &DenseMat, atol: f64, rtol: f64, what: &str) {
    check_tolerances(atol, rtol, "assert_close_mat");
    assert_eq!(
        (a.nrows(), a.ncols()),
        (b.nrows(), b.ncols()),
        "{what}: shape mismatch, got {}x{} and {}x{}",
        a.nrows(),
        a.ncols(),
        b.nrows(),
        b.ncols()
    );
    let cols = a.ncols();
    for (k, (x, y)) in a.as_slice().iter().zip(b.as_slice()).enumerate() {
        if !is_close_complex(*x, *y, atol, rtol) {
            panic!(
                "{what}[{}][{}]: got {x}, expected {y}, |diff| = {} > {}",
                k / cols,
                k % cols,
                (*x - *y).abs(),
                atol + rtol * y.abs()
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::complex::Complex;

    /// A real matrix of two rows and three columns and its copy.
    fn matrices() -> (DenseMat, DenseMat) {
        let data = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        (
            DenseMat::from_real(2, 3, &data),
            DenseMat::from_real(2, 3, &data),
        )
    }

    /// Equal matrices and a perturbation below the tolerance agree; a
    /// larger perturbation, matrices of other shapes and a NaN do not.
    #[test]
    fn is_close_mat_cases() {
        let (a, mut b) = matrices();
        assert!(is_close_mat(&a, &b, 0.0, 0.0));
        b.set(1, 2, Complex::from(6.0 + 1e-13));
        assert!(is_close_mat(&a, &b, 1e-12, 0.0));
        assert!(!is_close_mat(&a, &b, 0.0, 0.0));
        assert!(!is_close_mat(&a, &b.transpose(), 100.0, 0.0));
        let flat = DenseMat::from_real(1, 6, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert!(!is_close_mat(&a, &flat, 100.0, 0.0));
        b.set(0, 0, Complex::new(f64::NAN, 0.0));
        assert!(!is_close_mat(&a, &b, 100.0, 0.0));
    }

    /// A negative tolerance is rejected by the predicate.
    #[test]
    #[should_panic(expected = "is_close_mat: tolerances must be finite and non-negative")]
    fn is_close_mat_negative_tolerance_panics() {
        let (a, b) = matrices();
        is_close_mat(&a, &b, -1.0, 0.0);
    }

    /// The passing path of the assertion stays silent.
    #[test]
    fn assert_close_mat_accepts_equal_matrices() {
        let (a, b) = matrices();
        assert_close_mat(&a, &b, 0.0, 0.0, "g");
    }

    /// The first failing element is reported with its row and column.
    #[test]
    #[should_panic(expected = "g[1][0]: got")]
    fn assert_close_mat_reports_the_first_element() {
        let (a, mut b) = matrices();
        b.set(1, 0, Complex::from(4.5));
        assert_close_mat(&a, &b, 0.0, 0.0, "g");
    }

    /// Matrices of different shapes are rejected before any comparison.
    #[test]
    #[should_panic(expected = "g: shape mismatch, got 2x3 and 3x2")]
    fn assert_close_mat_reports_a_shape_mismatch() {
        let (a, b) = matrices();
        assert_close_mat(&a, &b.transpose(), 1.0, 1.0, "g");
    }

    /// A NaN tolerance is rejected by the assertion.
    #[test]
    #[should_panic(expected = "assert_close_mat: tolerances must be finite and non-negative")]
    fn assert_close_mat_nan_tolerance_panics() {
        let (a, b) = matrices();
        assert_close_mat(&a, &b, 0.0, f64::NAN, "g");
    }
}
