//
// Project : Fir (西湖)
// File    : src/math/minmax.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : argmax, argmin and nan_max
//

//! `argmax`, `argmin` and `nan_max`.

/// Index of the first largest element.
///
/// `values` is the searched slice. Comparisons are strict, so ties go to
/// the first extremum: a NaN at index 0 keeps index 0 and a later NaN is
/// skipped.
///
/// # Panics
/// Panics when `values` is empty.
pub fn argmax(values: &[f64]) -> usize {
    assert!(!values.is_empty(), "argmax: the slice is empty");
    let mut best = 0;
    for k in 1..values.len() {
        if values[k] > values[best] {
            best = k;
        }
    }
    best
}

/// Index of the first smallest element.
///
/// `values` is the searched slice. Comparisons are strict, so ties go to
/// the first extremum: a NaN at index 0 keeps index 0 and a later NaN is
/// skipped.
///
/// # Panics
/// Panics when `values` is empty.
pub fn argmin(values: &[f64]) -> usize {
    assert!(!values.is_empty(), "argmin: the slice is empty");
    let mut best = 0;
    for k in 1..values.len() {
        if values[k] < values[best] {
            best = k;
        }
    }
    best
}

/// `f64::max` that lets a NaN operand win (an error made of NaN fails).
///
/// `a` and `b` are the two operands. The result differs from `f64::max`
/// when an operand is a NaN; `f64::maximum`, which behaves this way, is not
/// stable on the project toolchain.
pub fn nan_max(a: f64, b: f64) -> f64 {
    if b.is_nan() || b > a { b } else { a }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ties go to the first extremum.
    #[test]
    fn argmax_and_argmin_pick_the_first_extremum() {
        let v = [3.0, 5.0, 5.0, 2.0];
        assert_eq!(argmax(&v), 1);
        assert_eq!(argmin(&v), 3);
        let flat = [7.0, 7.0, 7.0];
        assert_eq!(argmax(&flat), 0);
        assert_eq!(argmin(&flat), 0);
        let one = [4.0];
        assert_eq!(argmax(&one), 0);
        assert_eq!(argmin(&one), 0);
    }

    /// A NaN at index 0 keeps index 0; a later NaN is skipped.
    #[test]
    fn argmax_and_argmin_skip_nan() {
        let v = [f64::NAN, 1.0, 2.0];
        assert_eq!(argmax(&v), 0);
        assert_eq!(argmin(&v), 0);

        let v = [1.0, f64::NAN, 2.0, 0.5];
        assert_eq!(argmax(&v), 2);
        assert_eq!(argmin(&v), 3);
    }

    /// An empty slice has no largest element.
    #[test]
    #[should_panic(expected = "argmax: the slice is empty")]
    fn argmax_empty_panics() {
        argmax(&[]);
    }

    /// An empty slice has no smallest element.
    #[test]
    #[should_panic(expected = "argmin: the slice is empty")]
    fn argmin_empty_panics() {
        argmin(&[]);
    }

    /// `nan_max` lets a NaN operand win, unlike `f64::max`.
    #[test]
    fn nan_max_table() {
        assert_eq!(nan_max(1.0, 2.0), 2.0);
        assert_eq!(nan_max(2.0, 1.0), 2.0);
        assert!(nan_max(f64::NAN, 1.0).is_nan());
        assert!(nan_max(1.0, f64::NAN).is_nan());

        let v = [1.0, f64::NAN, 3.0];
        let with_nan_max = v.iter().fold(f64::NEG_INFINITY, |a, &b| nan_max(a, b));
        let with_max = v.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b));
        assert!(with_nan_max.is_nan());
        assert_eq!(with_max, 3.0);
    }
}
