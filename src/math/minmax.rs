//
// Project : Fir (西湖)
// File    : src/math/minmax.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : argmax and argmin
//

/// Index of the first largest element.
///
/// `values` is the searched slice. Comparisons are strict, so ties go to
/// the first extremum: a NaN at index 0 keeps index 0 and a later NaN is
/// skipped.
///
/// # Panics
///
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
///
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
}
