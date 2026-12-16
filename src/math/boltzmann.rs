//
// Project : Fir (西湖)
// File    : src/math/boltzmann.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : normalized Boltzmann weights
//

/// Normalized Boltzmann weights of the energy levels `evals` at the
/// inverse temperature `beta`.
///
/// `evals` holds the energies and `beta` the inverse temperature. The
/// weight of an energy `E` is `exp(-beta (E - E_min))` divided by the sum
/// of these factors, so the weights add up to one; an empty slice gives
/// no weight. The shift by the lowest energy keeps every factor at most
/// one, so levels spread over many multiples of `beta` are allowed.
pub fn boltzmann_weights(evals: &[f64], beta: f64) -> Vec<f64> {
    let emin = evals.iter().copied().fold(f64::INFINITY, f64::min);
    let weights: Vec<f64> = evals.iter().map(|e| (-beta * (e - emin)).exp()).collect();
    let z: f64 = weights.iter().sum();
    weights.iter().map(|w| w / z).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::rng::{Lcg, Rng};

    /// Reference weights written as explicit loops, the comparison
    /// target of `boltzmann_weights`.
    fn boltzmann_weights_reference(evals: &[f64], beta: f64) -> Vec<f64> {
        let mut emin = f64::INFINITY;
        for &e in evals {
            emin = emin.min(e);
        }
        let mut weights = Vec::new();
        for &e in evals {
            weights.push((-beta * (e - emin)).exp());
        }
        let mut z = 0.0;
        for &w in &weights {
            z += w;
        }
        let mut out = Vec::new();
        for &w in &weights {
            out.push(w / z);
        }
        out
    }

    /// Two levels at the energies 0 and `ln 4`: at `beta = 1` the lower
    /// one holds the weight `4 / 5` and the upper one `1 / 5`.
    #[test]
    fn boltzmann_weights_two_levels() {
        let w = boltzmann_weights(&[0.0, 4f64.ln()], 1.0);
        assert_eq!(w.len(), 2);
        assert!((w[0] - 0.8).abs() < 1e-15, "lower level: {}", w[0]);
        assert!((w[1] - 0.2).abs() < 1e-15, "upper level: {}", w[1]);
        assert!((w.iter().sum::<f64>() - 1.0).abs() < 1e-15);
    }

    /// Infinite temperature spreads the weight evenly; an empty slice
    /// gives no weight.
    #[test]
    fn boltzmann_weights_zero_beta_and_empty() {
        assert_eq!(boltzmann_weights(&[1.0, 2.0, 3.0], 0.0), vec![1.0 / 3.0; 3]);
        assert!(boltzmann_weights(&[], 1.0).is_empty());
    }

    /// Levels far apart: only the lowest one keeps a weight that is not
    /// zero, and the weights decrease with the energy.
    #[test]
    fn boltzmann_weights_wide_range() {
        assert_eq!(
            boltzmann_weights(&[0.0, 1000.0, 2000.0], 1.0),
            vec![1.0, 0.0, 0.0]
        );
        let w = boltzmann_weights(&[3.0, 1.0, 2.0], 5.0);
        assert!(w[1] > w[2] && w[2] > w[0]);
        assert!((w.iter().sum::<f64>() - 1.0).abs() < 1e-15);
    }

    /// Bit for bit the reference on pseudo-random levels at several
    /// temperatures.
    #[test]
    fn boltzmann_weights_match_the_reference() {
        let mut rng = Lcg::new(11);
        for beta in [0.5, 1.0, 10.0] {
            let evals: Vec<f64> = (0..50).map(|_| rng.rand_complex(40.0).re).collect();
            assert_eq!(
                boltzmann_weights(&evals, beta),
                boltzmann_weights_reference(&evals, beta)
            );
        }
    }
}
