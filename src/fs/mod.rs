//
// Project : Fir (西湖)
// File    : src/fs/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : atomic file writing
//

mod atomic;

pub use atomic::{atomic_write, atomic_write_text};
