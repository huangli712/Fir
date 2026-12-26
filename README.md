# Fir

`Fir` is a Rust crate of physics-agnostic utilities for scientific computing:
complex numbers, pseudo-random generators, dense and sparse linear algebra,
small numerical tools, integer combinatorics, C-style number formatting,
three-dimensional vector geometry,
atomic file writing and numeric table reading, parallel loops, a TOML-subset
parser, test helpers and benchmark environment information. It depends on the
standard library only; only the `parallel` module uses threads.

## Layout

- `combinatorics`: integer combinatorics: binomial coefficients, gcd and lcm, permutation signs, disjoint sets.
- `complex`: complex-number arithmetic.
- `format`: C-style `%e` and `%g` number formatting.
- `fs`: atomic file writing and numeric table reading.
- `geometry`: dot and cross products, lengths and transverse frames of three-dimensional vectors.
- `linalg`: dense complex and real linear algebra with pseudo-random matrices and vectors.
- `math`: small numerical tools: Gauss-Legendre rules, an RK4 integrator, bisection, linspace, stepped grids, the trapezoidal rule, a Lorentzian, a Gaussian, Boltzmann weights, the fermionic Matsubara frequency, Pade continued fractions and extrema.
- `parallel`: parallel loops over chunks, maps over indices and items, and round-robin shards.
- `rng`: deterministic pseudo-random generators and seed derivation.
- `sparse`: sparse matrices in the compressed sparse row format.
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
