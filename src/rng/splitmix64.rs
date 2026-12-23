//
// Project : Fir (西湖)
// File    : src/rng/splitmix64.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the splitmix64 generator
//

use crate::rng::Rng;

/// The splitmix64 generator, with one `u64` of state.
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

#[cfg(test)]
mod tests {
    use super::*;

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
            let mut rng = SplitMix64::new(seed);
            let got: Vec<u64> = (0..8).map(|_| rng.next_u64()).collect();
            assert_eq!(got, expected, "seed {seed:#x}");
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
            let mut rng = SplitMix64::new(seed);
            let got: Vec<u64> = (0..6).map(|_| rng.next_f64().to_bits()).collect();
            assert_eq!(got, expected, "seed {seed:#x}");
        }
    }

    /// `SplitMix64`: the `to_bits` patterns of the first six `rand_normal`
    /// values for two seeds.
    #[test]
    fn splitmix64_rand_normal_golden() {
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
            let mut rng = SplitMix64::new(seed);
            let got: Vec<u64> = (0..6).map(|_| rng.rand_normal().to_bits()).collect();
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
            let mut rng = SplitMix64::new(seed);
            let got: Vec<u64> = (0..4)
                .flat_map(|_| {
                    let z = rng.rand_complex(2.0);
                    [z.re.to_bits(), z.im.to_bits()]
                })
                .collect();
            assert_eq!(got, expected, "seed {seed:#x}");
        }
    }
}
