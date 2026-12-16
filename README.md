# Fir

`Fir` is a Rust crate of physics-agnostic utilities for scientific computing:
complex numbers, pseudo-random generators, dense linear algebra, small numerical
tools, integer combinatorics, C-style number formatting, atomic file writing, a
TOML-subset parser, test helpers and benchmark environment information. It
depends on the standard library only and uses no threads.

## Layout

- `combinatorics`: integer combinatorics: binomial coefficients, gcd and lcm, permutation signs, disjoint sets.
- `complex`: complex-number arithmetic.
- `format`: C-style `%e` and `%g` number formatting.
- `fs`: atomic file writing.
- `linalg`: dense complex and real linear algebra with pseudo-random matrices and vectors.
- `math`: small numerical tools: Gauss-Legendre rules, an RK4 integrator, bisection, linspace, stepped grids, the trapezoidal rule, a Lorentzian, a Gaussian, Boltzmann weights and extrema.
- `rng`: deterministic pseudo-random generators and seed derivation.
- `sys`: benchmark environment information.
- `testing`: closeness comparisons and temporary-path guards for tests.
- `toml`: a TOML-subset parser with typed accessors.

## Build and test

```
cargo build
cargo test
cargo test --release
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
```

## License

GPL-3.0-or-later.
