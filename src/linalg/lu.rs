//
// Project : Fir (西湖)
// File    : src/linalg/lu.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : LU factorization with partial pivoting and triangular solves
//           for complex matrices and real row-major slices
//

use crate::complex::Complex;
use crate::linalg::DenseMat;

/// In-place LU factorization with partial (row) pivoting.
///
/// `a` is overwritten with the compact L\U storage; the returned vector is
/// the pivot table (`piv[k]` = row swapped with row `k` at step `k`).
///
/// `a` is the square matrix to factorize.
///
/// `None` is returned at the first step whose pivot magnitude is not
/// `> 0.0` (an exact zero or a NaN); `a` is then partially overwritten and
/// unusable. Finite input is a precondition: an infinite pivot is not
/// detected.
///
/// # Panics
///
/// Panics on a non-square matrix.
pub fn lu_factor(a: &mut DenseMat) -> Option<Vec<usize>> {
    let mut piv = Vec::with_capacity(a.dim());
    lu_factor_into(a, &mut piv)?;
    Some(piv)
}

/// In-place LU factorization with partial (row) pivoting of a row-major
/// `n x n` real matrix.
///
/// `a` is overwritten with the compact L\U storage; the returned vector is
/// the pivot table (`piv[k]` = the row swapped with row `k` at step `k`,
/// always in `k..n`). The pivot is the first row with the largest magnitude
/// (strict `>` comparison).
///
/// `a` is the matrix to factorize and `n` its dimension.
///
/// `None` is returned at the first step whose pivot magnitude is not
/// `> 0.0` (an exact zero or a NaN); `a` is then partially overwritten and
/// unusable. Finite input is a precondition: an infinite pivot is not
/// detected.
///
/// # Panics
///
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
/// `a` is the square matrix to factorize and `piv` the reused pivot buffer,
/// cleared first: it holds the pivot table when `Some` is returned and is
/// empty when `None` is returned.
///
/// `None` is returned at the first step whose pivot magnitude is not
/// `> 0.0` (an exact zero or a NaN); `a` is then partially overwritten and
/// unusable. Finite input is a precondition: an infinite pivot is not
/// detected.
///
/// # Panics
///
/// Panics on a non-square matrix.
pub fn lu_factor_into(a: &mut DenseMat, piv: &mut Vec<usize>) -> Option<()> {
    let n = a.dim();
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
        if pmax <= 0.0 || pmax.is_nan() {
            piv.clear();
            return None;
        }
        piv.push(p);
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
    Some(())
}

/// Solve `A x = b` given the factorization `lu` (L\U storage) and its
/// pivot table; the solution is returned.
///
/// `lu` is the factorization, `piv` its pivot table and `b` the
/// right-hand side.
///
/// # Panics
///
/// Panics when `lu` is not square or when `b` or `piv` does not hold `n`
/// elements (`n` the size of `lu`).
pub fn lu_solve(lu: &DenseMat, piv: &[usize], b: &[Complex]) -> Vec<Complex> {
    let n = lu.dim();
    assert_eq!(b.len(), n, "lu_solve: rhs length mismatch");
    assert_eq!(piv.len(), n, "lu_solve: pivot table length mismatch");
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

/// Solve `A x = b` given the factorization of a row-major `n x n` real
/// matrix and its pivot table.
///
/// `lu` holds the factorization (L\U storage) and the solution is returned;
/// the forward and backward substitution are those of [`lu_solve`].
///
/// `lu` is the factorization, `n` its dimension, `piv` the pivot table and
/// `b` the right-hand side.
///
/// # Panics
///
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
/// `lu` is the factorization (L\U storage), `piv` its pivot table and `b`
/// the matrix on the right-hand side.
///
/// # Panics
///
/// Panics when `lu` is not square, when `b` does not have `n` rows or when
/// `piv` does not hold `n` elements (`n` the size of `lu`).
pub fn lu_solve_mat(lu: &DenseMat, piv: &[usize], b: &DenseMat) -> DenseMat {
    let mut out = DenseMat::zeros_shape(lu.dim(), b.ncols());
    let mut col = Vec::new();
    lu_solve_mat_into(lu, piv, b, &mut out, &mut col);
    out
}

/// `lu_solve_mat` into a reused `out`; `col` is the scratch that holds
/// the current right-hand-side column.
///
/// `lu` is the factorization, `piv` its pivot table, `b` the right-hand
/// side, `out` the destination and `col` the scratch column.
///
/// # Panics
///
/// Panics when `lu` is not square, when `b` does not have `n` rows, when
/// `piv` does not hold `n` elements or when `out` is too small for the
/// solution (`n` the size of `lu` and `m` the number of columns of `b`).
pub fn lu_solve_mat_into(
    lu: &DenseMat,
    piv: &[usize],
    b: &DenseMat,
    out: &mut DenseMat,
    col: &mut Vec<Complex>,
) {
    let n = lu.dim();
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

/// Apply the pivot table to a right-hand-side vector (in place):
/// performs the same row interchanges the factorization did.
///
/// `b` is the vector permuted and `piv` the pivot table.
fn apply_piv(b: &mut [Complex], piv: &[usize]) {
    for (k, &p) in piv.iter().enumerate() {
        if p != k {
            b.swap(k, p);
        }
    }
}

/// Apply the pivot table to a real right-hand-side vector (in place):
/// performs the same row interchanges the factorization did.
///
/// `b` is the vector permuted and `piv` the pivot table.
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

    use crate::linalg::mat_inv_real;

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

    /// The solve residual is below 1e-13 for the sizes 1 to 8.
    #[test]
    fn lu_solve_residual_stays_below_1e_minus_13_for_small_dimensions() {
        for n in 1..=8 {
            let a = hilbert_plus_identity(n);
            let b: Vec<Complex> = (0..n).map(|i| Complex::new(i as f64 + 1.0, 0.5)).collect();
            let mut lu = a.clone();
            let piv = lu_factor(&mut lu).expect("the matrix is not singular");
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
    fn lu_solve_mat_matches_lu_solve_column_wise() {
        let a = complex_hilbert_like(4);
        let mut lu = a.clone();
        let piv = lu_factor(&mut lu).expect("the matrix is not singular");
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

    /// A pivot table shorter than the matrix is rejected, instead of
    /// permuting part of the right-hand side only.
    #[test]
    #[should_panic(expected = "lu_solve: pivot table length mismatch")]
    fn lu_solve_short_pivot_table_panics() {
        let mut lu = DenseMat::zeros(2);
        lu.set(0, 1, Complex::ONE);
        lu.set(1, 0, Complex::ONE);
        let piv = lu_factor(&mut lu).expect("the matrix is not singular");
        assert_eq!(piv, vec![1, 1]);
        let b = vec![Complex::ONE, Complex::new(2.0, 0.0)];
        let _ = lu_solve(&lu, &[], &b);
    }

    /// The 3 x 3 Hilbert matrix solved for the row sums: the solution is
    /// `[1, 1, 1]` and the residual is below 1e-12.
    #[test]
    fn lu_solve_real_solves_the_hilbert3_system() {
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

    /// A right-hand side of the wrong length is rejected; the lengths of
    /// `lu` and `piv` are guarded by the same assertion.
    #[test]
    #[should_panic(expected = "lu_solve_real: b, lu and piv must hold n, n * n and n elements")]
    fn lu_solve_real_wrong_lengths_panics() {
        let mut lu = [2.0, 1.0, 1.0, 3.0];
        let piv = lu_factor_real(&mut lu, 2).expect("not singular");
        let _ = lu_solve_real(&lu, 2, &piv, &[1.0, 2.0, 3.0]);
    }

    /// A singular matrix gives `None`: from the factorization, and from
    /// the factorization into a pivot buffer, which is left empty.
    #[test]
    fn lu_factor_returns_none_for_a_singular_matrix() {
        let mut s = DenseMat::zeros(2);
        s.set(0, 0, Complex::new(1.0, 0.0));
        // row 1 left zero -> singular
        assert!(lu_factor(&mut s).is_none());
        let mut zero = DenseMat::zeros(2);
        let mut piv = vec![0; 3];
        assert!(lu_factor_into(&mut zero, &mut piv).is_none());
        assert!(piv.is_empty());
    }

    /// A singular real matrix gives `None`: a rank-one matrix and the zero
    /// matrix.
    #[test]
    fn lu_factor_real_returns_none_for_a_singular_matrix() {
        let mut rank1 = [1.0, 2.0, 2.0, 4.0];
        assert!(lu_factor_real(&mut rank1, 2).is_none());
        let mut zero = [0.0; 4];
        assert!(lu_factor_real(&mut zero, 2).is_none());
        assert!(mat_inv_real(&[1.0, 2.0, 2.0, 4.0], 2).is_none());
        assert!(mat_inv_real(&[0.0; 9], 3).is_none());
    }

    /// A slice whose length is not `n * n` is rejected.
    #[test]
    #[should_panic(expected = "lu_factor_real: the matrix must be n x n")]
    fn lu_factor_real_wrong_shape_panics() {
        let mut a = [1.0, 2.0, 3.0];
        let _ = lu_factor_real(&mut a, 2);
    }
}
