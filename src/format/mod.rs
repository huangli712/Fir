//
// Project : Fir (西湖)
// File    : src/format/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : C-style number formatting
//

mod general;
mod scientific;

pub use general::{fmt_g, fmt_g6, fmt_g17};
pub use scientific::{fmt_e, fmt_e17};
