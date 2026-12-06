//
// Project : Fir (西湖)
// File    : src/rng/lcg.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the linear congruential generator
//

use crate::rng::Rng;

/// The 64-bit linear congruential generator of nQIST and Feynman, with one
/// `u64` of state.
pub struct Lcg(u64);

impl Lcg {
    /// Start from the seed `seed`.
    pub fn new(seed: u64) -> Lcg {
        Lcg(seed)
    }
}

impl Rng for Lcg {
    /// One step of the generator: advances the state and returns it.
    fn next_u64(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::complex::Complex;

    /// The golden `next_f64` patterns of `Lcg`, shared by two tests.
    fn lcg_next_f64_table() -> [(u64, [u64; 8]); 2] {
        [
            (
                0x1,
                [
                    0x3fdb15dbeb10ff40,
                    0x3fe04d10d670c943,
                    0x3fe4bf5c332412f5,
                    0x3fd880d5734464d4,
                    0x3fe9744ed6971035,
                    0x3fe004303cdc460e,
                    0x3fe1b9d6a69df4a9,
                    0x3fb0bf51ed74c7a0,
                ],
            ),
            (
                0x2a,
                [
                    0x3fe22ef15db0fdcb,
                    0x3fccdbfc52e32678,
                    0x3fda6bf1697a22ce,
                    0x3fe42c3887f0be79,
                    0x3fe5c3c55591a1c8,
                    0x3f9adbc066a9ec20,
                    0x3f964876ca392c40,
                    0x3fc383a596bb9d34,
                ],
            ),
        ]
    }

    /// `Lcg`: the first eight raw outputs for four seeds.
    #[test]
    fn lcg_golden() {
        let table: [(u64, [u64; 8]); 4] = [
            (
                0x1,
                [
                    0x6c576fac43fd007c,
                    0x826886b3864a1b1b,
                    0xa5fae1992097aa0e,
                    0x620355cd119357c5,
                    0xcba276b4b881a9f0,
                    0x802181e6e230707f,
                    0x8dceb534efa548a2,
                    0x10bf51ed74c7a3c9,
                ],
            ),
            (
                0x2a,
                [
                    0x91778aed87ee5eb1,
                    0x39b7f8a5c64cf56c,
                    0x69afc5a5e88b394b,
                    0xa161c43f85f3c87e,
                    0xae1e2aac8d0e4175,
                    0x06b6f019aa7b0de0,
                    0x05921db28e4b11af,
                    0x27074b2d773a6e12,
                ],
            ),
            (
                0x3039,
                [
                    0x1c0d57f10c894254,
                    0x43f04a6ece53d613,
                    0xe2b8410510668fa6,
                    0xd5f2e30a9e501b7d,
                    0x535c8ea8a4e05948,
                    0x8f7b1bac9609eaf7,
                    0xcb3af636587957ba,
                    0x6438f14dfe833301,
                ],
            ),
            (
                0x9e3779b97f4a7c15,
                [
                    0x2ceaee21bf46bc00,
                    0xaa80754d1a1a8d4f,
                    0xb3c4904a6d278932,
                    0xbc69cf4276846d19,
                    0x377b2fd56a5b15b4,
                    0x64d815deeaf29df3,
                    0xf66e100db2d7d206,
                    0x1069e6a57e06665d,
                ],
            ),
        ];
        for (seed, expected) in table {
            let mut rng = Lcg::new(seed);
            let got: Vec<u64> = (0..8).map(|_| rng.next_u64()).collect();
            assert_eq!(got, expected, "seed {seed:#x}");
        }
    }

    /// `Lcg`: the `to_bits` patterns of the first eight `next_f64` values
    /// for two seeds.
    #[test]
    fn lcg_next_f64_golden() {
        for (seed, expected) in lcg_next_f64_table() {
            let mut rng = Lcg::new(seed);
            let got: Vec<u64> = (0..8).map(|_| rng.next_f64().to_bits()).collect();
            assert_eq!(got, expected, "seed {seed:#x}");
        }
    }

    /// `Lcg`: the interleaved `to_bits` patterns of the first four
    /// `rand_complex(2.0)` draws (the Feynman helper `random`) for three
    /// seeds.
    #[test]
    fn lcg_rand_complex_golden() {
        let table: [(u64, [u64; 8]); 3] = [
            (
                0x2a,
                [
                    0x3fc1778aed87ee58,
                    0xbfe19201d68e6cc4,
                    0xbfc6503a5a1774c8,
                    0x3fd0b0e21fc2f9e4,
                    0x3fd70f1556468720,
                    0xbfee5243f995613e,
                    0xbfee9b78935c6d3c,
                    0xbfe63e2d34a23166,
                ],
            ),
            (
                0x5,
                [
                    0x3fe367d0185d94be,
                    0xbfe70645b11cddcc,
                    0x3fe48321dd3a4b12,
                    0xbfd863df525250d8,
                    0xbfbd51c3c3dc25f0,
                    0xbfded539ac6c28d4,
                    0xbfb7f1877120f900,
                    0x3fe9cdaeda957326,
                ],
            ),
            (
                0x9e3779b97f4a7c15,
                [
                    0xbfe4c54477902e52,
                    0x3fd5403aa68d0d44,
                    0x3fd9e248253693c4,
                    0x3fde34e7a13b4234,
                    0xbfe221340aa5693c,
                    0xbfcb27ea21150d68,
                    0x3fed9b84036cb5f4,
                    0xbfebe58656a07e68,
                ],
            ),
        ];
        for (seed, expected) in table {
            let mut rng = Lcg::new(seed);
            let got: Vec<u64> = (0..4)
                .flat_map(|_| {
                    let z = rng.rand_complex(2.0);
                    [z.re.to_bits(), z.im.to_bits()]
                })
                .collect();
            assert_eq!(got, expected, "seed {seed:#x}");
        }
    }

    /// `Lcg`: the first twelve `random_index(7)` values (the Feynman
    /// helper) for two seeds.
    #[test]
    fn lcg_random_usize_golden() {
        let table: [(u64, [usize; 12]); 2] = [
            (0x5, [0, 4, 4, 1, 5, 5, 3, 5, 5, 2, 1, 4]),
            (0x2a, [1, 2, 0, 2, 0, 5, 5, 6, 3, 6, 6, 2]),
        ];
        for (seed, expected) in table {
            let mut rng = Lcg::new(seed);
            let got: Vec<usize> = (0..12).map(|_| rng.random_index(7)).collect();
            assert_eq!(got, expected, "seed {seed:#x}");
        }
    }

    /// The nQIST convention: a complex draw of `Lcg` is two `next_f64`
    /// draws, the real part first.
    #[test]
    fn next_f64_matches_the_golden_table() {
        for (seed, expected) in lcg_next_f64_table() {
            let mut rng = Lcg::new(seed);
            let got: Vec<u64> = (0..4)
                .flat_map(|_| {
                    let z = Complex::new(rng.next_f64(), rng.next_f64());
                    [z.re.to_bits(), z.im.to_bits()]
                })
                .collect();
            assert_eq!(got, expected, "seed {seed:#x}");
        }
    }
}
