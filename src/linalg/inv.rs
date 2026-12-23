//
// Project : Fir (西湖)
// File    : src/linalg/inv.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : matrix inverse via LU for complex matrices and real
//           row-major slices
//

use crate::linalg::DenseMat;

use crate::linalg::{lu_factor, lu_factor_real, lu_solve_mat, lu_solve_real};

/// Matrix inverse via LU.
///
/// `a` is the matrix to invert.
///
/// `None` when the factorization is `None` (the matrix is singular).
///
/// # Panics
///
/// Panics under the conditions of `lu_factor`.
pub fn mat_inv(a: &DenseMat) -> Option<DenseMat> {
    let mut lu = a.clone();
    let piv = lu_factor(&mut lu)?;
    Some(lu_solve_mat(&lu, &piv, &DenseMat::identity(a.dim())))
}

/// Matrix inverse via LU of a row-major `n x n` real matrix.
///
/// `a` is the matrix to invert and `n` its dimension.
///
/// `None` when the factorization is `None` (the matrix is singular).
///
/// # Panics
///
/// Panics under the conditions of `lu_factor_real`.
pub fn mat_inv_real(a: &[f64], n: usize) -> Option<Vec<f64>> {
    let mut lu = a.to_vec();
    let piv = lu_factor_real(&mut lu, n)?;
    let mut out = vec![0.0; lu.len()];
    let mut e = vec![0.0; n];
    for j in 0..n {
        e.fill(0.0);
        e[j] = 1.0;
        let sol = lu_solve_real(&lu, n, &piv, &e);
        for (i, v) in sol.iter().enumerate() {
            out[i * n + j] = *v;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::complex::Complex;
    use crate::rng::{Lcg, Rng};

    /// A deterministic, moderately conditioned complex matrix with the real
    /// part `1/(i+j+1)` and the imaginary part `1/(i+j+2)` of entry `(i, j)`.
    fn complex_hilbert_like(n: usize) -> DenseMat {
        let mut m = DenseMat::zeros(n);
        for i in 0..n {
            for j in 0..n {
                let re = 1.0 / ((i + j + 1) as f64);
                let im = 1.0 / ((i + j + 2) as f64);
                m.set(i, j, Complex::new(re, im));
            }
        }
        m
    }

    /// Well-conditioned variant `I + H` for tight residual tests.
    fn hilbert_plus_identity(n: usize) -> DenseMat {
        let mut m = complex_hilbert_like(n);
        for i in 0..n {
            *m.get_mut(i, i) += Complex::ONE;
        }
        m
    }

    /// A real matrix of the shape `n x n`: the real part of a draw of
    /// `rand_complex(1.0)` per entry, in row-major order, plus `n` on the
    /// diagonal.
    fn real_matrix(n: usize, rng: &mut Lcg) -> Vec<f64> {
        let mut a = vec![0.0; n * n];
        for i in 0..n {
            for j in 0..n {
                a[i * n + j] = rng.rand_complex(1.0).re + if i == j { n as f64 } else { 0.0 };
            }
        }
        a
    }

    /// The inverse of the ill-conditioned 3 x 3 Hilbert matrix is recovered
    /// to a relative error below 1e-10.
    #[test]
    fn mat_inv_recovers_the_hilbert3_inverse_to_a_relative_error_below_1e_minus_10() {
        // Classic ill-conditioned Hilbert 3x3: the inverse entries are
        // exact integers; every entry is recovered relatively to 1e-10
        let mut h = DenseMat::zeros(3);
        for i in 0..3 {
            for j in 0..3 {
                h.set(i, j, Complex::new(1.0 / ((i + j + 1) as f64), 0.0));
            }
        }
        let inv = mat_inv(&h).expect("the Hilbert matrix is not singular");
        let want = [
            [9.0, -36.0, 30.0],
            [-36.0, 192.0, -180.0],
            [30.0, -180.0, 180.0],
        ];
        for (i, row) in want.iter().enumerate() {
            for (j, w) in row.iter().enumerate() {
                let got = inv.get(i, j);
                let err = (got - Complex::new(*w, 0.0)).abs() / w.abs();
                assert!(err < 1e-10, "({i}, {j}): {got} vs {w}");
            }
        }
    }

    /// `A * A^-1` is the identity for a well-conditioned matrix.
    #[test]
    fn mat_inv_times_the_matrix_is_the_identity() {
        let a = hilbert_plus_identity(5);
        let inv = mat_inv(&a).expect("the diagonal dominates: not singular");
        let id = a.mat_mul(&inv);
        for i in 0..5 {
            for j in 0..5 {
                let want = if i == j { Complex::ONE } else { Complex::ZERO };
                assert!(
                    (id.get(i, j) - want).abs() < 1e-12,
                    "A*A^-1[{i}][{j}] = {:?}",
                    id.get(i, j)
                );
            }
        }
    }

    /// `A * A^-1` is the identity for real matrices of the sizes 1 to 6.
    #[test]
    fn mat_inv_real_times_the_matrix_is_the_identity() {
        for n in 1..=6 {
            let mut rng = Lcg::new(7);
            let a = real_matrix(n, &mut rng);
            let inv = mat_inv_real(&a, n).expect("the diagonal dominates: not singular");
            for i in 0..n {
                for j in 0..n {
                    let mut s = 0.0;
                    for k in 0..n {
                        s += a[i * n + k] * inv[k * n + j];
                    }
                    let want = if i == j { 1.0 } else { 0.0 };
                    assert!((s - want).abs() < 1e-10, "n={n}: ({i}, {j}) = {s}");
                }
            }
        }
    }

    /// The real inverse is the real part of the complex inverse of the same
    /// matrix, whose imaginary part is zero.
    #[test]
    fn mat_inv_real_matches_the_real_part_of_mat_inv() {
        for n in 1..=6 {
            let mut rng = Lcg::new(7);
            let a = real_matrix(n, &mut rng);
            let inv = mat_inv_real(&a, n).expect("the diagonal dominates: not singular");
            let c = mat_inv(&DenseMat::from_real(n, n, &a))
                .expect("the diagonal dominates: not singular");
            for i in 0..n {
                for j in 0..n {
                    let z = c.get(i, j);
                    assert!((z.re - inv[i * n + j]).abs() <= 1e-12, "n={n}: ({i}, {j})");
                    assert!(z.im == 0.0, "n={n}: ({i}, {j}) is not real");
                }
            }
        }
    }

    /// The lower-triangular basis inverts to the known matrix.
    #[test]
    fn mat_inv_real_inverts_the_lower_triangular_basis() {
        let h = 0.8660254037844386;
        let a = [1.0, 0.0, 0.0, 0.5, h, 0.0, 0.5, h, 1.0];
        let want = [
            1.0,
            0.0,
            0.0,
            -0.5773502691896258,
            1.1547005383792515,
            0.0,
            0.0,
            -1.0,
            1.0,
        ];
        let inv = mat_inv_real(&a, 3).expect("the basis is not singular");
        for (got, want) in inv.iter().zip(&want) {
            assert!((got - want).abs() < 1e-14, "got {got}, want {want}");
        }
    }

    /// A singular complex matrix gives `None`, as a real one does.
    #[test]
    fn mat_inv_returns_none_for_a_singular_matrix() {
        let mut rank1 = DenseMat::zeros(2);
        rank1.set(0, 0, Complex::ONE);
        rank1.set(0, 1, Complex::new(2.0, 0.0));
        rank1.set(1, 0, Complex::new(2.0, 0.0));
        rank1.set(1, 1, Complex::new(4.0, 0.0));
        assert!(mat_inv(&rank1).is_none());
        assert!(mat_inv(&DenseMat::zeros(3)).is_none());
    }
}
