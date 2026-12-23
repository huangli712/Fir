//
// Project : Fir (西湖)
// File    : src/testing/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : closeness comparisons and temporary-path guards for tests
//

mod closeness;
mod dir;
mod file;
mod matrix;

pub use dir::TempDir;
pub use file::TempFile;

pub use closeness::{assert_close, assert_close_slices};
pub use closeness::{assert_close_complex, assert_close_complex_slices};
pub use closeness::{is_close, is_close_complex};
pub use closeness::{is_close_complex_slices, is_close_slices};
pub use matrix::{assert_close_mat, is_close_mat};
