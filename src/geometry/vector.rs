//
// Project : Fir (西湖)
// File    : src/geometry/vector.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the products, the length and the unit test of
//           three-dimensional vectors
//

use crate::complex::Complex;

/// Dot product `a . b`.
///
/// `a` and `b` are the two vectors.
pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Cross product `a x b`.
///
/// `a` and `b` are the two vectors.
pub fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Cross product `k x epsilon` of a real and a complex vector.
///
/// `k` is the real vector and `epsilon` the complex one.
pub fn cross_complex(k: [f64; 3], epsilon: [Complex; 3]) -> [Complex; 3] {
    [
        k[1] * epsilon[2] - k[2] * epsilon[1],
        k[2] * epsilon[0] - k[0] * epsilon[2],
        k[0] * epsilon[1] - k[1] * epsilon[0],
    ]
}

/// Length `|v|`, the square root of `v . v`.
///
/// `v` is the vector; the zero vector gives `0.0`. The components are
/// combined as a hypotenuse, so the length neither overflows nor
/// underflows while it is representable.
pub fn norm(v: [f64; 3]) -> f64 {
    v[0].hypot(v[1]).hypot(v[2])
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

    use std::array::from_fn;

    use crate::rng::{Lcg, Rng};

    /// A pseudo-random vector in the cube `[-2, 2)^3`.
    fn drawn(rng: &mut Lcg) -> [f64; 3] {
        from_fn(|_| (rng.next_f64() - 0.5) * 4.0)
    }

    /// The dot and cross products on literal vectors, against
    /// hand-computed results.
    #[test]
    fn dot_and_cross_match_hand_computation() {
        let a = [1.0, 2.0, 3.0];
        let b = [4.0, 5.0, 6.0];
        // 1 * 4 + 2 * 5 + 3 * 6 = 32
        assert_eq!(dot(a, b), 32.0);
        // (2 * 6 - 3 * 5, 3 * 4 - 1 * 6, 1 * 5 - 2 * 4) = (-3, 6, -3)
        assert_eq!(cross(a, b), [-3.0, 6.0, -3.0]);
        assert_eq!(cross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), [0.0, 0.0, 1.0]);
        // 1 * (-3) + 2 * 6 + 3 * (-3) = 0
        assert_eq!(dot(a, cross(a, b)), 0.0);
    }

    /// The cross product is anticommutative, orthogonal to its factors, of
    /// the squared length `|a|^2 |b|^2 - (a . b)^2`, and obeys the identity
    /// `a x (b x c) = b (a . c) - c (a . b)`, on 500 pseudo-random triples.
    #[test]
    fn cross_obeyes_the_identities() {
        let mut rng = Lcg::new(7);
        for _ in 0..500 {
            let a = drawn(&mut rng);
            let b = drawn(&mut rng);
            let c = drawn(&mut rng);
            let product = cross(a, b);
            assert_eq!(product.map(|x| -x), cross(b, a));
            assert!(dot(a, product).abs() < 1e-13);
            assert!(dot(b, product).abs() < 1e-13);
            let scale = dot(a, a) * dot(b, b);
            let expected = scale - dot(a, b).powi(2);
            assert!((dot(product, product) - expected).abs() < 1e-12 * scale);
            let nested = cross(a, cross(b, c));
            for i in 0..3 {
                let expected = b[i] * dot(a, c) - c[i] * dot(a, b);
                assert!((nested[i] - expected).abs() < 1e-12);
            }
        }
    }

    /// The cross product of a real and a complex vector on literal
    /// vectors, and equal to the real product when the complex vector is
    /// real, on 200 pseudo-random pairs.
    #[test]
    fn cross_complex_matches_hand_computation_and_the_real_product() {
        let k = [1.0, 2.0, 3.0];
        let epsilon = [
            Complex::new(1.0, 1.0),
            Complex::new(2.0, -1.0),
            Complex::new(3.0, 2.0),
        ];
        // 2 (3 + 2i) - 3 (2 - i) = 7i
        // 3 (1 + i) - (3 + 2i) = i
        // (2 - i) - 2 (1 + i) = -3i
        assert_eq!(
            cross_complex(k, epsilon),
            [
                Complex::new(0.0, 7.0),
                Complex::new(0.0, 1.0),
                Complex::new(0.0, -3.0)
            ]
        );
        let mut rng = Lcg::new(11);
        for _ in 0..200 {
            let k = drawn(&mut rng);
            let e = drawn(&mut rng);
            assert_eq!(
                cross_complex(k, e.map(Complex::from)),
                cross(k, e).map(Complex::from)
            );
        }
    }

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
