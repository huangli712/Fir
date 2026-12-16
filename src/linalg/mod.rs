//
// Project : Fir (西湖)
// File    : src/linalg/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : dense complex and real linear algebra
//

mod eigh;
mod inv;
mod lu;
mod mat;
mod random;
mod slice;
mod view;

pub use mat::{Adjoint, DenseMat};
pub use view::MatrixRef;

pub use eigh::{eigh, eigh_symmetric};
pub use inv::{mat_inv, mat_inv_real};
pub use lu::{lu_factor, lu_factor_into, lu_factor_real};
pub use lu::{lu_solve, lu_solve_mat, lu_solve_mat_into, lu_solve_real};
pub use mat::{axpy_c, axpy_c_flat, scale_c};
pub use random::{random_hermitian, random_unit};
pub use slice::slice_scale;
pub use slice::{slice_dotc, slice_incr_by, slice_incr_scaled};
pub use slice::{slice_norm, slice_norm_sqr, slice_normalize};
