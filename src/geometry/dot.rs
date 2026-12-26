//
// Project : Fir (西湖)
// File    : src/geometry/dot.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the dot product of three-dimensional vectors, and the unit
//           test built on it
//

/// Dot product `a . b`.
///
/// `a` and `b` are the two vectors.
pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Whether `v` is of unit length.
///
/// `v` is the vector and `tolerance` the largest admissible value of
/// `|v . v - 1|`.
pub fn is_unit(v: [f64; 3], tolerance: f64) -> bool {
    (dot(v, v) - 1.0).abs() <= tolerance
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The dot product on literal vectors, against a hand-computed
    /// result.
    #[test]
    fn dot_matches_hand_computation() {
        let a = [1.0, 2.0, 3.0];
        let b = [4.0, 5.0, 6.0];
        // 1 * 4 + 2 * 5 + 3 * 6 = 32
        assert_eq!(dot(a, b), 32.0);
    }

    /// The unit test on literal vectors: the coordinate axes whatever the
    /// tolerance, the others refused; a vector of the length `1 + 1e-6` is
    /// refused by `2e-6` and admitted by `2.1e-6`.
    #[test]
    fn is_unit_separates_the_unit_vectors_from_the_others() {
        assert!(is_unit([1.0, 0.0, 0.0], 0.0));
        assert!(is_unit([0.0, 0.0, -1.0], 0.0));
        assert!(!is_unit([2.0, 0.0, 0.0], 1e-12));
        assert!(!is_unit([0.0; 3], 1e-12));
        let v = [1.0 + 1e-6, 0.0, 0.0];
        // v . v - 1 = 2e-6 + 1e-12
        assert!(!is_unit(v, 2.0e-6));
        assert!(is_unit(v, 2.1e-6));
    }
}
