//
// Project : Fir (西湖)
// File    : src/sparse/csr.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : sparse matrices in the compressed sparse row format
//

use std::mem::size_of;

use crate::complex::Complex;
use crate::linalg::DenseMat;

/// A matrix in the compressed sparse row format: the entries of a row
/// are contiguous, with ascending columns.
#[derive(Clone, Debug, PartialEq)]
pub struct Csr {
    /// Number of rows.
    nrows: usize,

    /// Number of columns.
    ncols: usize,

    /// For each row, the position of its first entry in `cols` and
    /// `values`; the last element is the number of entries.
    row_ptr: Vec<usize>,

    /// Column of each entry.
    cols: Vec<usize>,

    /// Value of each entry.
    values: Vec<Complex>,
}

impl Csr {
    /// The `rows * cols` matrix of the `(row, column, value)` triples
    /// `entries` in any order: equal positions are summed and zero values
    /// dropped.
    ///
    /// `rows` and `cols` are the numbers of rows and columns, and
    /// `entries` the triples; a row without a triple holds no entry.
    ///
    /// # Panics
    ///
    /// Panics when a triple lies outside the matrix.
    pub fn from_entries(rows: usize, cols: usize, entries: Vec<(usize, usize, Complex)>) -> Csr {
        for &(row, col, _) in &entries {
            assert!(
                row < rows && col < cols,
                "Csr::from_entries: ({row}, {col}) lies outside the {rows}x{cols} matrix"
            );
        }
        // counting sort by row: `start[row]..start[row + 1]` receives the
        // entries of the row
        let mut start = vec![0usize; rows + 1];
        for &(row, _, _) in &entries {
            start[row + 1] += 1;
        }
        for row in 0..rows {
            start[row + 1] += start[row];
        }
        let mut next = start.clone();
        let mut sorted_cols = vec![0usize; entries.len()];
        let mut sorted_values = vec![Complex::ZERO; entries.len()];
        for (row, col, value) in entries {
            let k = next[row];
            next[row] += 1;
            sorted_cols[k] = col;
            sorted_values[k] = value;
        }
        // sort the columns within each row and merge the equal positions,
        // compacting in place: the written entries never reach the unread
        // ones
        let mut row_ptr = Vec::with_capacity(rows + 1);
        let mut written = 0usize;
        row_ptr.push(0);
        let mut line: Vec<(usize, Complex)> = Vec::new();
        for row in 0..rows {
            let (from, to) = (start[row], start[row + 1]);
            line.clear();
            line.extend(
                sorted_cols[from..to]
                    .iter()
                    .zip(&sorted_values[from..to])
                    .map(|(&col, &value)| (col, value)),
            );
            line.sort_unstable_by_key(|&(col, _)| col);
            let first = written;
            for &(col, value) in &line {
                if written > first && sorted_cols[written - 1] == col {
                    sorted_values[written - 1] += value;
                } else {
                    sorted_cols[written] = col;
                    sorted_values[written] = value;
                    written += 1;
                }
            }
            let mut kept = first;
            for k in first..written {
                if sorted_values[k] != Complex::ZERO {
                    sorted_cols[kept] = sorted_cols[k];
                    sorted_values[kept] = sorted_values[k];
                    kept += 1;
                }
            }
            written = kept;
            row_ptr.push(written);
        }
        sorted_cols.truncate(written);
        sorted_values.truncate(written);
        Csr {
            nrows: rows,
            ncols: cols,
            row_ptr,
            cols: sorted_cols,
            values: sorted_values,
        }
    }

    /// Number of rows.
    pub fn nrows(&self) -> usize {
        self.nrows
    }

    /// Number of columns.
    pub fn ncols(&self) -> usize {
        self.ncols
    }

    /// Number of entries.
    pub fn nnz(&self) -> usize {
        self.values.len()
    }

    /// Heap storage in bytes, counting the full capacity of the row
    /// pointers, column indices and values.
    pub fn bytes(&self) -> usize {
        self.row_ptr.capacity() * size_of::<usize>()
            + self.cols.capacity() * size_of::<usize>()
            + self.values.capacity() * size_of::<Complex>()
    }

    /// The row pointers: `row_ptr[row]..row_ptr[row + 1]` is the range
    /// of the entries of the row.
    pub fn row_ptr(&self) -> &[usize] {
        &self.row_ptr
    }

    /// Column of each entry.
    pub fn cols(&self) -> &[usize] {
        &self.cols
    }

    /// Value of each entry.
    pub fn values(&self) -> &[Complex] {
        &self.values
    }

    /// The element `(row, col)`, zero when the matrix holds no entry
    /// there.
    ///
    /// `row` and `col` are the position of the element.
    ///
    /// # Panics
    ///
    /// Panics when `(row, col)` lies outside the matrix.
    pub fn get(&self, row: usize, col: usize) -> Complex {
        assert!(
            row < self.nrows && col < self.ncols,
            "Csr::get: ({row}, {col}) lies outside the {}x{} matrix",
            self.nrows,
            self.ncols
        );
        self.cols[self.row_ptr[row]..self.row_ptr[row + 1]]
            .binary_search(&col)
            .map(|k| self.values[self.row_ptr[row] + k])
            .unwrap_or(Complex::ZERO)
    }

    /// The product `A x` of the matrix by the vector `x`.
    ///
    /// `x` is the vector, with one element per column.
    ///
    /// # Panics
    ///
    /// Panics when `x` does not have one element per column.
    pub fn mat_vec(&self, x: &[Complex]) -> Vec<Complex> {
        assert!(
            x.len() == self.ncols,
            "Csr::mat_vec: the vector has {} elements, the matrix {cols} columns",
            x.len(),
            cols = self.ncols
        );
        let mut y = vec![Complex::ZERO; self.nrows];
        self.mat_vec_rows_into(0, x, &mut y);
        y
    }

    /// Overwrites `out` with consecutive rows of the product `A x`.
    ///
    /// `first` is the first row to compute, `x` the input vector and
    /// `out` the output slice, one element per requested row.
    ///
    /// # Panics
    ///
    /// Panics when `x` does not have one element per column or when
    /// `first..first + out.len()` lies outside the matrix.
    pub fn mat_vec_rows_into(&self, first: usize, x: &[Complex], out: &mut [Complex]) {
        assert_eq!(
            x.len(),
            self.ncols,
            "Csr::mat_vec_rows_into: vector length mismatch"
        );
        assert!(
            first <= self.nrows && out.len() <= self.nrows - first,
            "Csr::mat_vec_rows_into: rows outside the matrix"
        );
        for (offset, y_row) in out.iter_mut().enumerate() {
            let row = first + offset;
            let mut sum = Complex::ZERO;
            for k in self.row_ptr[row]..self.row_ptr[row + 1] {
                sum += self.values[k] * x[self.cols[k]];
            }
            *y_row = sum;
        }
    }

    /// The dense matrix of the same entries.
    ///
    /// # Panics
    ///
    /// Panics when the matrix has no row or no column, which a
    /// [`DenseMat`] cannot represent.
    pub fn to_dense(&self) -> DenseMat {
        let mut out = DenseMat::zeros_shape(self.nrows, self.ncols);
        for row in 0..self.nrows {
            for k in self.row_ptr[row]..self.row_ptr[row + 1] {
                out.set(row, self.cols[k], self.values[k]);
            }
        }
        out
    }

    /// The largest violation of Hermiticity: the largest modulus of
    /// `A_ij - conj(A_ji)` over the stored entries, the diagonal
    /// included. A stored entry without its transpose contributes its own
    /// modulus. Returns `NaN` if any difference has a `NaN` modulus.
    ///
    /// # Panics
    ///
    /// Panics when the matrix is not square.
    pub fn hermiticity(&self) -> f64 {
        assert!(
            self.nrows == self.ncols,
            "Csr::hermiticity: the matrix is {}x{}",
            self.nrows,
            self.ncols
        );
        let mut worst = 0.0f64;
        for row in 0..self.nrows {
            for k in self.row_ptr[row]..self.row_ptr[row + 1] {
                let mirror = self.get(self.cols[k], row).conj();
                let diff = (self.values[k] - mirror).abs();
                if diff.is_nan() {
                    return diff;
                }
                worst = worst.max(diff);
            }
        }
        worst
    }

    /// Whether the matrix is Hermitian: whether [`Csr::hermiticity`] is
    /// at most `tol`.
    ///
    /// `tol` is the largest violation accepted.
    pub fn is_hermitian(&self, tol: f64) -> bool {
        self.hermiticity() <= tol
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::rng::{Rng, Xorshift64};

    use crate::testing::{assert_close, assert_close_complex_slices, assert_close_mat};

    /// A random list of `nnz` `(row, column, value)` triples of a
    /// `rows * cols` matrix, with repeated positions.
    fn triples(
        rows: usize,
        cols: usize,
        nnz: usize,
        rng: &mut Xorshift64,
    ) -> Vec<(usize, usize, Complex)> {
        (0..nnz)
            .map(|_| {
                let value = Complex::new(rng.next_f64() - 0.5, rng.next_f64() - 0.5);
                (rng.rand_index(rows), rng.rand_index(cols), value)
            })
            .collect()
    }

    /// The dense matrix of the triples, the equal positions summed.
    fn dense_of(entries: &[(usize, usize, Complex)], rows: usize, cols: usize) -> DenseMat {
        let mut out = DenseMat::zeros_shape(rows, cols);
        for &(row, col, value) in entries {
            out.add_to(row, col, value);
        }
        out
    }

    /// The matrix is its triples: element by element, also where it holds
    /// no entry, and its product with a vector is that of the dense
    /// matrix.
    #[test]
    fn csr_holds_its_triples_and_multiplies_like_the_dense_matrix() {
        let mut rng = Xorshift64::new(41);
        let (rows, cols) = (9, 7);
        let entries = triples(rows, cols, 40, &mut rng);
        let dense = dense_of(&entries, rows, cols);
        let csr = Csr::from_entries(rows, cols, entries);
        assert_eq!((csr.nrows(), csr.ncols()), (rows, cols));
        for row in 0..rows {
            assert!(csr.cols()[csr.row_ptr()[row]..csr.row_ptr()[row + 1]].is_sorted());
            for col in 0..cols {
                assert_eq!(csr.get(row, col), dense.get(row, col), "({row}, {col})");
            }
        }
        assert_close_mat(&csr.to_dense(), &dense, 0.0, 0.0, "dense");
        let x: Vec<Complex> = triples(1, cols, cols, &mut rng)
            .into_iter()
            .map(|(_, _, value)| value)
            .collect();
        let y = csr.mat_vec(&x);
        assert_close_complex_slices(&y, &dense.mat_vec(&x), 1e-14, 1e-14, "y");
    }

    /// Equal positions are summed, zero values dropped, and the columns
    /// of a row ascend.
    #[test]
    fn from_entries_merges_equal_positions_and_drops_zeros() {
        let entries = vec![
            (0, 1, Complex::ONE),
            (1, 0, Complex::from(2.0)),
            (0, 1, -Complex::ONE),
            (0, 0, Complex::ZERO),
        ];
        let csr = Csr::from_entries(2, 2, entries);
        assert_eq!(csr.nnz(), 1);
        assert_eq!(csr.get(0, 1), Complex::ZERO);
        assert_eq!(csr.get(1, 0), Complex::from(2.0));
        assert_eq!(csr.cols(), &[0]);
        assert_eq!(csr.values(), &[Complex::from(2.0)]);
        assert_eq!(csr.row_ptr(), &[0, 0, 1]);
        assert_eq!(Csr::from_entries(0, 0, Vec::new()).nnz(), 0);
    }

    /// A triple outside the matrix is rejected.
    #[test]
    #[should_panic(expected = "Csr::from_entries: (0, 1) lies outside the 1x1 matrix")]
    fn from_entries_entry_outside_panics() {
        Csr::from_entries(1, 1, vec![(0, 1, Complex::ONE)]);
    }

    /// A row outside the matrix is rejected.
    #[test]
    #[should_panic(expected = "Csr::from_entries: (1, 0) lies outside the 1x1 matrix")]
    fn from_entries_row_outside_panics() {
        Csr::from_entries(1, 1, vec![(1, 0, Complex::ONE)]);
    }

    /// An element outside the matrix is rejected.
    #[test]
    #[should_panic(expected = "Csr::get: (0, 2) lies outside the 1x2 matrix")]
    fn get_outside_panics() {
        let csr = Csr::from_entries(1, 2, vec![(0, 0, Complex::ONE)]);
        csr.get(0, 2);
    }

    /// A vector of the wrong length is rejected.
    #[test]
    #[should_panic(expected = "Csr::mat_vec: the vector has 1 elements, the matrix 2 columns")]
    fn mat_vec_wrong_length_panics() {
        let csr = Csr::from_entries(1, 2, vec![(0, 0, Complex::ONE)]);
        csr.mat_vec(&[Complex::ONE]);
    }

    /// Two row blocks overwrite the entire output, including an empty row.
    #[test]
    fn mat_vec_rows_into_overwrites_each_block() {
        let csr = Csr::from_entries(3, 2, vec![(0, 0, Complex::ONE), (2, 1, Complex::I)]);
        let x = [Complex::I, -Complex::ONE];
        let mut y = [Complex::ONE; 3];
        csr.mat_vec_rows_into(0, &x, &mut y[..1]);
        csr.mat_vec_rows_into(1, &x, &mut y[1..]);
        assert_eq!(y, [Complex::I, Complex::ZERO, -Complex::I]);
        assert_eq!(csr.mat_vec(&x), y);
    }

    /// The input vector must cover all columns.
    #[test]
    #[should_panic(expected = "Csr::mat_vec_rows_into: vector length mismatch")]
    fn mat_vec_rows_into_wrong_length_panics() {
        let csr = Csr::from_entries(1, 2, Vec::new());
        csr.mat_vec_rows_into(0, &[Complex::ONE], &mut [Complex::ZERO]);
    }

    /// The requested block must fit in the matrix.
    #[test]
    #[should_panic(expected = "Csr::mat_vec_rows_into: rows outside the matrix")]
    fn mat_vec_rows_into_block_past_the_end_panics() {
        let csr = Csr::from_entries(2, 1, Vec::new());
        csr.mat_vec_rows_into(1, &[Complex::ONE], &mut [Complex::ZERO; 2]);
    }

    /// The dense matrix needs a row and a column.
    #[test]
    #[should_panic(expected = "DenseMat shape must be >= 1, got 0x0")]
    fn to_dense_without_a_row_or_column_panics() {
        Csr::from_entries(0, 0, Vec::new()).to_dense();
    }

    /// A Hermitian matrix has no violation, a missing or a perturbed
    /// entry its modulus, an imaginary diagonal entry twice its imaginary
    /// part; the check stays finite for huge entries.
    #[test]
    fn hermiticity_cases() {
        let value = Complex::new(0.5, 0.25);
        let hermitian = vec![
            (0, 0, Complex::ONE),
            (1, 1, Complex::from(2.0)),
            (0, 1, value),
            (1, 0, value.conj()),
        ];
        let csr = Csr::from_entries(2, 2, hermitian);
        assert_eq!(csr.hermiticity(), 0.0);
        assert!(csr.is_hermitian(0.0));
        // an entry without its transpose
        let missing = Csr::from_entries(2, 2, vec![(0, 0, Complex::ONE), (0, 1, value)]);
        assert_eq!(missing.hermiticity(), value.abs());
        assert!(!missing.is_hermitian(1e-12));
        // a perturbed entry
        let perturbed = Csr::from_entries(
            2,
            2,
            vec![
                (0, 0, Complex::ONE),
                (1, 1, Complex::from(2.0)),
                (0, 1, value),
                (1, 0, value.conj() + Complex::from(1e-3)),
            ],
        );
        assert_close(perturbed.hermiticity(), 1e-3, 1e-15, 0.0, "perturbed");
        assert!(!perturbed.is_hermitian(1e-12));
        // an imaginary diagonal entry
        let diagonal = Csr::from_entries(1, 1, vec![(0, 0, Complex::I)]);
        assert_eq!(diagonal.hermiticity(), 2.0);
        let dense = diagonal.to_dense();
        assert!(!diagonal.is_hermitian(0.0));
        assert!(!dense.is_hermitian(0.0));
        assert!(diagonal.is_hermitian(2.0));
        assert!(dense.is_hermitian(2.0));
        // huge entries: the violation is finite
        let huge = Csr::from_entries(
            2,
            2,
            vec![
                (0, 0, Complex::from(1.4e308)),
                (1, 1, Complex::from(1.4e308)),
                (0, 1, Complex::from(1e307)),
            ],
        );
        assert_eq!(huge.hermiticity(), 1e307);
        assert!(!huge.is_hermitian(1e290));
    }

    /// A NaN violation must not be lost when taking the maximum.
    #[test]
    fn hermiticity_propagates_nan_in_both_storage_formats() {
        let csr = Csr::from_entries(2, 2, vec![(1, 0, Complex::from(f64::NAN))]);
        let dense = csr.to_dense();
        assert!(csr.hermiticity().is_nan());
        assert!(dense.hermiticity().is_nan());
        assert!(!csr.is_hermitian(1e-12));
        assert!(!dense.is_hermitian(1e-12));
    }

    /// The check needs a square matrix.
    #[test]
    #[should_panic(expected = "Csr::hermiticity: the matrix is 1x2")]
    fn hermiticity_of_a_rectangular_matrix_panics() {
        Csr::from_entries(1, 2, vec![(0, 1, Complex::ONE)]).hermiticity();
    }

    /// Merging entries does not release the space reserved for them.
    #[test]
    fn bytes_counts_the_capacity_of_all_three_arrays() {
        let entries: Vec<(usize, usize, Complex)> =
            (0..5).map(|k| (k % 3, k, Complex::ONE)).collect();
        let csr = Csr::from_entries(3, 5, entries);
        assert_eq!(csr.nnz(), 5);
        assert_eq!(
            csr.bytes(),
            5 * (size_of::<usize>() + size_of::<Complex>()) + 4 * size_of::<usize>()
        );
        let merged = Csr::from_entries(3, 5, vec![(0, 0, Complex::ONE); 5]);
        assert_eq!(merged.nnz(), 1);
        assert_eq!(merged.bytes(), csr.bytes());
    }
}
