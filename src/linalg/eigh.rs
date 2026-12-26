//
// Project : Fir (西湖)
// File    : src/linalg/eigh.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : Hermitian eigendecomposition via complex cyclic Jacobi, and the
//           real symmetric solver on row-major slices
//

use crate::complex::Complex;
use crate::linalg::DenseMat;

/// Hermitian eigendecomposition `A = V diag(w) V^dagger` with eigenvalues
/// `w` sorted in ascending order and `V` unitary (columns are the
/// eigenvectors).
///
/// Complex cyclic Jacobi with true unitary two-point rotations (the
/// rotation carries the phase of `a[p][q]`). Convergence is measured with
/// the off-diagonal Frobenius norm relative to the full norm.
///
/// `a` is the Hermitian matrix to decompose.
///
/// # Panics
///
/// Panics when `a` is not square, when `a` is not Hermitian within `1e-12`
/// (see [`DenseMat::hermiticity`]; diagonal imaginary parts must be at
/// most `5e-13` in magnitude), when the Frobenius norm of `a` is not
/// finite, or when the sweep limit is exceeded (all are programming errors).
pub fn eigh(a: &DenseMat) -> (Vec<f64>, DenseMat) {
    let n = a.dim();
    assert!(
        a.is_hermitian(1e-12),
        "eigh: matrix is not Hermitian within 1e-12"
    );
    let mut work = a.clone();
    let mut v = DenseMat::identity(n);
    let norm = a.fro_norm();
    assert!(norm.is_finite(), "eigh: the matrix norm is not finite");
    if norm == 0.0 {
        return (vec![0.0; n], v);
    }

    /// Maximum number of Jacobi sweeps.
    const MAX_SWEEPS: usize = 100;
    let tol = 1e-15 * norm;
    for _sweep in 0..MAX_SWEEPS {
        // off-diagonal Frobenius norm
        let mut off = 0.0;
        for i in 0..n {
            for j in (i + 1)..n {
                off += work.get(i, j).abs_sqr();
            }
        }
        if (2.0 * off).sqrt() <= tol {
            break;
        }
        for p in 0..n {
            for q in (p + 1)..n {
                rotate(&mut work, &mut v, p, q);
            }
        }
    }
    // Final check: must have converged within the sweep limit.
    let mut off = 0.0;
    for i in 0..n {
        for j in (i + 1)..n {
            off += work.get(i, j).abs_sqr();
        }
    }
    assert!(
        (2.0 * off).sqrt() <= 1e-12 * norm,
        "eigh: Jacobi did not converge (off = {})",
        (2.0 * off).sqrt()
    );

    let mut w: Vec<f64> = (0..n).map(|i| work.get(i, i).re).collect();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&i, &j| w[i].total_cmp(&w[j]));
    let w_sorted: Vec<f64> = order.iter().map(|&i| w[i]).collect();
    // Reorder eigenvector columns.
    let mut v_sorted = DenseMat::zeros(n);
    for (new, &old) in order.iter().enumerate() {
        for r in 0..n {
            v_sorted.set(r, new, v.get(r, old));
        }
    }
    w = w_sorted;
    (w, v_sorted)
}

/// Eigen-decomposition of the real symmetric `n x n` matrix `a`.
///
/// The eigenvalues come in ascending order; the orthonormal eigenvectors
/// are the columns of the returned `n x n` matrix. Both `a` and the
/// eigenvectors are row-major.
///
/// `a` is the matrix in row-major order and `n` its dimension.
///
/// # Panics
///
/// Panics when `n` is zero, when `a` does not hold `n * n` elements, when
/// the matrix is not symmetric within `1e-12`, when its norm is not finite,
/// when the off-diagonal norm is not finite after the sweeps, or when the
/// Jacobi sweeps did not converge to the round-off level (all are
/// programming errors).
pub fn eigh_symmetric(a: &[f64], n: usize) -> (Vec<f64>, Vec<f64>) {
    assert!(n >= 1, "eigh_symmetric: the matrix must be at least 1 x 1");
    assert!(
        n.checked_mul(n) == Some(a.len()),
        "eigh_symmetric: the matrix must be n x n"
    );
    for i in 0..n {
        for j in (i + 1)..n {
            assert!(
                (a[i * n + j] - a[j * n + i]).abs() <= 1e-12,
                "eigh_symmetric: the matrix is not symmetric within 1e-12 at ({i}, {j})"
            );
        }
    }
    let mut m = a.to_vec();
    let mut v = vec![0.0; n * n];
    for i in 0..n {
        v[i * n + i] = 1.0;
    }
    let norm: f64 = m.iter().map(|x| x * x).sum::<f64>().sqrt();
    assert!(
        norm.is_finite(),
        "eigh_symmetric: the matrix norm is not finite"
    );
    let norm = norm.max(1e-300);
    // cyclic sweeps: one rotation per off-diagonal element, until the
    // off-diagonal norm is at the round-off level
    for _sweep in 0..100 {
        let mut off = 0.0;
        for i in 0..n {
            for j in (i + 1)..n {
                let x = m[i * n + j].abs();
                off += x * x;
            }
        }
        if off.sqrt() <= 1e-15 * norm {
            break;
        }
        for p in 0..n {
            for q in (p + 1)..n {
                if m[p * n + q].abs() <= 1e-18 * norm {
                    continue;
                }
                let (app, aqq, apq) = (m[p * n + p], m[q * n + q], m[p * n + q]);
                let theta = 0.5 * (2.0 * apq).atan2(aqq - app);
                let (c, s) = (theta.cos(), theta.sin());
                for k in 0..n {
                    let (mkp, mkq) = (m[k * n + p], m[k * n + q]);
                    m[k * n + p] = c * mkp - s * mkq;
                    m[k * n + q] = s * mkp + c * mkq;
                }
                for k in 0..n {
                    let (mpk, mqk) = (m[p * n + k], m[q * n + k]);
                    m[p * n + k] = c * mpk - s * mqk;
                    m[q * n + k] = s * mpk + c * mqk;
                }
                for k in 0..n {
                    let (vkp, vkq) = (v[k * n + p], v[k * n + q]);
                    v[k * n + p] = c * vkp - s * vkq;
                    v[k * n + q] = s * vkp + c * vkq;
                }
            }
        }
    }
    // Final check: must have converged within the sweep limit.
    let mut off = 0.0;
    for i in 0..n {
        for j in (i + 1)..n {
            let x = m[i * n + j].abs();
            off += x * x;
        }
    }
    let off = off.sqrt();
    assert!(
        off.is_finite(),
        "eigh_symmetric: the off-diagonal norm is not finite"
    );
    assert!(
        off <= 1e-12 * norm,
        "eigh_symmetric: Jacobi did not converge (off = {})",
        off
    );
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&i, &j| m[i * n + i].total_cmp(&m[j * n + j]));
    let mut values = vec![0.0; n];
    let mut vectors = vec![0.0; n * n];
    for (col, &i) in order.iter().enumerate() {
        values[col] = m[i * n + i];
        for r in 0..n {
            vectors[r * n + col] = v[r * n + i];
        }
    }
    (values, vectors)
}

/// One Jacobi rotation on the (p, q) plane, annihilating `A[p][q]`.
///
/// `a` is the matrix rotated, `v` the accumulated eigenvectors and `p` and
/// `q` the coordinates of the plane.
fn rotate(a: &mut DenseMat, v: &mut DenseMat, p: usize, q: usize) {
    let apq = a.get(p, q);
    let r = apq.abs();
    if r == 0.0 {
        return;
    }
    let app = a.get(p, p).re;
    let aqq = a.get(q, q).re;
    // e^{i phi}, a[p][q] = r * phase
    let phase = Complex::from_polar(1.0, apq.arg());
    let tau = (aqq - app) / (2.0 * r);
    let t = if tau >= 0.0 {
        1.0 / (tau + (1.0 + tau * tau).sqrt())
    } else {
        -1.0 / (-tau + (1.0 + tau * tau).sqrt())
    };
    let c = 1.0 / (1.0 + t * t).sqrt();
    let s = t * c;
    let n = a.dim();

    // Right rotation A <- A J on columns (p, q):
    //   a[k][p] <- c a[k][p] - s e^{-i phi} a[k][q]
    //   a[k][q] <- s e^{i phi} a[k][p] + c a[k][q]
    let emi = phase.conj().scale(s); // s e^{-i phi}
    let epi = phase.scale(s); // s e^{+i phi}
    for k in 0..n {
        let akp = a.get(k, p);
        let akq = a.get(k, q);
        a.set(k, p, akp.scale(c) - emi * akq);
        a.set(k, q, epi * akp + akq.scale(c));
    }
    // Left rotation A <- J^dagger A on rows (p, q):
    //   a[p][k] <- c a[p][k] - s e^{+i phi} a[q][k]
    //   a[q][k] <- s e^{-i phi} a[p][k] + c a[q][k]
    for k in 0..n {
        let apk = a.get(p, k);
        let aqk = a.get(q, k);
        a.set(p, k, apk.scale(c) - epi * aqk);
        a.set(q, k, emi * apk + aqk.scale(c));
    }
    // Accumulate V <- V J.
    for k in 0..n {
        let vkp = v.get(k, p);
        let vkq = v.get(k, q);
        v.set(k, p, vkp.scale(c) - emi * vkq);
        v.set(k, q, epi * vkp + vkq.scale(c));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::rng::{Lcg, Rng, SplitMix64};

    /// Run `eigh`, check `A V = V diag(w)`, `V^dagger V = I` and ascending
    /// eigenvalues, and return the result.
    fn check_decomposition(a: &DenseMat, tol: f64) -> (Vec<f64>, DenseMat) {
        let (w, v) = eigh(a);
        let n = a.dim();
        // A V = V diag(w) column-wise
        for (j, wj) in w.iter().enumerate().take(n) {
            for i in 0..n {
                let mut av = Complex::ZERO;
                for k in 0..n {
                    av += a.get(i, k) * v.get(k, j);
                }
                let want = v.get(i, j).scale(*wj);
                assert!(
                    (av - want).abs() <= tol,
                    "AV != VL at [{i}][{j}]: {av} vs {want}"
                );
            }
        }
        // V^dagger V = I
        let vtv = v.adjoint().mat_mul(&v);
        for i in 0..n {
            for j in 0..n {
                let want = if i == j { Complex::ONE } else { Complex::ZERO };
                assert!(
                    (vtv.get(i, j) - want).abs() <= tol,
                    "VdV[{i}][{j}] = {:?}",
                    vtv.get(i, j)
                );
            }
        }
        // Ascending order
        for j in 1..n {
            assert!(w[j - 1] <= w[j] + 1e-14);
        }
        (w, v)
    }

    /// Deterministic pseudo-random matrix with orthonormalized columns,
    /// drawn from the generator seeded with `seed`.
    fn unitary_from_seed(n: usize, seed: u64) -> DenseMat {
        let mut rng = SplitMix64::new(seed);
        let mut m = DenseMat::zeros(n);
        for i in 0..n {
            for j in 0..n {
                m.set(i, j, rng.rand_complex(2.0));
            }
        }
        // Orthonormalize columns via Gram-Schmidt.
        for j in 0..n {
            for k in 0..j {
                let mut dot = Complex::ZERO;
                for i in 0..n {
                    dot += m.get(i, k).conj() * m.get(i, j);
                }
                for i in 0..n {
                    let v = m.get(i, j) - dot * m.get(i, k);
                    m.set(i, j, v);
                }
            }
            let nrm: f64 = (0..n).map(|i| m.get(i, j).abs_sqr()).sum::<f64>().sqrt();
            for i in 0..n {
                let v = m.get(i, j) / nrm;
                m.set(i, j, v);
            }
        }
        m
    }

    /// `V^T V` of the row-major `n x n` matrix `v`.
    fn transpose_times(v: &[f64], n: usize) -> Vec<f64> {
        let mut out = vec![0.0; n * n];
        for i in 0..n {
            for j in 0..n {
                for k in 0..n {
                    out[i * n + j] += v[k * n + i] * v[k * n + j];
                }
            }
        }
        out
    }

    /// A Hermitian 3 x 3 matrix with complex off-diagonal entries: trace and
    /// Frobenius norm are preserved.
    #[test]
    fn eigh_preserves_the_trace_and_the_frobenius_norm() {
        let mut a = DenseMat::zeros(3);
        a.set(0, 0, Complex::new(1.0, 0.0));
        a.set(1, 1, Complex::new(-2.0, 0.0));
        a.set(2, 2, Complex::new(0.5, 0.0));
        a.set(0, 1, Complex::new(0.3, -1.2));
        a.set(1, 0, Complex::new(0.3, 1.2));
        a.set(1, 2, Complex::new(-0.7, 0.4));
        a.set(2, 1, Complex::new(-0.7, -0.4));
        let (w, _) = check_decomposition(&a, 1e-12);
        // trace and Frobenius norm invariants
        let tr: f64 = w.iter().sum();
        assert!((tr - (-0.5)).abs() < 1e-12);
        // sum of squared eigenvalues = squared Frobenius norm
        let f2: f64 = w.iter().map(|x| x * x).sum();
        assert!((f2 - a.fro_norm_sqr()).abs() < 1e-11);
    }

    /// A 2 x 2 matrix with a known spectrum: the eigenvalues 1 and 3.
    #[test]
    fn eigh_recovers_the_spectrum_of_an_analytic_2x2() {
        // [[2, i], [-i, 2]] has eigenvalues 1 and 3.
        let mut a = DenseMat::zeros(2);
        a.set(0, 0, Complex::new(2.0, 0.0));
        a.set(1, 1, Complex::new(2.0, 0.0));
        a.set(0, 1, Complex::new(0.0, 1.0));
        a.set(1, 0, Complex::new(0.0, -1.0));
        let (w, _v) = check_decomposition(&a, 1e-13);
        assert!((w[0] - 1.0).abs() < 1e-13);
        assert!((w[1] - 3.0).abs() < 1e-13);
    }

    /// A 6 x 6 matrix built from a unitary and a diagonal matrix recovers the
    /// diagonal entries as its spectrum.
    #[test]
    fn eigh_recovers_the_spectrum_of_a_random_6x6_construction() {
        let n = 6;
        let u = unitary_from_seed(n, 0x5DEECE66D);
        let diag = [3.0, -1.5, 0.25, 7.0, -4.0, 1.0];
        let mut d = DenseMat::zeros(n);
        for (i, x) in diag.iter().enumerate() {
            d.set(i, i, Complex::new(*x, 0.0));
        }
        // A = U D U^dagger is Hermitian with spectrum `diag`
        let a = u.mat_mul(&d).mat_mul(&u.adjoint());
        assert!(a.is_hermitian(1e-12));
        let (w, _) = check_decomposition(&a, 1e-11);
        let mut want = diag.to_vec();
        want.sort_by(|x, y| x.partial_cmp(y).unwrap());
        for i in 0..n {
            assert!(
                (w[i] - want[i]).abs() < 1e-11,
                "eigenvalue {i}: {} vs {}",
                w[i],
                want[i]
            );
        }
    }

    /// The identity and a matrix with equal diagonal entries.
    #[test]
    fn eigh_solves_the_identity_and_a_degenerate_matrix() {
        let (w, _) = check_decomposition(&DenseMat::identity(4), 1e-13);
        assert!(w.iter().all(|x| (*x - 1.0).abs() < 1e-13));
        // 2x2 with equal diagonals and complex coupling: eigenvalues
        // 5 - |c| and 5 + |c| with |c| = sqrt(5); eigenvectors only checked via
        // residual/orthonormality.
        let mut d = DenseMat::zeros(2);
        d.set(0, 0, Complex::new(5.0, 0.0));
        d.set(1, 1, Complex::new(5.0, 0.0));
        d.set(0, 1, Complex::new(1.0, 2.0));
        d.set(1, 0, Complex::new(1.0, -2.0));
        let (w, _) = check_decomposition(&d, 1e-13);
        let r = 5.0f64;
        let e = 5.0f64.sqrt();
        assert!((w[0] - (r - e)).abs() < 1e-12);
        assert!((w[1] - (r + e)).abs() < 1e-12);
    }

    /// The 1 x 1 case.
    #[test]
    fn eigh_solves_the_one_by_one_case() {
        let mut a = DenseMat::zeros(1);
        a.set(0, 0, Complex::new(2.5, 0.0));
        let (w, v) = eigh(&a);
        assert_eq!(w, vec![2.5]);
        assert_eq!(v.get(0, 0), Complex::ONE);
    }

    /// The diagonal contributes twice its imaginary part to the violation.
    #[test]
    #[should_panic(expected = "eigh: matrix is not Hermitian within 1e-12")]
    fn eigh_diagonal_above_half_the_tolerance_panics() {
        let _ = eigh(&DenseMat::from_diag(&[Complex::new(1.0, 7.5e-13)]));
    }

    /// A complex diagonal entry makes the matrix non-Hermitian: the
    /// eigenvalues of `[[i, 1], [1, i]]` are `-1 + i` and `1 + i`.
    #[test]
    #[should_panic(expected = "not Hermitian")]
    fn eigh_complex_diagonal_entry_panics() {
        let mut a = DenseMat::zeros(2);
        a.set(0, 0, Complex::new(0.0, 1.0));
        a.set(1, 1, Complex::new(0.0, 1.0));
        a.set(0, 1, Complex::ONE);
        a.set(1, 0, Complex::ONE);
        let _ = eigh(&a);
    }

    /// A non-Hermitian matrix is rejected.
    #[test]
    #[should_panic(expected = "not Hermitian")]
    fn eigh_non_hermitian_matrix_panics() {
        let mut a = DenseMat::zeros(2);
        a.set(0, 1, Complex::new(1.0, 0.0));
        a.set(1, 0, Complex::new(2.0, 0.0));
        let _ = eigh(&a);
    }

    /// A matrix whose norm overflows is rejected.
    #[test]
    #[should_panic(expected = "eigh: the matrix norm is not finite")]
    fn eigh_non_finite_norm_panics() {
        let _ = eigh(&DenseMat::from_diag(&[Complex::new(1e200, 0.0)]));
    }

    /// An infinite entry is rejected.
    #[test]
    #[should_panic(expected = "eigh: matrix is not Hermitian within 1e-12")]
    fn eigh_infinite_entry_panics() {
        let mut a = DenseMat::zeros(2);
        a.set(0, 1, Complex::new(f64::INFINITY, 0.0));
        a.set(1, 0, Complex::new(f64::INFINITY, 0.0));
        let _ = eigh(&a);
    }

    /// A NaN entry is rejected.
    #[test]
    #[should_panic(expected = "eigh: matrix is not Hermitian within 1e-12")]
    fn eigh_nan_entry_panics() {
        let mut a = DenseMat::zeros(2);
        a.set(0, 1, Complex::new(f64::NAN, 0.0));
        a.set(1, 0, Complex::new(f64::NAN, 0.0));
        let _ = eigh(&a);
    }

    /// The eigenpairs reproduce the matrix (`A v = lambda v`), the
    /// eigenvectors are orthonormal and the eigenvalues ascend, for a
    /// pseudo-random symmetric matrix with degenerate entries.
    #[test]
    fn eigh_symmetric_eigenpairs_reproduce_the_matrix() {
        let n = 6;
        let mut rng = Lcg::new(5);
        let mut a = vec![0.0; n * n];
        for i in 0..n {
            for j in i..n {
                let x = (rng.next_f64() - 0.5) * 2.0;
                a[i * n + j] = x;
                a[j * n + i] = x;
            }
        }
        // a degenerate pair on the diagonal
        a[0] = 0.25;
        a[n + 1] = 0.25;
        let (values, vectors) = eigh_symmetric(&a, n);
        for k in 0..n {
            for i in 0..n {
                let mut av = 0.0;
                for j in 0..n {
                    av += a[i * n + j] * vectors[j * n + k];
                }
                let r = (av - values[k] * vectors[i * n + k]).abs();
                assert!(r < 1e-13, "A v = lambda v: {r:.3e}");
            }
        }
        for k in 0..n {
            for l in 0..n {
                let dot: f64 = (0..n)
                    .map(|i| vectors[i * n + k] * vectors[i * n + l])
                    .sum();
                assert!((dot - if k == l { 1.0 } else { 0.0 }).abs() < 1e-13);
            }
        }
        for w in values.windows(2) {
            assert!(w[0] <= w[1]);
        }
    }

    /// The known spectrum of `[[2, 1], [1, 2]]`: the eigenvalues 1 and 3,
    /// and `V diag(w) V^T` rebuilds the matrix.
    #[test]
    fn eigh_symmetric_solves_the_known_2x2() {
        let a = [2.0, 1.0, 1.0, 2.0];
        let (w, v) = eigh_symmetric(&a, 2);
        assert!((w[0] - 1.0).abs() < 1e-14, "w[0] = {}", w[0]);
        assert!((w[1] - 3.0).abs() < 1e-14, "w[1] = {}", w[1]);
        for i in 0..2 {
            for j in 0..2 {
                let mut s = 0.0;
                for k in 0..2 {
                    s += v[i * 2 + k] * w[k] * v[j * 2 + k];
                }
                assert!((s - a[i * 2 + j]).abs() < 1e-14, "({i}, {j}) = {s}");
            }
        }
    }

    /// The identity keeps its spectrum and eigenvectors, and so does the
    /// 1 x 1 case.
    #[test]
    fn eigh_symmetric_solves_the_identity_and_the_one_by_one_case() {
        let id3 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let (w, v) = eigh_symmetric(&id3, 3);
        assert_eq!(w, vec![1.0, 1.0, 1.0]);
        assert_eq!(v, id3);
        let (w, v) = eigh_symmetric(&[4.0], 1);
        assert_eq!(w, vec![4.0]);
        assert_eq!(v, vec![1.0]);
    }

    /// The real solver agrees with the complex one on real symmetric
    /// matrices: the eigenvalues within 1e-12, and orthonormal eigenvectors.
    #[test]
    fn eigh_symmetric_matches_eigh_on_real_matrices() {
        for n in 1..=6 {
            let mut rng = Lcg::new(11);
            let mut a = vec![0.0; n * n];
            for i in 0..n {
                for j in 0..n {
                    a[i * n + j] = rng.rand_complex(1.0).re + if i == j { n as f64 } else { 0.0 };
                }
            }
            let mut s = vec![0.0; n * n];
            for i in 0..n {
                for j in 0..n {
                    s[i * n + j] = 0.5 * (a[i * n + j] + a[j * n + i]);
                }
            }
            let (w, v) = eigh_symmetric(&s, n);
            let (wc, _vc) = eigh(&DenseMat::from_real(n, n, &s));
            for i in 0..n {
                assert!(
                    (w[i] - wc[i]).abs() <= 1e-12,
                    "n={n}: eigenvalue {i}: {} vs {}",
                    w[i],
                    wc[i]
                );
            }
            let vtv = transpose_times(&v, n);
            for i in 0..n {
                for j in 0..n {
                    let want = if i == j { 1.0 } else { 0.0 };
                    assert!((vtv[i * n + j] - want).abs() <= 1e-12, "n={n}: ({i}, {j})");
                }
            }
        }
    }

    /// A non-symmetric matrix is rejected.
    #[test]
    #[should_panic(expected = "eigh_symmetric: the matrix is not symmetric")]
    fn eigh_symmetric_nonsymmetric_matrix_panics() {
        let _ = eigh_symmetric(&[1.0, 2.0, 3.0, 1.0], 2);
    }

    /// A matrix whose norm overflows is rejected.
    #[test]
    #[should_panic(expected = "eigh_symmetric: the matrix norm is not finite")]
    fn eigh_symmetric_non_finite_norm_panics() {
        let _ = eigh_symmetric(&[1e200, 1e200, 1e200, 1e200], 2);
    }

    /// A NaN entry is rejected.
    #[test]
    #[should_panic(expected = "eigh_symmetric: the matrix norm is not finite")]
    fn eigh_symmetric_nan_entry_panics() {
        let _ = eigh_symmetric(&[f64::NAN], 1);
    }

    /// A slice whose length is not `n * n` is rejected.
    #[test]
    #[should_panic(expected = "eigh_symmetric: the matrix must be n x n")]
    fn eigh_symmetric_wrong_shape_panics() {
        let _ = eigh_symmetric(&[1.0, 2.0, 3.0], 2);
    }
}
