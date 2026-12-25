//
// Project : Fir (西湖)
// File    : src/geometry/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : three-dimensional vectors: their products, their length and
//           the frames attached to a direction
//

mod frame;
mod vector;

pub use frame::transverse;
pub use vector::{cross, cross_complex, dot, is_unit, norm};
