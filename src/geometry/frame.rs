//
// Project : Fir (西湖)
// File    : src/geometry/frame.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : orthonormal frames attached to a direction
//

use crate::geometry::{cross, dot, norm};

/// An axis whose squared sine of the angle to `z` is at most this amount
/// counts as lying along `z`.
const ALONG_Z: f64 = 1e-12;

/// The transverse frame `(e_1, e_2)` of the unit vector `axis`, right
/// handed with it: `e_1` is the unit vector along `axis x z`. When the
/// axis lies along `z`, `e_1` is the normalized projection of `x` onto
/// the plane perpendicular to `axis`. `e_2` is `axis x e_1`.
///
/// `axis` is the direction, to be of unit length: only then is the frame
/// orthonormal and transverse. The axis counts as lying along `z` when the
/// squared sine of its angle to `z` is at most `1e-12`.
pub fn transverse(axis: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let mut first = cross(axis, [0.0, 0.0, 1.0]);
    if dot(first, first) <= ALONG_Z {
        first = [
            1.0 - axis[0] * axis[0],
            -axis[0] * axis[1],
            -axis[0] * axis[2],
        ];
    }
    let length = norm(first);
    let first = first.map(|x| x / length);
    (first, cross(axis, first))
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::rng::{Lcg, Rng};

    /// The coordinate axes: along `z` the first vector is `x`; along `y`
    /// it is `x` as well, with the frame `(x, -z)`.
    #[test]
    fn transverse_of_the_coordinate_axes_matches_hand_computation() {
        assert_eq!(
            transverse([0.0, 0.0, 1.0]),
            ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0])
        );
        assert_eq!(
            transverse([0.0, 0.0, -1.0]),
            ([1.0, 0.0, 0.0], [0.0, -1.0, 0.0])
        );
        assert_eq!(
            transverse([0.0, 1.0, 0.0]),
            ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0])
        );
        assert_eq!(
            transverse([1.0, 0.0, 0.0]),
            ([0.0, -1.0, 0.0], [0.0, 0.0, -1.0])
        );
    }

    /// The frame is orthonormal, transverse and right handed with the axis
    /// on 500 pseudo-random directions, within `1e-14`.
    #[test]
    fn transverse_is_orthonormal_and_right_handed() {
        let mut rng = Lcg::new(13);
        for _ in 0..500 {
            let drawn = std::array::from_fn(|_| (rng.next_f64() - 0.5) * 4.0);
            let length = norm(drawn);
            let axis = drawn.map(|x| x / length);
            let (first, second) = transverse(axis);
            assert!((dot(first, first) - 1.0).abs() < 1e-14);
            assert!((dot(second, second) - 1.0).abs() < 1e-14);
            assert!(dot(axis, first).abs() < 1e-14);
            assert!(dot(axis, second).abs() < 1e-14);
            assert!(dot(first, second).abs() < 1e-14);
            let handed = cross(first, second);
            for i in 0..3 {
                assert!((handed[i] - axis[i]).abs() < 1e-14);
            }
        }
    }

    /// Near `z` the projection of `x` keeps the frame transverse and
    /// right handed; farther away the first vector is along `axis x z`.
    #[test]
    fn transverse_switches_to_projected_x_near_z() {
        let axis = [1e-7, 0.0, (1.0_f64 - 1e-14).sqrt()];
        let (first, second) = transverse(axis);
        assert!((first[0] - 1.0).abs() < 1e-14);
        assert!(dot(axis, first).abs() < 1e-14);
        assert!(dot(axis, second).abs() < 1e-14);
        let handed = cross(first, second);
        for i in 0..3 {
            assert!((handed[i] - axis[i]).abs() < 1e-14);
        }
        let axis = [1e-5, 0.0, (1.0_f64 - 1e-10).sqrt()];
        assert_eq!(transverse(axis).0, [0.0, -1.0, 0.0]);
    }
}
