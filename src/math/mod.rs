//
// Project : Fir (西湖)
// File    : src/math/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : small numerical tools
//

mod bisect;
mod boltzmann;
mod gaussian;
mod grid;
mod integrator;
mod legendre;
mod linspace;
mod lorentzian;
mod matsubara;
mod maxabs;
mod minmax;
mod nanmax;
mod pade;
mod quadrature;
mod trapezoid;

pub use integrator::RungeKutta4;

pub use bisect::bisect;
pub use boltzmann::boltzmann_weights;
pub use gaussian::gaussian;
pub use grid::{grid, stepped_grid};
pub use legendre::legendre;
pub use linspace::linspace;
pub use lorentzian::lorentzian;
pub use matsubara::iomega;
pub use maxabs::{max_abs, max_abs_diff, max_abs_diff_real};
pub use maxabs::{max_abs_diff_rel, max_abs_real};
pub use minmax::{argmax, argmin};
pub use nanmax::nan_max;
pub use pade::{pade_coefficients, pade_evaluate};
pub use quadrature::{gauss_legendre, gauss_legendre_on};
pub use trapezoid::trapezoid;
