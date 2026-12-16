//
// Project : Fir (西湖)
// File    : src/testing/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : closeness assertions and temporary-path guards for tests
//

mod closeness;
mod dir;
mod file;

pub use dir::TempDir;
pub use file::TempFile;

pub use closeness::{assert_close, assert_close_slices};
pub use closeness::{assert_close_complex, assert_close_complex_slices};
pub use closeness::{is_close, is_close_complex};
