//
// Project : Fir (西湖)
// File    : src/linalg/view.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : a borrowed view of a row-major complex slice as a matrix
//

use crate::complex::Complex;

use crate::linalg::mat::elements;

/// A borrowed view of a row-major `rows * cols` slice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MatrixRef<'a> {
    /// Number of rows.
    rows: usize,

    /// Number of columns.
    cols: usize,

    /// Row-major storage of `rows * cols` elements.
    data: &'a [Complex],
}

impl<'a> MatrixRef<'a> {
    /// View the row-major slice `data` as a `rows * cols` matrix.
    ///
    /// `rows` is the number of rows, `cols` the number of columns and `data`
    /// the row-major storage.
    ///
    /// # Panics
    ///
    /// Panics when the shape is smaller than `1 x 1`, when it does not
    /// fit in a `usize`, or when `data` does not hold `rows * cols`
    /// elements.
    pub fn new(rows: usize, cols: usize, data: &'a [Complex]) -> MatrixRef<'a> {
        assert_eq!(
            data.len(),
            elements(rows, cols),
            "MatrixRef::new length mismatch"
        );
        MatrixRef { rows, cols, data }
    }

    /// Number of rows.
    pub fn nrows(&self) -> usize {
        self.rows
    }

    /// Number of columns.
    pub fn ncols(&self) -> usize {
        self.cols
    }

    /// Element `(i, j)`.
    ///
    /// `i` is the row index and `j` the column index.
    ///
    /// # Panics
    ///
    /// Panics when `(i, j)` is outside the matrix.
    pub fn get(&self, i: usize, j: usize) -> Complex {
        assert!(
            i < self.rows && j < self.cols,
            "MatrixRef::get: ({i}, {j}) is outside a {}x{} matrix",
            self.rows,
            self.cols
        );
        self.data[i * self.cols + j]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::linalg::DenseMat;

    /// A view reports the shape and the elements of the matrix, and a flat
    /// view of the storage reads the same elements.
    #[test]
    fn views() {
        let m = DenseMat::from_real(2, 2, &[1.0, 2.0, 3.0, 4.0]);
        let view = m.as_view();
        assert_eq!((view.nrows(), view.ncols()), (2, 2));
        assert_eq!(view.get(1, 0), Complex::from(3.0));
        let direct = MatrixRef::new(1, 4, m.as_slice());
        assert_eq!(direct.get(0, 3), Complex::from(4.0));
    }

    /// A slice of the wrong length is a programming error.
    #[test]
    #[should_panic(expected = "length mismatch")]
    fn wrong_length() {
        let _ = MatrixRef::new(2, 2, &[Complex::ZERO; 3]);
    }
}
