//
// Project : Fir (西湖)
// File    : src/rng/seed.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : derivation of the seed of an indexed draw
//

/// The seed of the draw `draw` of the block `block`: `seed` with the two
/// indices mixed in.
///
/// `seed` is the base seed, `block` the index of the block and `draw`
/// the index of the draw inside the block. The result is the XOR of
/// `seed`, of `block` times the odd constant `0x9e3779b97f4a7c15` and of
/// `draw` times the odd constant `0xc2b2ae3d27d4eb4f`, the products
/// wrapping. Two draws of one block always get different seeds, and so
/// do two blocks at the same draw; two different pairs of indices may
/// nevertheless share a seed.
pub fn mix_seed(seed: u64, block: usize, draw: usize) -> u64 {
    seed ^ (block as u64).wrapping_mul(0x9E3779B97F4A7C15)
        ^ (draw as u64).wrapping_mul(0xC2B2AE3D27D4EB4F)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reference seed derivation in single-line steps, the comparison
    /// target of `mix_seed`.
    fn mix_seed_reference(seed: u64, block: usize, draw: usize) -> u64 {
        let mut mixed = seed;
        mixed ^= (block as u64).wrapping_mul(0x9E3779B97F4A7C15);
        mixed ^= (draw as u64).wrapping_mul(0xC2B2AE3D27D4EB4F);
        mixed
    }

    /// The zero block and the zero draw leave the seed alone, and the
    /// seed is the XOR of the base seed with the two products.
    #[test]
    fn mix_seed_zero_indices_and_formula() {
        assert_eq!(mix_seed(0, 0, 0), 0);
        assert_eq!(mix_seed(u64::MAX, 0, 0), u64::MAX);
        assert_eq!(
            mix_seed(12, 3, 5),
            12 ^ (3u64).wrapping_mul(0x9E3779B97F4A7C15) ^ (5u64).wrapping_mul(0xC2B2AE3D27D4EB4F)
        );
    }

    /// The block and the draw play different roles: exchanging them
    /// changes the seed.
    #[test]
    fn mix_seed_block_and_draw_differ() {
        assert_ne!(mix_seed(12, 3, 5), mix_seed(12, 5, 3));
    }

    /// Bit for bit the reference over a range of seeds and indices, the
    /// wrapping ones included; the draws of one block and the blocks of
    /// one draw get pairwise different seeds.
    #[test]
    fn mix_seed_matches_the_reference() {
        for seed in [0u64, 1, 12, 0x9E3779B97F4A7C15, u64::MAX] {
            for block in [0usize, 1, 3, 1 << 40, usize::MAX] {
                for draw in [0usize, 1, 5, 1 << 40, usize::MAX] {
                    assert_eq!(
                        mix_seed(seed, block, draw),
                        mix_seed_reference(seed, block, draw)
                    );
                }
            }
        }
        let of_draws: Vec<u64> = (0..64).map(|draw| mix_seed(7, 3, draw)).collect();
        let of_blocks: Vec<u64> = (0..64).map(|block| mix_seed(7, block, 3)).collect();
        for seeds in [&of_draws, &of_blocks] {
            for (i, a) in seeds.iter().enumerate() {
                assert!(!seeds[i + 1..].contains(a), "{a} is drawn twice");
            }
        }
    }
}
