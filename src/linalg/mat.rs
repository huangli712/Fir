//
// Project : Fir (西湖)
// File    : src/linalg/mat.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the dense complex matrix type: constructors, shape and storage
//           access, element access, in-place arithmetic, products and other
//           new matrices, norms and Hermiticity
//

use std::mem::size_of;

use crate::complex::Complex;
use crate::linalg::MatView;

use crate::linalg::block_product;

/// The bytes of rows of a product one block holds: a block stays in the
/// cache of a core while the rows of the right factor pass over it.
const BLOCK_BYTES: usize = 1 << 19;

/// Tells an operation to use a matrix as it is or adjointed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adjoint {
    /// Use the matrix as it is.
    No,

    /// Use the adjoint (conjugate transpose) of the matrix.
    Yes,
}

/// Small dense complex matrix, row-major `Vec<Complex>`. Rectangular shapes
/// are supported; `dim()` asserts a square matrix.
#[derive(Clone, PartialEq, Debug)]
pub struct DenseMat {
    /// Number of rows.
    rows: usize,

    /// Number of columns.
    cols: usize,

    /// Row-major storage of `rows * cols` elements.
    data: Vec<Complex>,
}

impl DenseMat {
    /// Zero **square** matrix.
    ///
    /// `size` is the matrix size (rows = columns).
    ///
    /// # Panics
    ///
    /// Panics when `size` is zero or when `size * size` overflows `usize`.
    pub fn zeros(size: usize) -> DenseMat {
        DenseMat::zeros_shape(size, size)
    }

    /// Zero matrix of the given shape (row-major).
    ///
    /// `rows` is the number of rows and `cols` the number of columns.
    ///
    /// # Panics
    ///
    /// Panics when `rows` or `cols` is zero, or when `rows * cols`
    /// overflows `usize`.
    pub fn zeros_shape(rows: usize, cols: usize) -> DenseMat {
        assert!(
            rows >= 1 && cols >= 1,
            "DenseMat shape must be >= 1, got {rows}x{cols}"
        );
        DenseMat {
            rows,
            cols,
            data: vec![Complex::ZERO; elements(rows, cols)],
        }
    }

    /// Identity matrix of the given size.
    ///
    /// `size` is the matrix size (rows = columns).
    ///
    /// # Panics
    ///
    /// Panics when `size` is zero or when `size * size` overflows `usize`.
    pub fn identity(size: usize) -> DenseMat {
        let mut m = DenseMat::zeros(size);
        for i in 0..size {
            m.data[i * (size + 1)] = Complex::ONE;
        }
        m
    }

    /// Construct from a row-major vector (`rows * cols` elements).
    ///
    /// `rows` is the number of rows and `cols` the number of columns.
    ///
    /// `data` holds the row-major elements.
    ///
    /// # Panics
    ///
    /// Panics when the shape is smaller than `1 x 1`, when it does not
    /// fit in a `usize`, or when `data` does not hold `rows * cols`
    /// elements.
    pub fn from_vec(rows: usize, cols: usize, data: Vec<Complex>) -> DenseMat {
        assert_eq!(
            data.len(),
            elements(rows, cols),
            "DenseMat::from_vec length mismatch"
        );
        DenseMat { rows, cols, data }
    }

    /// Construct from a row-major slice (`rows * cols` elements).
    ///
    /// `rows` is the number of rows and `cols` the number of columns.
    ///
    /// `data` holds the row-major elements.
    ///
    /// # Panics
    ///
    /// Panics when the shape is smaller than `1 x 1`, when it does not
    /// fit in a `usize`, or when `data` does not hold `rows * cols`
    /// elements.
    pub fn from_slice(rows: usize, cols: usize, data: &[Complex]) -> DenseMat {
        assert_eq!(
            data.len(),
            elements(rows, cols),
            "DenseMat::from_slice length mismatch"
        );
        DenseMat {
            rows,
            cols,
            data: data.to_vec(),
        }
    }

    /// Construct from a row-major real slice (`rows * cols` elements).
    ///
    /// `rows` is the number of rows and `cols` the number of columns.
    ///
    /// `data` holds the row-major elements.
    ///
    /// # Panics
    ///
    /// Panics when the shape is smaller than `1 x 1`, when it does not
    /// fit in a `usize`, or when `data` does not hold `rows * cols`
    /// elements.
    pub fn from_real(rows: usize, cols: usize, data: &[f64]) -> DenseMat {
        assert_eq!(
            data.len(),
            elements(rows, cols),
            "DenseMat::from_real length mismatch"
        );
        DenseMat {
            rows,
            cols,
            data: data.iter().map(|&x| Complex::from(x)).collect(),
        }
    }

    /// Construct from rows (all rows share the same length).
    ///
    /// `rows` holds the rows of the matrix; every row must have the length
    /// of the first one.
    ///
    /// # Panics
    ///
    /// Panics when there is no row or no column, when a row has another
    /// length than the first one, or when the shape does not fit in a
    /// `usize`.
    pub fn from_rows(rows: &[Vec<Complex>]) -> DenseMat {
        let nr = rows.len();
        assert!(nr >= 1, "DenseMat needs at least one row");
        let nc = rows[0].len();
        assert!(nc >= 1, "DenseMat needs at least one column");
        let mut data = Vec::with_capacity(elements(nr, nc));
        for r in rows {
            assert_eq!(r.len(), nc, "DenseMat::from_rows ragged input");
            data.extend_from_slice(r);
        }
        DenseMat {
            rows: nr,
            cols: nc,
            data,
        }
    }

    /// Construct a square matrix with the diagonal `diag` and zeros
    /// elsewhere.
    ///
    /// `diag` holds the diagonal elements in their row order.
    ///
    /// # Panics
    ///
    /// Panics when `diag` is empty.
    pub fn from_diag(diag: &[Complex]) -> DenseMat {
        assert!(
            !diag.is_empty(),
            "DenseMat::from_diag needs at least one element"
        );
        let size = diag.len();
        let mut m = DenseMat::zeros(size);
        for (k, &z) in diag.iter().enumerate() {
            m.data[k * (size + 1)] = z;
        }
        m
    }

    /// Construct a square matrix with the real diagonal `diag` and zeros
    /// elsewhere.
    ///
    /// `diag` holds the diagonal elements in their row order.
    ///
    /// # Panics
    ///
    /// Panics when `diag` is empty.
    pub fn from_diag_real(diag: &[f64]) -> DenseMat {
        assert!(
            !diag.is_empty(),
            "DenseMat::from_diag_real needs at least one element"
        );
        let size = diag.len();
        let mut m = DenseMat::zeros(size);
        for (k, &x) in diag.iter().enumerate() {
            m.data[k * (size + 1)] = Complex::from(x);
        }
        m
    }

    /// Number of rows.
    #[inline]
    pub fn nrows(&self) -> usize {
        self.rows
    }

    /// Number of columns.
    #[inline]
    pub fn ncols(&self) -> usize {
        self.cols
    }

    /// Dimension of a square matrix (asserts squareness).
    ///
    /// # Panics
    ///
    /// Panics when the matrix is not square.
    #[inline]
    pub fn dim(&self) -> usize {
        assert_eq!(self.rows, self.cols, "DenseMat::dim on non-square matrix");
        self.rows
    }

    /// Number of stored elements.
    #[inline]
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Whether no element is stored.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// The elements as a row-major slice.
    #[inline]
    pub fn as_slice(&self) -> &[Complex] {
        &self.data
    }

    /// The elements as a mutable row-major slice.
    #[inline]
    pub fn as_slice_mut(&mut self) -> &mut [Complex] {
        &mut self.data
    }

    /// The matrix as a non-owning view.
    pub fn as_view(&self) -> MatView<'_> {
        MatView::new(self.rows, self.cols, &self.data)
    }

    /// Element access `(i, j)` (0-based, row-major).
    ///
    /// `i` is the row index and `j` the column index.
    ///
    /// # Panics
    ///
    /// Panics when `(i, j)` is outside the matrix.
    #[inline]
    pub fn get(&self, i: usize, j: usize) -> Complex {
        self.check(i, j, "get");
        self.data[i * self.cols + j]
    }

    /// Mutable element access `(i, j)`.
    ///
    /// `i` is the row index and `j` the column index.
    ///
    /// # Panics
    ///
    /// Panics when `(i, j)` is outside the matrix.
    #[inline]
    pub fn get_mut(&mut self, i: usize, j: usize) -> &mut Complex {
        self.check(i, j, "get_mut");
        &mut self.data[i * self.cols + j]
    }

    /// Set element `(i, j)`.
    ///
    /// `i` is the row index and `j` the column index.
    ///
    /// `v` is the new element value.
    ///
    /// # Panics
    ///
    /// Panics when `(i, j)` is outside the matrix.
    #[inline]
    pub fn set(&mut self, i: usize, j: usize, v: Complex) {
        self.check(i, j, "set");
        self.data[i * self.cols + j] = v;
    }

    /// Add `z` to the element `(i, j)`.
    ///
    /// `i` is the row index and `j` the column index.
    ///
    /// `z` is the value added to the element.
    ///
    /// # Panics
    ///
    /// Panics when `(i, j)` is outside the matrix.
    #[inline]
    pub fn add_to(&mut self, i: usize, j: usize, z: Complex) {
        self.check(i, j, "add_to");
        self.data[i * self.cols + j] += z;
    }

    /// Borrow row `i` as a slice.
    ///
    /// `i` is the row index.
    ///
    /// # Panics
    ///
    /// Panics when `i` is outside the matrix.
    #[inline]
    pub fn row(&self, i: usize) -> &[Complex] {
        self.check(i, 0, "row");
        &self.data[i * self.cols..(i + 1) * self.cols]
    }

    /// Column `j` as a new vector.
    ///
    /// `j` is the column index.
    ///
    /// # Panics
    ///
    /// Panics when `j` is outside the matrix.
    pub fn column(&self, j: usize) -> Vec<Complex> {
        self.check(0, j, "column");
        (0..self.rows)
            .map(|i| self.data[i * self.cols + j])
            .collect()
    }

    /// Overwrite all elements from `src` (shapes must match).
    ///
    /// `src` is the matrix copied from.
    ///
    /// # Panics
    ///
    /// Panics when the shapes differ.
    pub fn set_from(&mut self, src: &DenseMat) {
        assert_eq!(
            (self.rows, self.cols),
            (src.rows, src.cols),
            "DenseMat::set_from shape mismatch"
        );
        self.data.copy_from_slice(&src.data);
    }

    /// Overwrite the elements from a flat row-major slice of the same
    /// length (no shape check).
    ///
    /// `src` holds the new elements.
    ///
    /// # Panics
    ///
    /// Panics when `src` has another length than the matrix.
    pub fn copy_flat(&mut self, src: &[Complex]) {
        self.data.copy_from_slice(src);
    }

    /// Fill with zeros (in place).
    pub fn zero(&mut self) {
        self.data.fill(Complex::ZERO);
    }

    /// Scale all elements by `w` (in place).
    ///
    /// `w` is the complex factor.
    pub fn scale(&mut self, w: Complex) {
        for z in self.data.iter_mut() {
            *z = w * *z;
        }
    }

    /// In-place scaling by a real factor.
    ///
    /// `s` is the real factor.
    pub fn scale_real(&mut self, s: f64) {
        for z in &mut self.data {
            *z = z.scale(s);
        }
    }

    /// In-place `self += w * other`.
    ///
    /// `w` is the complex factor and `other` the matrix added.
    ///
    /// # Panics
    ///
    /// Panics when the shapes differ.
    pub fn axpy(&mut self, w: Complex, other: &DenseMat) {
        assert_eq!(
            (self.rows, self.cols),
            (other.rows, other.cols),
            "DenseMat::axpy shape mismatch"
        );
        for (a, b) in self.data.iter_mut().zip(&other.data) {
            *a += w * *b;
        }
    }

    /// In-place `self += alpha * other`.
    ///
    /// `alpha` is the real factor and `other` the matrix added.
    ///
    /// # Panics
    ///
    /// Panics when the shapes differ.
    pub fn axpy_real(&mut self, alpha: f64, other: &DenseMat) {
        assert_eq!(
            (self.rows, self.cols),
            (other.rows, other.cols),
            "DenseMat::axpy_real shape mismatch"
        );
        for (a, b) in self.data.iter_mut().zip(&other.data) {
            *a += b.scale(alpha);
        }
    }

    /// In-place `self += w * src`, from a flat row-major slice of the same
    /// length.
    ///
    /// `w` is the complex factor and `src` the elements added.
    ///
    /// # Panics
    ///
    /// Panics when `src` has another length than the matrix.
    pub fn axpy_flat(&mut self, w: Complex, src: &[Complex]) {
        assert!(
            self.len() == src.len(),
            "DenseMat::axpy_flat length mismatch"
        );
        for (a, b) in self.data.iter_mut().zip(src) {
            *a += w * *b;
        }
    }

    /// Make the square matrix Hermitian in place: every element becomes
    /// `(self + self^dagger) / 2`, so the diagonal is real afterwards.
    ///
    /// # Panics
    ///
    /// Panics when the matrix is not square.
    pub fn hermitize(&mut self) {
        assert_eq!(self.rows, self.cols, "hermitize on non-square matrix");
        let adjoint = self.adjoint();
        self.axpy_real(1.0, &adjoint);
        self.scale_real(0.5);
    }

    /// The matrix scaled by `w`, as a new matrix.
    ///
    /// `w` is the complex factor.
    pub fn scaled(&self, w: Complex) -> DenseMat {
        DenseMat::from_vec(
            self.nrows(),
            self.ncols(),
            self.as_slice().iter().map(|&z| z * w).collect(),
        )
    }

    /// Matrix product `self * other`.
    ///
    /// `other` is the right factor.
    ///
    /// # Panics
    ///
    /// Panics when the shapes do not match.
    pub fn mat_mul(&self, other: &DenseMat) -> DenseMat {
        assert_eq!(self.cols, other.rows, "DenseMat::mat_mul shape mismatch");
        let (n, k, m) = (self.rows, self.cols, other.cols);
        if n == 1 && k == 1 && m == 1 {
            // the scalar product is the k = 1 loop with a single term
            let mut out = DenseMat::zeros_shape(1, 1);
            out.set(0, 0, self.get(0, 0) * other.get(0, 0));
            return out;
        }
        // The rows of the product are taken in blocks, so that a row of
        // `other` serves a whole block while it stays in the cache.
        let mut out = DenseMat::zeros_shape(n, m);
        let block = (BLOCK_BYTES / size_of::<Complex>() / m).clamp(1, n);
        for (rows_of_out, rows_of_left) in out
            .data
            .chunks_mut(block * m)
            .zip(self.data.chunks(block * k))
        {
            block_product(rows_of_left, rows_of_out, &other.data, k, m);
        }
        out
    }

    /// Matrix-vector product `self * x`.
    ///
    /// `x` is the vector of the `cols` elements the rows are multiplied
    /// with.
    ///
    /// # Panics
    ///
    /// Panics when `x` does not hold `cols` elements.
    pub fn mat_vec(&self, x: &[Complex]) -> Vec<Complex> {
        assert_eq!(x.len(), self.cols, "DenseMat::mat_vec shape mismatch");
        (0..self.rows)
            .map(|i| self.row(i).iter().zip(x).map(|(&a, &b)| a * b).sum())
            .collect()
    }

    /// Transpose into a new matrix (`cols x rows`), without conjugation.
    pub fn transpose(&self) -> DenseMat {
        let mut out = DenseMat::zeros_shape(self.cols, self.rows);
        for i in 0..self.rows {
            for j in 0..self.cols {
                out.set(j, i, self.get(i, j));
            }
        }
        out
    }

    /// Conjugate transpose into a new matrix (`cols x rows`).
    pub fn adjoint(&self) -> DenseMat {
        let (rows, cols) = (self.rows, self.cols);
        let mut out = vec![Complex::ZERO; rows * cols];
        for j in 0..cols {
            for i in 0..rows {
                out[j * rows + i] = self.data[i * cols + j].conj();
            }
        }
        DenseMat::from_vec(cols, rows, out)
    }

    /// In-place conjugate transpose into an existing matrix of the
    /// transposed shape.
    ///
    /// `out` is the destination, of the transposed shape.
    ///
    /// # Panics
    ///
    /// Panics when `out` does not have the transposed shape.
    pub fn adjoint_into(&self, out: &mut DenseMat) {
        assert_eq!(
            (out.rows, out.cols),
            (self.cols, self.rows),
            "adjoint_into shape mismatch"
        );
        for i in 0..self.rows {
            for j in 0..self.cols {
                out.set(j, i, self.get(i, j).conj());
            }
        }
    }

    /// Trace of a square matrix.
    ///
    /// # Panics
    ///
    /// Panics when the matrix is not square.
    pub fn trace(&self) -> Complex {
        assert_eq!(self.rows, self.cols, "trace on non-square matrix");
        (0..self.rows).map(|i| self.get(i, i)).sum()
    }

    /// Squared Frobenius norm.
    pub fn fro_norm_sqr(&self) -> f64 {
        self.data.iter().map(|z| z.abs_sqr()).sum()
    }

    /// Frobenius norm.
    pub fn fro_norm(&self) -> f64 {
        self.fro_norm_sqr().sqrt()
    }

    /// The largest departure of the square matrix from Hermiticity: the
    /// largest `|a_ij - conj(a_ji)|` over all pairs, the diagonal
    /// included, where it is `2 |Im a_ii|`.
    ///
    /// # Panics
    ///
    /// Panics when the matrix is not square.
    pub fn hermiticity(&self) -> f64 {
        assert_eq!(self.rows, self.cols, "hermiticity on non-square matrix");
        (0..self.rows)
            .flat_map(|i| {
                (0..self.cols).map(move |j| (self.get(i, j) - self.get(j, i).conj()).abs())
            })
            .fold(0.0, f64::max)
    }

    /// Whether the square matrix is Hermitian within `tol`; the diagonal
    /// entries are not compared with their conjugates.
    ///
    /// `tol` is the absolute tolerance of every compared pair.
    ///
    /// # Panics
    ///
    /// Panics when the matrix is not square.
    pub fn is_hermitian(&self, tol: f64) -> bool {
        assert_eq!(self.rows, self.cols, "is_hermitian on non-square matrix");
        for i in 0..self.rows {
            for j in (i + 1)..self.cols {
                if (self.get(i, j) - self.get(j, i).conj()).abs() > tol {
                    return false;
                }
            }
        }
        true
    }

    /// Assert `(i, j)` is inside the matrix.
    ///
    /// `i` and `j` are the indices checked and `what` the method named in
    /// the message.
    #[inline]
    fn check(&self, i: usize, j: usize, what: &str) {
        assert!(
            i < self.rows && j < self.cols,
            "DenseMat::{what}: ({i}, {j}) is outside a {}x{} matrix",
            self.rows,
            self.cols
        );
    }
}

/// Number of elements a `rows * cols` matrix holds.
///
/// # Panics
///
/// Panics when `rows` or `cols` is zero, or when the product overflows
/// `usize`.
pub(super) fn elements(rows: usize, cols: usize) -> usize {
    assert!(
        rows >= 1 && cols >= 1,
        "DenseMat: shape must be >= 1, got {rows}x{cols}"
    );
    match rows.checked_mul(cols) {
        Some(n) => n,
        None => panic!("DenseMat: shape {rows}x{cols} overflows usize"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::rng::{Rng, SplitMix64};

    /// A fixed 2 x 2 complex matrix for the tests.
    fn fixed_2x2_matrix() -> DenseMat {
        DenseMat::from_rows(&[
            vec![Complex::new(1.0, 1.0), Complex::new(2.0, 0.0)],
            vec![Complex::new(0.0, -1.0), Complex::new(3.0, 2.0)],
        ])
    }

    /// Zero, identity and slice constructors; shape, element and row access.
    #[test]
    fn zeros_identity_and_from_slice_agree_with_the_accessors() {
        let z = DenseMat::zeros(3);
        assert_eq!(z.len(), 9);
        assert_eq!(z.get(2, 2), Complex::ZERO);
        let id = DenseMat::identity(3);
        for i in 0..3 {
            for j in 0..3 {
                assert_eq!(
                    id.get(i, j),
                    if i == j { Complex::ONE } else { Complex::ZERO }
                );
            }
        }
        assert_eq!(id.trace(), Complex::new(3.0, 0.0));
        let fs = DenseMat::from_slice(1, 2, &[Complex::ONE, Complex::I]);
        assert_eq!(fs.get(0, 1), Complex::I);
        assert_eq!(fixed_2x2_matrix().dim(), 2);
        assert_eq!(fixed_2x2_matrix().row(0)[1], Complex::new(2.0, 0.0));
        // rectangular shapes
        let r = DenseMat::zeros_shape(2, 3);
        assert_eq!((r.nrows(), r.ncols()), (2, 3));
        assert_eq!(r.len(), 6);
        assert_eq!(r.row(1).len(), 3);
    }

    /// A shape whose element count overflows `usize` is rejected.
    #[test]
    #[should_panic(expected = "overflows usize")]
    fn zeros_shape_overflow_panics() {
        let _ = DenseMat::zeros_shape(usize::MAX, 2);
    }

    /// Products and adjoints of rectangular matrices.
    #[test]
    fn mat_mul_and_adjoint_handle_rectangular_matrices() {
        let a = DenseMat::from_rows(&[vec![
            Complex::new(1.0, 0.0),
            Complex::new(2.0, 0.0),
            Complex::new(0.0, 1.0),
        ]]);
        let b = DenseMat::from_rows(&[
            vec![Complex::new(1.0, 1.0), Complex::new(0.0, 0.0)],
            vec![Complex::new(2.0, -1.0), Complex::new(1.0, 0.0)],
            vec![Complex::new(0.0, 1.0), Complex::new(3.0, 1.0)],
        ]);
        let c = a.mat_mul(&b); // 1x2
        assert_eq!((c.nrows(), c.ncols()), (1, 2));
        assert!((c.get(0, 0) - Complex::new(4.0, -1.0)).abs() < 1e-15);
        assert!((c.get(0, 1) - Complex::new(1.0, 3.0)).abs() < 1e-15);
        // adjoint of 1x3 -> 3x1
        let at = a.adjoint();
        assert_eq!((at.nrows(), at.ncols()), (3, 1));
        assert_eq!(at.get(2, 0), Complex::new(0.0, -1.0));
        // adjoint_into writes the full adjoint
        let mut out = DenseMat::zeros_shape(2, 3);
        b.adjoint_into(&mut out);
        for i in 0..2 {
            for j in 0..3 {
                assert_eq!(out.get(i, j), b.get(j, i).conj());
            }
        }
    }

    /// Products against hand-computed values and the adjoint product rule.
    #[test]
    fn mat_mul_and_adjoint_match_hand_computation() {
        let a = fixed_2x2_matrix();
        let b = DenseMat::from_rows(&[
            vec![Complex::new(0.0, 1.0), Complex::new(1.0, 0.0)],
            vec![Complex::new(2.0, 2.0), Complex::new(-1.0, 0.0)],
        ]);
        // a * b (hand computed)
        let ab = a.mat_mul(&b);
        assert!((ab.get(0, 0) - Complex::new(3.0, 5.0)).abs() < 1e-15);
        assert!((ab.get(0, 1) - Complex::new(-1.0, 1.0)).abs() < 1e-15);
        assert!((ab.get(1, 0) - Complex::new(3.0, 10.0)).abs() < 1e-15);
        assert!((ab.get(1, 1) - Complex::new(-3.0, -3.0)).abs() < 1e-15);
        // (a*b).adjoint == b.adjoint * a.adjoint
        let lhs = ab.adjoint();
        let rhs = b.adjoint().mat_mul(&a.adjoint());
        assert!((lhs.get(1, 0) - rhs.get(1, 0)).abs() < 1e-15);
        assert!((lhs.fro_norm() - rhs.fro_norm()).abs() < 1e-15);
        // a * b^dagger and a^dagger * b (hand computed)
        for (i, j, want) in [
            (0, 0, Complex::new(3.0, -1.0)),
            (0, 1, Complex::new(2.0, 0.0)),
            (1, 0, Complex::new(2.0, 2.0)),
            (1, 1, Complex::new(-5.0, -4.0)),
        ] {
            assert!((a.mat_mul(&b.adjoint()).get(i, j) - want).abs() < 1e-15);
        }
        for (i, j, want) in [
            (0, 0, Complex::new(-1.0, 3.0)),
            (0, 1, Complex::new(1.0, -2.0)),
            (1, 0, Complex::new(10.0, 4.0)),
            (1, 1, Complex::new(-1.0, 2.0)),
        ] {
            assert!((a.adjoint().mat_mul(&b).get(i, j) - want).abs() < 1e-15);
        }
    }

    /// `mat_mul` against the element-by-element sum over shapes that span
    /// several blocks of rows, with exact zeros in the left factor.
    #[test]
    fn mat_mul_matches_the_reference_across_block_boundaries() {
        let mut rng = SplitMix64::new(20261223);
        // a block holds 32768 / cols rows: the shapes split into 512 + 512 +
        // 76, 32768 + 2 and 5 x 109 + 55 rows
        for (rows, inner, cols) in [(1100, 37, 64), (32770, 3, 1), (600, 5, 300)] {
            let mut a = DenseMat::zeros_shape(rows, inner);
            for i in 0..rows {
                for p in 0..inner {
                    a.set(
                        i,
                        p,
                        if rng.next_f64() < 0.3 {
                            Complex::ZERO
                        } else {
                            rng.rand_complex(1.0)
                        },
                    );
                }
            }
            let mut b = DenseMat::zeros_shape(inner, cols);
            for p in 0..inner {
                for j in 0..cols {
                    b.set(p, j, rng.rand_complex(1.0));
                }
            }
            let got = a.mat_mul(&b);
            for i in 0..rows {
                for j in 0..cols {
                    let mut sum = Complex::ZERO;
                    for p in 0..inner {
                        let value = a.get(i, p);
                        if value == Complex::ZERO {
                            continue;
                        }
                        sum += value * b.get(p, j);
                    }
                    assert_eq!(got.get(i, j), sum, "({i}, {j}) of {rows}x{inner}x{cols}");
                }
            }
        }
    }

    /// `mat_vec` against a hand-computed product, as the product with the
    /// identity and for a rectangular matrix; a vector of another length
    /// is rejected.
    #[test]
    fn mat_vec_matches_hand_computation() {
        let a = fixed_2x2_matrix();
        let x = vec![Complex::new(1.0, 0.0), Complex::new(0.0, 1.0)];
        // row 0: (1 + i) + 2 i = 1 + 3 i; row 1: -i + (3 + 2 i) i = -2 + 2 i
        assert_eq!(
            a.mat_vec(&x),
            vec![Complex::new(1.0, 3.0), Complex::new(-2.0, 2.0)]
        );
        assert_eq!(DenseMat::identity(2).mat_vec(&x), x);
        let y = vec![Complex::ONE, Complex::I, Complex::new(2.0, -1.0)];
        let r = DenseMat::from_real(1, 3, &[1.0, 2.0, 3.0]);
        // 1 + 2 i + 3 (2 - i) = 7 - i
        assert_eq!(r.mat_vec(&y), vec![Complex::new(7.0, -1.0)]);
    }

    /// A vector of another length is rejected by `mat_vec`.
    #[test]
    #[should_panic(expected = "DenseMat::mat_vec shape mismatch")]
    fn mat_vec_shape_mismatch_panics() {
        let _ = DenseMat::identity(2).mat_vec(&[Complex::ONE]);
    }

    /// Real scaling, `axpy_real`, the Frobenius norm and the Hermitian check.
    #[test]
    fn scale_real_axpy_real_fro_norm_and_is_hermitian_agree() {
        let mut a = fixed_2x2_matrix();
        let b = a.clone();
        a.scale_real(2.0);
        for i in 0..2 {
            for j in 0..2 {
                assert_eq!(a.get(i, j), b.get(i, j) * Complex::new(2.0, 0.0));
            }
        }
        a.axpy_real(-0.5, &b);
        for i in 0..2 {
            for j in 0..2 {
                assert_eq!(a.get(i, j), b.get(i, j) * Complex::new(1.5, 0.0));
            }
        }
        // fro norm of identity 2x2 = sqrt(2)
        assert!((DenseMat::identity(2).fro_norm() - 2.0f64.sqrt()).abs() < 1e-15);
        let h = DenseMat::from_rows(&[
            vec![Complex::new(1.0, 0.0), Complex::new(2.0, 1.0)],
            vec![Complex::new(2.0, -1.0), Complex::new(3.0, 0.0)],
        ]);
        assert!(h.is_hermitian(1e-14));
    }

    /// Scaling by a complex factor in place, zeroing, and the scaled copy
    /// that leaves the matrix unchanged.
    #[test]
    fn scale_zero_and_scaled_agree() {
        let b = fixed_2x2_matrix();
        let w = Complex::new(1.0, -1.0);
        let mut a = b.clone();
        a.scale(w);
        for i in 0..2 {
            for j in 0..2 {
                assert_eq!(a.get(i, j), w * b.get(i, j));
            }
        }
        let s = b.scaled(w);
        assert_eq!(s, a);
        assert_eq!(b, fixed_2x2_matrix());
        a.zero();
        assert_eq!(a, DenseMat::zeros(2));
    }

    /// `column` returns a column of a rectangular matrix as a new vector
    /// and agrees with `get`.
    #[test]
    fn column_returns_the_column() {
        let m = DenseMat::from_real(2, 3, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(m.column(0), vec![Complex::from(1.0), Complex::from(4.0)]);
        assert_eq!(m.column(2), vec![Complex::from(3.0), Complex::from(6.0)]);
        let a = fixed_2x2_matrix();
        for j in 0..2 {
            let by_hand: Vec<Complex> = (0..2).map(|i| a.get(i, j)).collect();
            assert_eq!(a.column(j), by_hand);
        }
    }

    /// A column outside the matrix is rejected.
    #[test]
    #[should_panic(expected = "DenseMat::column: (0, 3) is outside a 2x3 matrix")]
    fn column_outside_panics() {
        let _ = DenseMat::zeros_shape(2, 3).column(3);
    }

    /// Out-of-range access is a programming error.
    #[test]
    #[should_panic(expected = "outside")]
    fn get_outside_the_matrix_panics() {
        let _ = DenseMat::zeros(2).get(2, 0);
    }

    /// An access outside the matrix names the method and the shape.
    #[test]
    #[should_panic(expected = "DenseMat::get: (1, 3) is outside a 2x3 matrix")]
    fn get_outside_the_matrix_names_the_method_and_the_shape() {
        let _ = DenseMat::zeros_shape(2, 3).get(1, 3);
    }

    /// Copying from another matrix and multiplication by the identity.
    #[test]
    fn set_from_copies_and_the_identity_is_the_unit() {
        let mut a = DenseMat::zeros(2);
        a.set_from(&fixed_2x2_matrix());
        assert_eq!(a, fixed_2x2_matrix());
        let id = DenseMat::identity(2);
        assert_eq!(id.mat_mul(&a), a);
        assert_eq!(a.mat_mul(&id), a);
    }

    /// `axpy` rejects matrices of different shapes.
    #[test]
    #[should_panic(expected = "DenseMat::axpy shape mismatch")]
    fn axpy_shape_mismatch_panics() {
        let mut dst = DenseMat::zeros(2);
        let src = DenseMat::zeros_shape(2, 3);
        dst.axpy(Complex::ONE, &src);
    }

    /// `axpy_flat` rejects a slice of another length.
    #[test]
    #[should_panic(expected = "DenseMat::axpy_flat length mismatch")]
    fn axpy_flat_length_mismatch_panics() {
        let mut dst = DenseMat::zeros(2);
        dst.axpy_flat(Complex::ONE, &[Complex::ONE; 3]);
    }

    /// `axpy` and `axpy_flat` add a complex multiple of another matrix and
    /// of a flat slice.
    #[test]
    fn axpy_and_axpy_flat_agree() {
        let b = fixed_2x2_matrix();
        let w = Complex::new(0.5, 2.0);
        let mut a = DenseMat::zeros(2);
        a.axpy(w, &b);
        for i in 0..2 {
            for j in 0..2 {
                assert_eq!(a.get(i, j), w * b.get(i, j));
            }
        }
        let mut c = DenseMat::zeros(2);
        c.axpy_flat(w, b.as_slice());
        assert_eq!(c, a);
    }

    /// A zero shape is rejected by a constructor.
    #[test]
    #[should_panic(expected = "DenseMat: shape must be >= 1")]
    fn from_vec_zero_shape_panics() {
        let _ = DenseMat::from_vec(0, 2, vec![]);
    }

    /// Constructors, element access and the real conversion round-trip.
    #[test]
    fn from_vec_round_trips_and_the_element_accessors_agree() {
        let mut m = DenseMat::zeros_shape(2, 3);
        assert_eq!((m.nrows(), m.ncols()), (2, 3));
        m.set(1, 2, Complex::new(1.0, -1.0));
        m.add_to(1, 2, Complex::new(0.5, 1.0));
        assert_eq!(m.get(1, 2), Complex::new(1.5, 0.0));
        assert_eq!(m.as_slice()[3 + 2], Complex::new(1.5, 0.0));
        let eye = DenseMat::identity(3);
        for i in 0..3 {
            for j in 0..3 {
                let expected = if i == j { Complex::ONE } else { Complex::ZERO };
                assert_eq!(eye.get(i, j), expected);
            }
        }
        let r = DenseMat::from_real(2, 2, &[1.0, 2.0, 3.0, 4.0]);
        assert_eq!(r.get(0, 1), Complex::from(2.0));
        let v = DenseMat::from_vec(2, 2, r.as_slice().to_vec());
        assert_eq!(v, r);
    }

    /// `from_real`, `add_to` and the two views on a literal 2 x 3 case.
    #[test]
    fn from_real_add_to_and_as_view_agree() {
        let mut m = DenseMat::from_real(2, 3, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!((m.nrows(), m.ncols()), (2, 3));
        m.add_to(0, 2, Complex::new(0.0, 1.0));
        assert_eq!(m.get(0, 2), Complex::new(3.0, 1.0));
        assert_eq!(m.as_view().get(1, 0), Complex::from(4.0));
        let view = MatView::new(3, 2, m.as_slice());
        assert_eq!((view.nrows(), view.ncols()), (3, 2));
        assert_eq!(view.get(1, 0), Complex::new(3.0, 1.0));
        assert_eq!(view.get(2, 1), Complex::from(6.0));
    }

    /// `from_diag` and `from_diag_real` place their entries on the
    /// diagonal of a square matrix, the other elements being zero.
    #[test]
    fn from_diag_builds_diagonal_matrices() {
        let diag = [
            Complex::new(1.0, -1.0),
            Complex::ZERO,
            Complex::new(2.5, 3.0),
        ];
        let d = DenseMat::from_diag(&diag);
        assert_eq!((d.nrows(), d.ncols()), (3, 3));
        for (i, &z) in diag.iter().enumerate() {
            for j in 0..3 {
                let expected = if i == j { z } else { Complex::ZERO };
                assert_eq!(d.get(i, j), expected);
            }
        }
        assert_eq!(d.trace(), Complex::new(3.5, 2.0));
        assert_eq!(DenseMat::from_diag(&[Complex::I]).get(0, 0), Complex::I);
        let r = DenseMat::from_diag_real(&[4.0, -1.0]);
        let want = DenseMat::from_rows(&[
            vec![Complex::from(4.0), Complex::ZERO],
            vec![Complex::ZERO, Complex::from(-1.0)],
        ]);
        assert_eq!(r, want);
    }

    /// An empty diagonal is rejected.
    #[test]
    #[should_panic(expected = "DenseMat::from_diag needs at least one element")]
    fn from_diag_empty_panics() {
        let _ = DenseMat::from_diag(&[]);
    }

    /// An empty real diagonal is rejected.
    #[test]
    #[should_panic(expected = "DenseMat::from_diag_real needs at least one element")]
    fn from_diag_real_empty_panics() {
        let _ = DenseMat::from_diag_real(&[]);
    }

    /// `transpose` swaps the indices of a rectangular matrix, restores
    /// the matrix when applied twice and equals the adjoint on a real
    /// matrix; the imaginary parts are kept.
    #[test]
    fn transpose_swaps_the_indices() {
        let a = DenseMat::from_rows(&[
            vec![
                Complex::new(1.0, 1.0),
                Complex::new(2.0, 0.0),
                Complex::new(0.0, -1.0),
            ],
            vec![
                Complex::new(0.0, -1.0),
                Complex::new(3.0, 2.0),
                Complex::new(-4.0, 5.0),
            ],
        ]);
        let t = a.transpose();
        assert_eq!((t.nrows(), t.ncols()), (3, 2));
        for i in 0..2 {
            for j in 0..3 {
                assert_eq!(t.get(j, i), a.get(i, j));
            }
        }
        assert_eq!(t.transpose(), a);
        assert_eq!(t.get(0, 0), Complex::new(1.0, 1.0));
        let r = DenseMat::from_real(2, 3, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(r.transpose(), r.adjoint());
    }

    /// `hermitize` replaces every element by `(self + self^dagger) / 2`: the
    /// diagonal becomes real and the lower triangle the conjugate of the
    /// upper one; off-diagonal elements that already form conjugate pairs
    /// keep their values.
    #[test]
    fn hermitize_averages_with_the_adjoint() {
        let mut a = DenseMat::from_rows(&[
            vec![Complex::new(1.0, 7.0), Complex::new(2.0, 1.0)],
            vec![Complex::new(9.0, 9.0), Complex::new(3.0, -4.0)],
        ]);
        a.hermitize();
        assert_eq!(a.get(0, 0), Complex::new(1.0, 0.0));
        assert_eq!(a.get(0, 1), Complex::new(5.5, -4.0));
        assert_eq!(a.get(1, 0), Complex::new(5.5, 4.0));
        assert_eq!(a.get(1, 1), Complex::new(3.0, 0.0));
        assert!(a.is_hermitian(0.0));
        let mut b = DenseMat::from_rows(&[
            vec![Complex::new(0.1, 0.3), Complex::new(-2.0, 0.5)],
            vec![Complex::new(-2.0, -0.5), Complex::new(4.0, 0.0)],
        ]);
        let before = b.clone();
        b.hermitize();
        assert_eq!(b.get(0, 0), Complex::new(0.1, 0.0));
        assert_eq!(b.get(0, 1), before.get(0, 1));
        assert_eq!(b.get(1, 0), before.get(1, 0));
        assert_eq!(b.get(1, 1), before.get(1, 1));
    }

    /// A non-square matrix is rejected.
    #[test]
    #[should_panic(expected = "hermitize on non-square matrix")]
    fn hermitize_non_square_panics() {
        DenseMat::zeros_shape(2, 3).hermitize();
    }

    /// `hermiticity` is zero for a Hermitian matrix, twice the imaginary
    /// part of a diagonal element and the size of the departure of an
    /// off-diagonal pair.
    #[test]
    fn hermiticity_measures_the_departure() {
        let mut a = DenseMat::from_rows(&[
            vec![Complex::new(1.0, 0.0), Complex::new(2.0, 1.0)],
            vec![Complex::new(2.0, -1.0), Complex::new(3.0, 0.0)],
        ]);
        assert_eq!(a.hermiticity(), 0.0);
        a.set(1, 1, Complex::new(3.0, 0.25));
        assert_eq!(a.hermiticity(), 0.5);
        a.set(1, 1, Complex::new(3.0, 0.0));
        a.set(0, 1, Complex::new(2.5, 1.0));
        assert_eq!(a.hermiticity(), 0.5);
        assert!(!a.is_hermitian(0.2));
    }

    /// A non-square matrix is rejected by `hermiticity`.
    #[test]
    #[should_panic(expected = "hermiticity on non-square matrix")]
    fn hermiticity_non_square_panics() {
        DenseMat::zeros_shape(2, 3).hermiticity();
    }
}
