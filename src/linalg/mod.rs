//
// Project : Fir (西湖)
// File    : src/linalg/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : dense complex and real linear algebra
//

mod eigh;
mod lu;
mod mat;
mod slice;

pub use mat::{Adjoint, DenseMat, MatrixRef};

pub use eigh::{eigh, eigh_symmetric};
pub use lu::{lu_factor, lu_factor_into, lu_factor_real};
pub use lu::{lu_solve, lu_solve_mat, lu_solve_mat_into, lu_solve_real};
pub use lu::{mat_inv, mat_inv_real};
pub use mat::{axpy_c, axpy_c_flat, scale_c};
pub use slice::{max_abs, max_abs_diff, max_abs_diff_f64, max_abs_f64};
pub use slice::{slice_dotc, slice_incr_by, slice_incr_scaled, slice_normsq, slice_smul};
