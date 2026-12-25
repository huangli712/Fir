//
// Project : Fir (西湖)
// File    : src/math/matsubara.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the fermionic Matsubara frequency
//

use std::f64::consts::PI;

/// The fermionic Matsubara frequency `omega_n = (2 n + 1) pi / beta`: an
/// odd multiple of `pi / beta`, negative for `n` below zero.
///
/// `beta` is the inverse temperature and `n` the Matsubara index.
pub fn iomega(beta: f64, n: i64) -> f64 {
    (2.0 * n as f64 + 1.0) * PI / beta
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lowest positive and negative frequencies, the spacing of
    /// `2 pi / beta` and two hand-computed values.
    #[test]
    fn iomega_shape() {
        assert_eq!(iomega(2.0, 0), PI / 2.0);
        assert_eq!(iomega(2.0, -1), -PI / 2.0);
        assert_eq!(iomega(1.0, 2), 5.0 * PI);
        assert_eq!(iomega(2.0, 3), 7.0 * PI / 2.0);
        let beta = 0.7;
        let step = iomega(beta, 4) - iomega(beta, 3);
        assert!((step - 2.0 * PI / beta).abs() < 1e-14 * step);
    }

    /// The index `-n - 1` gives the opposite frequency, and the inverse
    /// temperature divides the frequency of `beta = 1`, bit for bit.
    #[test]
    fn iomega_symmetry_and_scaling() {
        for n in [0, 1, 7, 1000] {
            assert_eq!(iomega(1.5, -n - 1), -iomega(1.5, n));
        }
        for beta in [0.7, 3.0, 40.0] {
            for n in [-3, 0, 5, 40] {
                assert_eq!(iomega(beta, n), iomega(1.0, n) / beta);
            }
        }
    }
}
