//
// Project : Fir (西湖)
// File    : src/parallel/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : parallel loops over chunks and round-robin shards
//

mod chunk;
mod pool;
mod shard;

pub use shard::Shard;

pub use chunk::{chunks, for_chunks, for_chunks_with, for_fixed_chunks_with};
pub use chunk::{n_workers, try_for_chunks_with};
