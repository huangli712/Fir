//
// Project : Fir (西湖)
// File    : src/lib.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : crate root: the crate documentation and the module tree
//

//!
//! Fir
//!
//! `Fir` is a Rust crate of physics-agnostic utilities for scientific
//! computing. It collects the tools that several scientific computing
//! projects share, without any physics-specific code, including:
//!
//! * complex-number arithmetic (`complex`)
//! * deterministic pseudo-random generators and seed derivation (`rng`)
//! * dense complex and real linear algebra with pseudo-random
//!   matrices and vectors (`linalg`)
//! * Gauss-Legendre rules, an RK4 integrator, bisection, linspace,
//!   stepped grids, the trapezoidal rule, a Lorentzian, a Gaussian,
//!   Boltzmann weights and extrema (`math`)
//! * binomial coefficients, gcd and lcm, permutation signs and disjoint
//!   sets (`combinatorics`)
//! * C-style `%e` and `%g` number formatting (`format`)
//! * atomic file writing (`fs`)
//! * a TOML-subset parser with typed accessors (`toml`)
//! * closeness comparisons and temporary-path guards for tests (`testing`)
//! * benchmark environment information (`sys`)
//!

#![forbid(unsafe_code)]

/// Integer combinatorics: binomial coefficients, gcd and lcm, permutation
/// signs and disjoint sets.
pub mod combinatorics;

/// Complex-number arithmetic.
pub mod complex;

/// C-style `%e` and `%g` number formatting.
pub mod format;

/// Atomic file writing.
pub mod fs;

/// Dense complex and real linear algebra with pseudo-random matrices and
/// vectors.
pub mod linalg;

/// Small numerical tools: Gauss-Legendre rules, an RK4 integrator, bisection,
/// linspace, stepped grids, the trapezoidal rule, a Lorentzian, a Gaussian,
/// Boltzmann weights and extrema.
pub mod math;

/// Deterministic pseudo-random generators and seed derivation.
pub mod rng;

/// Benchmark environment information.
pub mod sys;

/// Closeness comparisons and temporary-path guards for tests.
pub mod testing;

/// A TOML-subset parser with typed accessors.
pub mod toml;
