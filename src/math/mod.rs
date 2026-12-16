//
// Project : Fir (西湖)
// File    : src/math/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : small numerical tools
//

mod bisect;
mod boltzmann;
mod grid;
mod integrator;
mod legendre;
mod linspace;
mod lorentzian;
mod maxabs;
mod minmax;
mod nanmax;
mod quadrature;
mod trapezoid;

pub use integrator::RungeKutta4;

pub use bisect::bisect;
pub use boltzmann::boltzmann_weights;
pub use grid::{grid, stepped_grid};
pub use legendre::legendre;
pub use linspace::linspace;
pub use lorentzian::lorentzian;
pub use maxabs::{max_abs, max_abs_diff, max_abs_diff_real, max_abs_real};
pub use minmax::{argmax, argmin};
pub use nanmax::nan_max;
pub use quadrature::{gauss_legendre, gauss_legendre_on};
pub use trapezoid::trapezoid;
