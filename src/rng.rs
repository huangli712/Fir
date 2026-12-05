//
// Project : Fir (西湖)
// File    : src/rng.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : deterministic pseudo-random generators
//

//!
//! Deterministic pseudo-random generators.
//!

use std::f64::consts::PI;

use crate::complex::Complex;

/// The common interface of the deterministic pseudo-random generators.
///
/// The generators are deterministic: a seed fixes the whole stream, and
/// the streams are those of the three source projects, so that a ported
/// test draws the same values as before.
pub trait Rng {
    /// Advance the generator and return the next raw `u64`.
    fn next_u64(&mut self) -> u64;

    /// Uniform `f64` in `[0, 1)` carrying 53 random bits.
    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Standard normal `f64` (Box-Muller transform).
    fn randn(&mut self) -> f64 {
        let u1 = self.next_f64().max(1e-300);
        let u2 = self.next_f64();
        (-2.0 * u1.ln()).sqrt() * (2.0 * PI * u2).cos()
    }

    /// Uniform index in `0..n`: the top 31 bits of the next `u64`, taken
    /// modulo `n` (faithful to the Feynman helper). The distribution is
    /// exact when `n` divides `2^31`; otherwise the lower residues are
    /// slightly more likely (the modulo bias).
    ///
    /// `n` is the number of the admissible values.
    ///
    /// # Panics
    ///
    /// Panics when `n` is zero.
    fn random_usize(&mut self, n: usize) -> usize {
        assert!(n > 0, "random_usize: n must be positive");
        (self.next_u64() >> 33) as usize % n
    }

    /// Uniform complex number in the square `[-scale/2, scale/2)^2`; the
    /// real part is drawn first.
    ///
    /// `scale` is the width of the square.
    fn rand_complex(&mut self, scale: f64) -> Complex {
        let re = (self.next_f64() - 0.5) * scale;
        let im = (self.next_f64() - 0.5) * scale;
        Complex::new(re, im)
    }
}

/// The splitmix64 generator of KadanoffBaym, with one `u64` of state.
pub struct SplitMix64(u64);

impl SplitMix64 {
    /// Start from the seed `seed`.
    pub fn new(seed: u64) -> SplitMix64 {
        SplitMix64(seed)
    }
}

impl Rng for SplitMix64 {
    /// One step of the splitmix64 generator: advances the state and
    /// returns the next `u64`.
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
}

/// The xorshift64 generator of RustED, with one `u64` of state.
pub struct Xorshift64(u64);

impl Xorshift64 {
    /// Start from the seed `seed`.
    ///
    /// # Panics
    ///
    /// Panics when `seed` is zero: the zero state is a fixed point of the
    /// xorshift.
    pub fn new(seed: u64) -> Xorshift64 {
        assert!(seed != 0, "Xorshift64::new: the seed must be non-zero");
        Xorshift64(seed)
    }
}

impl Rng for Xorshift64 {
    /// One step of the xorshift64 generator: advances the state and
    /// returns it.
    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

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

    /// The first `n` raw outputs of the generator built by `make`.
    fn raw<R: Rng>(n: usize, make: impl FnOnce() -> R) -> Vec<u64> {
        let mut rng = make();
        (0..n).map(|_| rng.next_u64()).collect()
    }

    /// The `to_bits` patterns of the first `n` values that `draw` takes from
    /// the generator built by `make`.
    fn bits<R: Rng>(n: usize, make: impl FnOnce() -> R, draw: impl Fn(&mut R) -> f64) -> Vec<u64> {
        let mut rng = make();
        (0..n).map(|_| draw(&mut rng).to_bits()).collect()
    }

    /// The interleaved `to_bits` patterns of the real and the imaginary
    /// parts of the first `n` draws of `rand_complex(scale)` from the
    /// generator built by `make`.
    fn complex_bits<R: Rng>(n: usize, make: impl FnOnce() -> R, scale: f64) -> Vec<u64> {
        let mut rng = make();
        (0..n)
            .flat_map(|_| {
                let z = rng.rand_complex(scale);
                [z.re.to_bits(), z.im.to_bits()]
            })
            .collect()
    }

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

    /// The step agrees with an independent implementation: the first
    /// four outputs for the state 0.
    #[test]
    fn splitmix64_reference_sequence() {
        let mut s = SplitMix64::new(0);
        let got: Vec<u64> = (0..4).map(|_| s.next_u64()).collect();
        assert_eq!(
            got,
            [
                0xE220_A839_7B1D_CDAF,
                0x6E78_9E6A_A1B9_65F4,
                0x06C4_5D18_8009_454F,
                0xF88B_B8A8_724C_81EC
            ]
        );
        // the state advanced by the golden gamma once per call
        assert_eq!(s.0, 0u64.wrapping_add(0x9E3779B97F4A7C15).wrapping_mul(4));
    }

    /// The normal stream has zero mean and unit variance.
    #[test]
    fn randn_moments() {
        let mut s = SplitMix64::new(0x9E3779B97F4A7C15);
        let xs: Vec<f64> = (0..20_000).map(|_| s.randn()).collect();
        assert!(xs.iter().all(|x| x.is_finite()));
        let n = xs.len() as f64;
        let mean = xs.iter().sum::<f64>() / n;
        let var = xs.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / n;
        assert!(mean.abs() < 0.05, "mean {mean}");
        assert!((var - 1.0).abs() < 0.05, "variance {var}");
    }

    /// The unit stream stays in `[0, 1)` and is centered at one half.
    #[test]
    fn rand_unit_range_and_mean() {
        let mut s = SplitMix64::new(12345);
        let xs: Vec<f64> = (0..10_000).map(|_| s.next_f64()).collect();
        assert!(xs.iter().all(|&x| (0.0..1.0).contains(&x)));
        let mean = xs.iter().sum::<f64>() / xs.len() as f64;
        assert!((mean - 0.5).abs() < 0.02, "mean {mean}");
    }

    /// Both parts fill `[-scale/2, scale/2)` and are drawn from
    /// independent draws (the defect to catch is a stream with equal
    /// real and imaginary parts).
    #[test]
    fn rand_c64_scaled_range_and_independent_parts() {
        let mut s = SplitMix64::new(7);
        let xs: Vec<Complex> = (0..5000).map(|_| s.rand_complex(2.0)).collect();
        assert!(
            xs.iter()
                .all(|z| (-1.0..1.0).contains(&z.re) && (-1.0..1.0).contains(&z.im))
        );
        assert!(xs.iter().all(|z| z.re != z.im));
        let (mut re, mut im) = (0.0, 0.0);
        for z in &xs {
            re += z.re;
            im += z.im;
        }
        let n = xs.len() as f64;
        assert!(
            (re / n).abs() < 0.05 && (im / n).abs() < 0.05,
            "means {re} {im}"
        );
    }

    /// The complex draws are the sequence of the unit draws: six
    /// `rand_complex(2.0)` draws of one generator equal six manual
    /// `(u - 0.5) * 2.0` pairs built from `next_f64` of a second generator
    /// with the same seed, and the two generators are then in the same
    /// state.
    #[test]
    fn rand_block_is_the_sequence_of_draws() {
        let (mut a, mut b) = (SplitMix64::new(11), SplitMix64::new(11));
        let block: Vec<Complex> = (0..6).map(|_| a.rand_complex(2.0)).collect();
        let single: Vec<Complex> = (0..6)
            .map(|_| {
                let re = (b.next_f64() - 0.5) * 2.0;
                let im = (b.next_f64() - 0.5) * 2.0;
                Complex::new(re, im)
            })
            .collect();
        assert_eq!(block.len(), 6);
        assert!(block.iter().zip(&single).all(|(x, y)| x == y));
        assert_eq!(a.next_u64(), b.next_u64());
    }

    /// `SplitMix64`: the first eight raw outputs for four seeds.
    #[test]
    fn splitmix64_golden() {
        let table: [(u64, [u64; 8]); 4] = [
            (
                0x0000000000000000,
                [
                    0xe220a8397b1dcdaf,
                    0x6e789e6aa1b965f4,
                    0x06c45d188009454f,
                    0xf88bb8a8724c81ec,
                    0x1b39896a51a8749b,
                    0x53cb9f0c747ea2ea,
                    0x2c829abe1f4532e1,
                    0xc584133ac916ab3c,
                ],
            ),
            (
                0x0000000000000001,
                [
                    0x910a2dec89025cc1,
                    0xbeeb8da1658eec67,
                    0xf893a2eefb32555e,
                    0x71c18690ee42c90b,
                    0x71bb54d8d101b5b9,
                    0xc34d0bff90150280,
                    0xe099ec6cd7363ca5,
                    0x85e7bb0f12278575,
                ],
            ),
            (
                0x0000000000003039,
                [
                    0x22118258a9d111a0,
                    0x346edce5f713f8ed,
                    0x1e9a57bc80e6721d,
                    0x2d160e7e5c3f42ca,
                    0x81c2e6dc980d78eb,
                    0x5647e55ad933f62e,
                    0x1f6622b40cb38e42,
                    0x6e7411b06820371c,
                ],
            ),
            (
                0x9e3779b97f4a7c15,
                [
                    0x6e789e6aa1b965f4,
                    0x06c45d188009454f,
                    0xf88bb8a8724c81ec,
                    0x1b39896a51a8749b,
                    0x53cb9f0c747ea2ea,
                    0x2c829abe1f4532e1,
                    0xc584133ac916ab3c,
                    0x3ee5789041c98ac3,
                ],
            ),
        ];
        for (seed, expected) in table {
            assert_eq!(raw(8, || SplitMix64::new(seed)), expected, "seed {seed:#x}");
        }
    }

    /// `SplitMix64`: the `to_bits` patterns of the first six `next_f64`
    /// values for three seeds.
    #[test]
    fn splitmix64_next_f64_golden() {
        let table: [(u64, [u64; 6]); 3] = [
            (
                0x0,
                [
                    0x3fec4415072f63b9,
                    0x3fdb9e279aa86e58,
                    0x3f9b117462002500,
                    0x3fef1177150e4990,
                    0x3fbb39896a51a870,
                    0x3fd4f2e7c31d1fa8,
                ],
            ),
            (
                0x3039,
                [
                    0x3fc108c12c54e888,
                    0x3fca376e72fb89fc,
                    0x3fbe9a57bc80e670,
                    0x3fc68b073f2e1fa0,
                    0x3fe0385cdb9301af,
                    0x3fd591f956b64cfc,
                ],
            ),
            (
                0x9e3779b97f4a7c15,
                [
                    0x3fdb9e279aa86e58,
                    0x3f9b117462002500,
                    0x3fef1177150e4990,
                    0x3fbb39896a51a870,
                    0x3fd4f2e7c31d1fa8,
                    0x3fc6414d5f0fa298,
                ],
            ),
        ];
        for (seed, expected) in table {
            let got = bits(6, || SplitMix64::new(seed), Rng::next_f64);
            assert_eq!(got, expected, "seed {seed:#x}");
        }
    }

    /// `SplitMix64`: the `to_bits` patterns of the first six `randn`
    /// values for two seeds.
    #[test]
    fn splitmix64_randn_golden() {
        let table: [(u64, [u64; 6]); 2] = [
            (
                0x0,
                [
                    0xbfdcf9fb99cfab92,
                    0x40053470d1ebc1f5,
                    0xbfefa2a51dfe785d,
                    0x3fd0285969ebe6b7,
                    0x3ff99992ecac5d52,
                    0x3fb81fae2d6ddccb,
                ],
            ),
            (
                0x9e3779b97f4a7c15,
                [
                    0x3ff47548823b8b06,
                    0x3fc86cecad299cff,
                    0x3fe603b8eb7ea964,
                    0x3f93f975dfaf1350,
                    0xbfcff035fc5ff126,
                    0xbfe761a57b837886,
                ],
            ),
        ];
        for (seed, expected) in table {
            let got = bits(6, || SplitMix64::new(seed), Rng::randn);
            assert_eq!(got, expected, "seed {seed:#x}");
        }
    }

    /// `SplitMix64`: the interleaved `to_bits` patterns of the first four
    /// `rand_complex(2.0)` draws for two seeds.
    #[test]
    fn splitmix64_rand_complex_golden() {
        let table: [(u64, [u64; 8]); 2] = [
            (
                0x7,
                [
                    0xbfcc341e1ba6cdf8,
                    0xbfeeecf0ca02f0e8,
                    0x3fe9a610202eac4a,
                    0x3fc53aeb70673e28,
                    0xbfb85989332bc3c0,
                    0xbfe009505e4d1056,
                    0xbfb06876bd987a60,
                    0xbfd60194d7617ea4,
                ],
            ),
            (
                0xb,
                [
                    0xbfd7854dc16e3fe8,
                    0xbfde6ad196c2ca78,
                    0x3fd1ab5f18374d88,
                    0x3f82e6299272e680,
                    0xbfe56d7c3962beea,
                    0x3fba9793c2f560b0,
                    0xbfe9912bb7eb43da,
                    0x3fe1eb39d05aeea4,
                ],
            ),
        ];
        for (seed, expected) in table {
            let got = complex_bits(4, || SplitMix64::new(seed), 2.0);
            assert_eq!(got, expected, "seed {seed:#x}");
        }
    }

    /// `Xorshift64`: the first eight raw outputs for four seeds.
    #[test]
    fn xorshift64_golden() {
        let table: [(u64, [u64; 8]); 4] = [
            (
                0x1,
                [
                    0x0000000040822041,
                    0x100041060c011441,
                    0x9b1e842f6e862629,
                    0xf554f503555d8025,
                    0x860c1fb090599265,
                    0xf6b05302e5531801,
                    0xa2460108ebbd9e71,
                    0xc62c9fc114d9590d,
                ],
            ),
            (
                0x3039,
                [
                    0x00000c163a391e19,
                    0x9c0eb9542f03ca65,
                    0xa228090ad781f4b1,
                    0x20f578d6eaf5fb18,
                    0x7b76f0b8e8e1d6ee,
                    0xf8d4194f461e6ec3,
                    0x6fd52fcc976d82de,
                    0x030e2eab39ce2e5b,
                ],
            ),
            (
                0x9e3779b97f4a7c15,
                [
                    0xdc1b77ae0bf34dad,
                    0x64f0eeb9026e6076,
                    0x7b07ce91e5906136,
                    0x305f050c368dcc74,
                    0x2ceb16e0a1c54aec,
                    0x97101dce4e7bfb79,
                    0x9ad2e144d6e8f2cf,
                    0xd9aa792e1af470ea,
                ],
            ),
            (
                0x2545f4914f6cdd1d,
                [
                    0x7f6c280beaa8e3e7,
                    0xe47119871cf9abe0,
                    0x35174a4158b8a0b7,
                    0x62ce1ffad85b1c36,
                    0xec83972c97b6678e,
                    0x0cf91633be7328c1,
                    0x101f5e859d7dded0,
                    0x1fd897255030916d,
                ],
            ),
        ];
        for (seed, expected) in table {
            assert_eq!(raw(8, || Xorshift64::new(seed)), expected, "seed {seed:#x}");
        }
    }

    /// `Xorshift64`: the `to_bits` patterns of the first six `next_f64`
    /// values for two seeds.
    #[test]
    fn xorshift64_next_f64_golden() {
        let table: [(u64, [u64; 6]); 2] = [
            (
                0x1,
                [
                    0x3dd0208800000000,
                    0x3fb00041060c0110,
                    0x3fe363d085edd0c4,
                    0x3feeaa9ea06aabb0,
                    0x3fe0c183f6120b32,
                    0x3feed60a605caa63,
                ],
            ),
            (
                0x9e3779b97f4a7c15,
                [
                    0x3feb836ef5c17e69,
                    0x3fd93c3bae409b98,
                    0x3fdec1f3a4796418,
                    0x3fc82f82861b46e4,
                    0x3fc6758b7050e2a4,
                    0x3fe2e203b9c9cf7f,
                ],
            ),
        ];
        for (seed, expected) in table {
            let got = bits(6, || Xorshift64::new(seed), Rng::next_f64);
            assert_eq!(got, expected, "seed {seed:#x}");
        }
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
            assert_eq!(raw(8, || Lcg::new(seed)), expected, "seed {seed:#x}");
        }
    }

    /// `Lcg`: the `to_bits` patterns of the first eight `next_f64` values
    /// for two seeds.
    #[test]
    fn lcg_next_f64_golden() {
        for (seed, expected) in lcg_next_f64_table() {
            let got = bits(8, || Lcg::new(seed), Rng::next_f64);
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
            let got = complex_bits(4, || Lcg::new(seed), 2.0);
            assert_eq!(got, expected, "seed {seed:#x}");
        }
    }

    /// `Lcg`: the first twelve `random_usize(7)` values (the Feynman
    /// helper) for two seeds.
    #[test]
    fn lcg_random_usize_golden() {
        let table: [(u64, [usize; 12]); 2] = [
            (0x5, [0, 4, 4, 1, 5, 5, 3, 5, 5, 2, 1, 4]),
            (0x2a, [1, 2, 0, 2, 0, 5, 5, 6, 3, 6, 6, 2]),
        ];
        for (seed, expected) in table {
            let mut rng = Lcg::new(seed);
            let got: Vec<usize> = (0..12).map(|_| rng.random_usize(7)).collect();
            assert_eq!(got, expected, "seed {seed:#x}");
        }
    }

    /// The nQIST convention: a complex draw of `Lcg` is two `next_f64`
    /// draws, the real part first.
    #[test]
    fn nqist_lcg_next_is_two_f64_draws() {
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

    /// A zero seed is rejected: the zero state is a fixed point of the
    /// xorshift.
    #[test]
    #[should_panic(expected = "Xorshift64::new: the seed must be non-zero")]
    fn xorshift64_rejects_zero_seed() {
        let _ = Xorshift64::new(0);
    }

    /// A zero range is rejected.
    #[test]
    #[should_panic(expected = "random_usize: n must be positive")]
    fn random_usize_rejects_zero() {
        let mut rng = Lcg::new(1);
        let _ = rng.random_usize(0);
    }
}
