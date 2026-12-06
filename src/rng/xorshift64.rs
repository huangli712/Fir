//
// Project : Fir (西湖)
// File    : src/rng/xorshift64.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the xorshift64 generator
//

use crate::rng::traits::Rng;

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

#[cfg(test)]
mod tests {
    use super::*;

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
            let mut rng = Xorshift64::new(seed);
            let got: Vec<u64> = (0..8).map(|_| rng.next_u64()).collect();
            assert_eq!(got, expected, "seed {seed:#x}");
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
            let mut rng = Xorshift64::new(seed);
            let got: Vec<u64> = (0..6).map(|_| rng.next_f64().to_bits()).collect();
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
}
