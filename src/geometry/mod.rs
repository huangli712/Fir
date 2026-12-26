//
// Project : Fir (西湖)
// File    : src/geometry/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : three-dimensional vectors: their products, their length and
//           the frames attached to a direction
//

mod cross;
mod dot;
mod frame;
mod norm;

pub use cross::{cross, cross_complex};
pub use dot::{dot, is_unit};
pub use frame::transverse;
pub use norm::norm;
