//
// Project : Fir (西湖)
// File    : src/linalg/product.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the kernel of the matrix product, one block of rows
//

use crate::complex::Complex;

/// One block of rows of a matrix product, added to `out`.
///
/// `left` holds the rows of the left factor the block takes, `inner`
/// elements each and one after the other.
///
/// `out` holds the rows of the block, `cols` elements each; the
/// products are added to the values found there.
///
/// `right` holds the `inner x cols` right factor, row by row.
///
/// `inner` is the number of columns of the left factor, the number of
/// rows of `right`.
///
/// `cols` is the number of columns of the right factor.
///
/// An element of a row of `out` takes the products with a column of
/// `right` one after the other, the exact zeros of `left` skipped: the
/// values of [`DenseMat::mat_mul`](crate::linalg::DenseMat::mat_mul),
/// whatever rows a block holds.
///
/// # Panics
///
/// Panics when `inner` or `cols` is zero, when `out` does not hold
/// whole rows, when `left` does not hold `inner` elements for every row
/// of `out`, or when `right` does not hold `inner` rows.
pub fn block_product(
    left: &[Complex],
    out: &mut [Complex],
    right: &[Complex],
    inner: usize,
    cols: usize,
) {
    assert!(
        inner >= 1 && cols >= 1,
        "block_product: inner and cols must be >= 1, got {inner} and {cols}"
    );
    let rows = out.len() / cols;
    assert!(
        out.len().is_multiple_of(cols),
        "block_product: out holds {} elements, not rows of {cols}",
        out.len()
    );
    assert!(
        left.len().is_multiple_of(inner) && left.len() / inner == rows,
        "block_product: left holds {} elements for {rows} rows of {inner}",
        left.len()
    );
    assert!(
        right.len().is_multiple_of(cols) && right.len() / cols == inner,
        "block_product: right holds {} elements, not {inner} rows of {cols}",
        right.len()
    );
    for (k, row_of_right) in right.chunks_exact(cols).enumerate() {
        for (row_of_out, row_of_left) in out.chunks_exact_mut(cols).zip(left.chunks_exact(inner)) {
            let value = row_of_left[k];
            if value == Complex::ZERO {
                continue;
            }
            for (element, &factor) in row_of_out.iter_mut().zip(row_of_right) {
                *element += value * factor;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::rng::{Rng, SplitMix64};

    /// A random complex vector of `n` elements.
    fn random_vector(n: usize, rng: &mut SplitMix64) -> Vec<Complex> {
        (0..n).map(|_| rng.rand_complex(1.0)).collect()
    }

    /// The block product element by element: every element of `out` the
    /// sum over the column of `right` that multiplies its row of `left`.
    fn block_product_reference(
        left: &[Complex],
        out: &[Complex],
        right: &[Complex],
        inner: usize,
        cols: usize,
    ) -> Vec<Complex> {
        let mut want = out.to_vec();
        for (r, row_of_out) in want.chunks_exact_mut(cols).enumerate() {
            for (j, element) in row_of_out.iter_mut().enumerate() {
                for k in 0..inner {
                    let value = left[r * inner + k];
                    if value == Complex::ZERO {
                        continue;
                    }
                    *element += value * right[k * cols + j];
                }
            }
        }
        want
    }

    /// The kernel against the reference: rectangular blocks, exact zeros
    /// in `left` and values already in `out`.
    #[test]
    fn block_product_matches_the_reference() {
        let mut rng = SplitMix64::new(20261223);
        for (rows, inner, cols) in [(1, 1, 1), (1, 5, 3), (4, 1, 7), (3, 9, 2), (17, 23, 5)] {
            let left = random_vector(rows * inner, &mut rng);
            let left = left
                .iter()
                .map(|&value| {
                    if rng.next_f64() < 0.3 {
                        Complex::ZERO
                    } else {
                        value
                    }
                })
                .collect::<Vec<_>>();
            let right = random_vector(inner * cols, &mut rng);
            let mut out = random_vector(rows * cols, &mut rng);
            let want = block_product_reference(&left, &out, &right, inner, cols);
            block_product(&left, &mut out, &right, inner, cols);
            assert_eq!(out, want, "a block of {rows}x{inner}x{cols}");
        }
    }

    /// The products come on top of the values already in `out`.
    #[test]
    fn block_product_adds_to_the_values_already_in_out() {
        let left = [Complex::ONE, Complex::ZERO, Complex::ZERO, Complex::ONE];
        let right = [
            Complex::new(2.0, -1.0),
            Complex::new(0.5, 3.0),
            Complex::new(-4.0, 0.25),
            Complex::new(1.0, 1.0),
        ];
        let filled = Complex::new(7.0, -2.0);
        let mut out = vec![filled; 4];
        block_product(&left, &mut out, &right, 2, 2);
        let want = right
            .iter()
            .map(|&value| filled + value)
            .collect::<Vec<_>>();
        assert_eq!(out, want);
    }

    /// An exact zero of `left` is skipped, so the column of `right` it
    /// would multiply leaves no trace.
    #[test]
    fn block_product_skips_the_exact_zeros_of_left() {
        let left = [Complex::ONE, Complex::ZERO];
        let right = [
            Complex::new(2.0, 3.0),
            Complex::new(5.0, 7.0),
            Complex::new(f64::INFINITY, f64::INFINITY),
            Complex::new(f64::NEG_INFINITY, f64::INFINITY),
        ];
        let mut out = vec![Complex::ZERO; 2];
        block_product(&left, &mut out, &right, 2, 2);
        assert_eq!(out, vec![Complex::new(2.0, 3.0), Complex::new(5.0, 7.0)]);
    }

    /// A block without rows leaves `out` as it is.
    #[test]
    fn block_product_leaves_an_empty_block_untouched() {
        let left = [];
        let right = [Complex::ONE, Complex::I];
        let mut out = [];
        block_product(&left, &mut out, &right, 2, 1);
        assert!(out.is_empty());
    }

    /// A zero inner dimension is rejected.
    #[test]
    #[should_panic(expected = "block_product: inner and cols must be >= 1")]
    fn block_product_zero_inner_panics() {
        block_product(&[], &mut [Complex::ONE], &[Complex::ONE], 0, 1);
    }

    /// A zero column count is rejected.
    #[test]
    #[should_panic(expected = "block_product: inner and cols must be >= 1")]
    fn block_product_zero_cols_panics() {
        block_product(&[Complex::ONE], &mut [], &[], 1, 0);
    }

    /// A last row that misses elements is rejected.
    #[test]
    #[should_panic(expected = "block_product: out holds 3 elements, not rows of 2")]
    fn block_product_partial_row_panics() {
        block_product(
            &[Complex::ONE; 3],
            &mut [Complex::ZERO; 3],
            &[Complex::ONE; 4],
            2,
            2,
        );
    }

    /// A left factor that does not feed every row of `out` is rejected.
    #[test]
    #[should_panic(expected = "block_product: left holds 2 elements for 2 rows of 3")]
    fn block_product_left_length_mismatch_panics() {
        block_product(
            &[Complex::ONE; 2],
            &mut [Complex::ZERO; 4],
            &[Complex::ONE; 6],
            3,
            2,
        );
    }

    /// A right factor of another inner dimension is rejected.
    #[test]
    #[should_panic(expected = "block_product: right holds 4 elements, not 3 rows of 2")]
    fn block_product_right_length_mismatch_panics() {
        block_product(
            &[Complex::ONE; 6],
            &mut [Complex::ZERO; 4],
            &[Complex::ONE; 4],
            3,
            2,
        );
    }
}
