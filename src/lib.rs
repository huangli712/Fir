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
//! * sparse matrices in the compressed sparse row format (`sparse`)
//! * Gauss-Legendre rules, an RK4 integrator, bisection, linspace,
//!   stepped grids, the trapezoidal rule, a Lorentzian, a Gaussian,
//!   Boltzmann weights, the fermionic Matsubara frequency, Pade
//!   continued fractions and extrema (`math`)
//! * binomial coefficients, gcd and lcm, permutation signs and disjoint
//!   sets (`combinatorics`)
//! * C-style `%e` and `%g` number formatting (`format`)
//! * dot and cross products, lengths and transverse frames of
//!   three-dimensional vectors (`geometry`)
//! * atomic file writing and numeric table reading (`fs`)
//! * parallel loops over chunks, maps over indices and items, and
//!   round-robin shards (`parallel`)
//! * a TOML-subset parser with typed accessors (`toml`)
//! * closeness comparisons and temporary-path guards for tests (`testing`)
//! * benchmark environment information (`sys`)
//!

#![deny(unsafe_code)]

/// Integer combinatorics: binomial coefficients, gcd and lcm, permutation
/// signs and disjoint sets.
pub mod combinatorics;

/// Complex-number arithmetic.
pub mod complex;

/// C-style `%e` and `%g` number formatting.
pub mod format;

/// Atomic file writing and numeric table reading.
pub mod fs;

/// Dot and cross products, lengths and transverse frames of
/// three-dimensional vectors.
pub mod geometry;

/// Dense complex and real linear algebra with pseudo-random matrices and
/// vectors.
pub mod linalg;

/// Small numerical tools: Gauss-Legendre rules, an RK4 integrator, bisection,
/// linspace, stepped grids, the trapezoidal rule, a Lorentzian, a Gaussian,
/// Boltzmann weights, the fermionic Matsubara frequency, Pade continued
/// fractions and extrema.
pub mod math;

/// Parallel loops over chunks and round-robin shards.
pub mod parallel;

/// Deterministic pseudo-random generators and seed derivation.
pub mod rng;

/// Sparse matrices in the compressed sparse row format.
pub mod sparse;

/// Benchmark environment information.
pub mod sys;

/// Closeness comparisons and temporary-path guards for tests.
pub mod testing;

/// A TOML-subset parser with typed accessors.
pub mod toml;
