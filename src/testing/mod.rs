//
// Project : Fir (西湖)
// File    : src/testing/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : closeness assertions and temporary-path guards for tests
//

mod close;
mod temp;

pub use temp::{TempDir, TempFile};

pub use close::{assert_close, assert_close_slices};
pub use close::{assert_close_complex, assert_close_complex_slices};
pub use close::{is_close, is_close_complex};
