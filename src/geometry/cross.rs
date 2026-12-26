//
// Project : Fir (西湖)
// File    : src/geometry/cross.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the cross products of three-dimensional vectors: of two real
//           vectors, and of a real with a complex one
//

use crate::complex::Complex;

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

#[cfg(test)]
mod tests {
    use super::*;

    use std::array::from_fn;

    use crate::rng::{Lcg, Rng};

    use crate::geometry::dot::dot;

    /// A pseudo-random vector in the cube `[-2, 2)^3`.
    fn drawn(rng: &mut Lcg) -> [f64; 3] {
        from_fn(|_| (rng.next_f64() - 0.5) * 4.0)
    }

    /// The cross product on literal vectors, against hand-computed
    /// results, and orthogonal to its first factor.
    #[test]
    fn cross_matches_hand_computation() {
        let a = [1.0, 2.0, 3.0];
        let b = [4.0, 5.0, 6.0];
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
}
