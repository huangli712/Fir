//
// Project : Fir (西湖)
// File    : src/geometry/norm.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the length of a three-dimensional vector
//

/// Length `|v|`, the square root of `v . v`.
///
/// `v` is the vector; the zero vector gives `0.0`. The components are
/// combined as a hypotenuse, so the length neither overflows nor
/// underflows while it is representable.
pub fn norm(v: [f64; 3]) -> f64 {
    v[0].hypot(v[1]).hypot(v[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The length on literal vectors, the zero vector included; it neither
    /// overflows nor underflows where the square root of the dot product
    /// would.
    #[test]
    fn norm_matches_hand_computation_without_overflow_nor_underflow() {
        assert!((norm([3.0, 4.0, 0.0]) - 5.0).abs() < 1e-15);
        assert!((norm([0.0, 5.0, 12.0]) - 13.0).abs() < 1e-14);
        assert_eq!(norm([0.0; 3]), 0.0);
        let huge = norm([1e300, 1e300, 1e300]);
        assert!(huge.is_finite());
        assert!((huge / 1e300 - 3.0f64.sqrt()).abs() < 1e-15);
        assert!(norm([1e-300, 1e-300, 0.0]) > 0.0);
    }
}
