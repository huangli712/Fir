//
// Project : Fir (西湖)
// File    : src/linalg/lu.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : LU factorization with partial pivoting (solve/inverse) for
//           complex matrices and real row-major slices
//

//!
//! LU factorization, triangular solves and matrix inverses.
//!

use crate::complex::Complex;
use crate::linalg::DenseMat;

/// In-place LU factorization with partial (row) pivoting. `a` is
/// overwritten with the compact L\U storage; the returned vector is the
/// pivot table (`piv[k]` = row swapped with row `k` at step `k`).
///
/// # Panics
/// Panics on an exactly singular matrix (programming error).
pub fn lu_factor(a: &mut DenseMat) -> Vec<usize> {
    let mut piv = Vec::with_capacity(a.size());
    lu_factor_into(a, &mut piv);
    piv
}

/// In-place LU factorization with partial (row) pivoting of a row-major
/// `n x n` real matrix. `a` is overwritten with the compact L\U storage;
/// the returned vector is the pivot table (`piv[k]` = the row swapped with
/// row `k` at step `k`, always in `k..n`). The pivot is the first row with
/// the largest magnitude (strict `>` comparison).
///
/// `a` is the matrix to factorize and `n` its dimension.
///
/// `None` is returned at the first step whose pivot magnitude is not
/// `> 0.0` (an exact zero or a NaN); `a` is then partially overwritten and
/// unusable. Finite input is a precondition: an infinite pivot is not
/// detected.
///
/// # Panics
/// Panics when `n` is zero or `a` does not hold `n * n` elements.
pub fn lu_factor_real(a: &mut [f64], n: usize) -> Option<Vec<usize>> {
    let len = n.checked_mul(n);
    assert!(
        n >= 1 && len == Some(a.len()),
        "lu_factor_real: the matrix must be n x n"
    );
    let mut piv = Vec::with_capacity(n);
    for k in 0..n {
        // Pivot: largest |a[i][k]| in column k, rows i >= k.
        let mut p = k;
        let mut pmax = a[k * n + k].abs();
        for i in (k + 1)..n {
            let v = a[i * n + k].abs();
            if v > pmax {
                pmax = v;
                p = i;
            }
        }
        if pmax <= 0.0 || pmax.is_nan() {
            return None;
        }
        piv.push(p);
        if p != k {
            for j in 0..n {
                a.swap(k * n + j, p * n + j);
            }
        }
        for i in (k + 1)..n {
            let l = a[i * n + k] / a[k * n + k];
            a[i * n + k] = l;
            for j in (k + 1)..n {
                let v = a[i * n + j] - l * a[k * n + j];
                a[i * n + j] = v;
            }
        }
    }
    Some(piv)
}

/// In-place LU factorization into a reused pivot buffer; `a` is overwritten
/// with the compact L\U storage.
///
/// `piv` is the reused pivot buffer; it is cleared and holds the pivot table on return.
///
/// # Panics
/// Panics on a non-square matrix, or on an exactly singular matrix
/// (programming error).
pub fn lu_factor_into(a: &mut DenseMat, piv: &mut Vec<usize>) {
    let n = a.size();
    piv.clear();
    piv.reserve(n);
    for k in 0..n {
        // Pivot: largest |a[i][k]| in column k, rows i >= k.
        let mut p = k;
        let mut pmax = a.get(k, k).abs();
        for i in (k + 1)..n {
            let v = a.get(i, k).abs();
            if v > pmax {
                pmax = v;
                p = i;
            }
        }
        piv.push(p);
        assert!(pmax > 0.0, "lu_factor: singular matrix at step {k}");
        if p != k {
            for j in 0..n {
                let tmp = a.get(k, j);
                a.set(k, j, a.get(p, j));
                a.set(p, j, tmp);
            }
        }
        for i in (k + 1)..n {
            let l = a.get(i, k) / a.get(k, k);
            a.set(i, k, l);
            for j in (k + 1)..n {
                let v = a.get(i, j) - l * a.get(k, j);
                a.set(i, j, v);
            }
        }
    }
}

/// Solve `A x = b` given the factorization `lu` (L\U storage) and its
/// pivot table; the solution is returned.
///
/// `piv` is the pivot table returned by the factorization.
///
/// # Panics
/// Panics when `lu` is not square or `b` does not hold `n` elements
/// (`n` the size of `lu`).
pub fn lu_solve(lu: &DenseMat, piv: &[usize], b: &[Complex]) -> Vec<Complex> {
    let n = lu.size();
    assert_eq!(b.len(), n, "lu_solve: rhs length mismatch");
    let mut x: Vec<Complex> = b.to_vec();
    apply_piv(&mut x, piv);
    // Forward substitution (L has unit diagonal).
    for i in 0..n {
        let mut s = x[i];
        for (j, xj) in x.iter().enumerate().take(i) {
            s -= lu.get(i, j) * *xj;
        }
        x[i] = s;
    }
    // Backward substitution.
    for i in (0..n).rev() {
        let mut s = x[i];
        for (j, xj) in x.iter().enumerate().skip(i + 1) {
            s -= lu.get(i, j) * *xj;
        }
        x[i] = s / lu.get(i, i);
    }
    x
}

/// Solve `A x = b` given the factorization `lu` (L\U storage) of a
/// row-major `n x n` real matrix and its pivot table; the solution is
/// returned. The forward and backward substitution are those of `lu_solve`.
///
/// `lu` is the factorization, `n` its dimension, `piv` the pivot table and
/// `b` the right-hand side.
///
/// # Panics
/// Panics when `b` does not hold `n` elements, or when `lu` does not hold
/// `n * n` elements or `piv` does not hold `n` elements (the length of
/// `lu` is checked with `checked_mul`, before any indexing).
pub fn lu_solve_real(lu: &[f64], n: usize, piv: &[usize], b: &[f64]) -> Vec<f64> {
    let len = n.checked_mul(n);
    assert!(
        b.len() == n && len == Some(lu.len()) && piv.len() == n,
        "lu_solve_real: b, lu and piv must hold n, n * n and n elements"
    );
    let mut x: Vec<f64> = b.to_vec();
    apply_piv_real(&mut x, piv);
    // Forward substitution (L has unit diagonal).
    for i in 0..n {
        let mut s = x[i];
        for (j, xj) in x.iter().enumerate().take(i) {
            s -= lu[i * n + j] * *xj;
        }
        x[i] = s;
    }
    // Backward substitution.
    for i in (0..n).rev() {
        let mut s = x[i];
        for (j, xj) in x.iter().enumerate().skip(i + 1) {
            s -= lu[i * n + j] * *xj;
        }
        x[i] = s / lu[i * n + i];
    }
    x
}

/// Solve `A X = B` with a matrix right-hand side (column-wise; `b` may
/// be rectangular `n x m`).
///
/// `lu` is the factorization (L\U storage), `piv` its pivot table and `b` the matrix on the right-hand side.
///
/// # Panics
/// Panics under the conditions of `lu_solve_mat_into`.
pub fn lu_solve_mat(lu: &DenseMat, piv: &[usize], b: &DenseMat) -> DenseMat {
    let mut out = DenseMat::zeros_shape(lu.size(), b.ncols());
    let mut col = Vec::new();
    lu_solve_mat_into(lu, piv, b, &mut out, &mut col);
    out
}

/// `lu_solve_mat` into a reused `out`; `col` is the scratch that holds
/// the current right-hand-side column.
///
/// `piv` is the pivot table returned by the factorization.
///
/// # Panics
/// Panics when `b` does not have `n` rows, or when `out` does not have the
/// shape `n x m` (`n` the size of `lu`, `m` the number of columns of `b`).
pub fn lu_solve_mat_into(
    lu: &DenseMat,
    piv: &[usize],
    b: &DenseMat,
    out: &mut DenseMat,
    col: &mut Vec<Complex>,
) {
    let n = lu.size();
    assert_eq!(b.nrows(), n, "lu_solve_mat: rhs size mismatch");
    let m = b.ncols();
    col.clear();
    col.resize(n, Complex::ZERO);
    for j in 0..m {
        for (ci, c) in col.iter_mut().enumerate() {
            *c = b.get(ci, j);
        }
        let mut sol = lu_solve(lu, piv, col);
        for (i, v) in sol.drain(..).enumerate() {
            out.set(i, j, v);
        }
    }
}

/// Matrix inverse via LU.
///
/// `a` is the matrix to invert.
///
/// # Panics
/// Panics on a non-square or an exactly singular matrix (programming error).
pub fn mat_inv(a: &DenseMat) -> DenseMat {
    let mut lu = a.clone();
    let piv = lu_factor(&mut lu);
    lu_solve_mat(&lu, &piv, &DenseMat::identity(a.size()))
}

/// Matrix inverse via LU of a row-major `n x n` real matrix.
///
/// `a` is the matrix to invert and `n` its dimension.
///
/// `None` when the factorization is `None` (the matrix is singular).
///
/// # Panics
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

/// Apply the pivot table to a right-hand-side vector (in place):
/// performs the same row interchanges the factorization did.
fn apply_piv(b: &mut [Complex], piv: &[usize]) {
    for (k, &p) in piv.iter().enumerate() {
        if p != k {
            b.swap(k, p);
        }
    }
}

/// Apply the pivot table to a real right-hand-side vector (in place):
/// performs the same row interchanges the factorization did.
fn apply_piv_real(b: &mut [f64], piv: &[usize]) {
    for (k, &p) in piv.iter().enumerate() {
        if p != k {
            b.swap(k, p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// The product of a row-major `n x n` real matrix and a vector.
    fn real_mat_vec(a: &[f64], n: usize, v: &[f64]) -> Vec<f64> {
        let mut out = vec![0.0; n];
        for i in 0..n {
            for j in 0..n {
                out[i] += a[i * n + j] * v[j];
            }
        }
        out
    }

    /// The inverse of the ill-conditioned 3 x 3 Hilbert matrix is recovered
    /// to a relative error below 1e-10.
    #[test]
    fn hilbert3_relative_error() {
        // Classic ill-conditioned Hilbert 3x3: the inverse entries are
        // exact integers; every entry is recovered relatively to 1e-10
        let mut h = DenseMat::zeros(3);
        for i in 0..3 {
            for j in 0..3 {
                h.set(i, j, Complex::new(1.0 / ((i + j + 1) as f64), 0.0));
            }
        }
        let inv = mat_inv(&h);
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
    fn inverse_roundtrip() {
        let a = hilbert_plus_identity(5);
        let inv = mat_inv(&a);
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

    /// The solve residual is below 1e-13 for the sizes 1 to 8.
    #[test]
    fn solve_residual_small_dimensions() {
        for n in 1..=8 {
            let a = hilbert_plus_identity(n);
            let b: Vec<Complex> = (0..n).map(|i| Complex::new(i as f64 + 1.0, 0.5)).collect();
            let mut lu = a.clone();
            let piv = lu_factor(&mut lu);
            let x = lu_solve(&lu, &piv, &b);
            // Residual ||Ax - b|| / ||b||
            let mut ax = vec![Complex::ZERO; n];
            for (i, axi) in ax.iter_mut().enumerate() {
                for (j, xj) in x.iter().enumerate() {
                    *axi += a.get(i, j) * *xj;
                }
            }
            let bn: f64 = b.iter().map(|z| z.abs_sqr()).sum::<f64>().sqrt();
            let rn: f64 = ax
                .iter()
                .zip(&b)
                .map(|(u, v)| (*u - *v).abs_sqr())
                .sum::<f64>()
                .sqrt();
            assert!(rn / bn < 1e-13, "n={n}: residual {rn}/{bn}");
        }
    }

    /// The matrix right-hand-side solve equals the column-wise vector solves.
    #[test]
    fn solve_mat_matches_solve() {
        let a = complex_hilbert_like(4);
        let mut lu = a.clone();
        let piv = lu_factor(&mut lu);
        // distinct, non-zero right-hand side columns
        let mut b = DenseMat::zeros(4);
        for i in 0..4 {
            for j in 0..4 {
                b.set(
                    i,
                    j,
                    Complex::new(i as f64 + 0.5 * j as f64, 1.0 + j as f64),
                );
            }
        }
        let x = lu_solve_mat(&lu, &piv, &b);
        // A X = B for every column
        let ax = a.mat_mul(&x);
        for i in 0..4 {
            for j in 0..4 {
                assert!((ax.get(i, j) - b.get(i, j)).abs() < 1e-10, "({i}, {j})");
            }
        }
        // and column 2 equals the vector solve of that column
        let col: Vec<Complex> = (0..4).map(|i| b.get(i, 2)).collect();
        let x2 = lu_solve(&lu, &piv, &col);
        for (i, x2i) in x2.iter().enumerate() {
            assert!((x.get(i, 2) - *x2i).abs() < 1e-14, "row {i}");
        }
    }

    /// A singular matrix is rejected by the factorization.
    #[test]
    #[should_panic(expected = "singular")]
    fn rejects_singular_matrix() {
        let mut s = DenseMat::zeros(2);
        s.set(0, 0, Complex::new(1.0, 0.0));
        // row 1 left zero -> singular
        lu_factor(&mut s);
    }

    /// The 3 x 3 Hilbert matrix solved for the row sums: the solution is
    /// `[1, 1, 1]` and the residual is below 1e-12.
    #[test]
    fn real_hilbert3_solve() {
        let h = [
            1.0,
            0.5,
            1.0 / 3.0,
            0.5,
            1.0 / 3.0,
            0.25,
            1.0 / 3.0,
            0.25,
            0.2,
        ];
        let b = [11.0 / 6.0, 13.0 / 12.0, 47.0 / 60.0];
        let mut a = h;
        let piv = lu_factor_real(&mut a, 3).expect("the Hilbert matrix is not singular");
        let x = lu_solve_real(&a, 3, &piv, &b);
        for (i, xi) in x.iter().enumerate() {
            assert!((xi - 1.0).abs() < 1e-10, "x[{i}] = {xi}");
        }
        let ax = real_mat_vec(&h, 3, &x);
        for i in 0..3 {
            assert!(
                (ax[i] - b[i]).abs() < 1e-12,
                "residual {i}: {} vs {}",
                ax[i],
                b[i]
            );
        }
    }

    /// `A * A^-1` is the identity for real matrices of the sizes 1 to 6.
    #[test]
    fn real_inverse_roundtrip() {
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
    fn real_matches_complex() {
        for n in 1..=6 {
            let mut rng = Lcg::new(7);
            let a = real_matrix(n, &mut rng);
            let inv = mat_inv_real(&a, n).expect("the diagonal dominates: not singular");
            let c = mat_inv(&DenseMat::from_real(n, n, &a));
            for i in 0..n {
                for j in 0..n {
                    let z = c.get(i, j);
                    assert!((z.re - inv[i * n + j]).abs() <= 1e-12, "n={n}: ({i}, {j})");
                    assert!(z.im == 0.0, "n={n}: ({i}, {j}) is not real");
                }
            }
        }
    }

    /// A singular real matrix gives `None`: a rank-one matrix and the zero
    /// matrix.
    #[test]
    fn singular_real_returns_none() {
        let mut rank1 = [1.0, 2.0, 2.0, 4.0];
        assert!(lu_factor_real(&mut rank1, 2).is_none());
        let mut zero = [0.0; 4];
        assert!(lu_factor_real(&mut zero, 2).is_none());
        assert!(mat_inv_real(&[1.0, 2.0, 2.0, 4.0], 2).is_none());
        assert!(mat_inv_real(&[0.0; 9], 3).is_none());
    }

    /// The lower-triangular basis inverts to the known matrix.
    #[test]
    fn real_lattice_inverse() {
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

    /// A slice whose length is not `n * n` is rejected.
    #[test]
    #[should_panic(expected = "lu_factor_real: the matrix must be n x n")]
    fn real_shape_panics() {
        let mut a = [1.0, 2.0, 3.0];
        let _ = lu_factor_real(&mut a, 2);
    }

    /// A right-hand side of the wrong length is rejected; the lengths of
    /// `lu` and `piv` are guarded by the same assertion.
    #[test]
    #[should_panic(expected = "lu_solve_real: b, lu and piv must hold n, n * n and n elements")]
    fn real_rhs_panics() {
        let mut lu = [2.0, 1.0, 1.0, 3.0];
        let piv = lu_factor_real(&mut lu, 2).expect("not singular");
        let _ = lu_solve_real(&lu, 2, &piv, &[1.0, 2.0, 3.0]);
    }
}
