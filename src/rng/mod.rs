//
// Project : Fir (西湖)
// File    : src/rng/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : deterministic pseudo-random generators
//

mod lcg;
mod seed;
mod splitmix64;
mod traits;
mod xorshift64;

pub use lcg::Lcg;
pub use splitmix64::SplitMix64;
pub use traits::Rng;
pub use xorshift64::Xorshift64;

pub use seed::mix_seed;
