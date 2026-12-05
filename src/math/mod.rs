//
// Project : Fir (西湖)
// File    : src/math/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : small numerical tools
//

mod bisect;
mod gauss_legendre;
mod linspace;
mod minmax;
mod rk4;

pub use rk4::Rk4;

pub use bisect::bisect;
pub use gauss_legendre::{gauss_legendre, legendre};
pub use linspace::linspace;
pub use minmax::{argmax, argmin, nan_max};
