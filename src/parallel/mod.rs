//
// Project : Fir (西湖)
// File    : src/parallel/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : parallel loops over chunks and round-robin shards
//

mod chunk;
mod fixed;
mod panics;
mod partition;
mod pool;
mod shard;

pub use shard::Shard;

pub use chunk::{for_chunks, for_chunks_with, try_for_chunks_with};
pub use fixed::for_fixed_chunks_with;
pub use partition::{chunks, n_workers};
