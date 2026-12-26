//
// Project : Fir (西湖)
// File    : src/parallel/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the parallel loops over chunks, the maps over the indices and
//           the items, and the round-robin shards
//

mod chunk;
mod fixed;
mod map;
mod panics;
mod partition;
mod pool;
mod shard;

pub use shard::Shard;

pub use chunk::{for_chunks, for_chunks_of, for_chunks_with, try_for_chunks_with};
pub use fixed::for_fixed_chunks_with;
pub use map::{map_indices, map_items, try_map_items};
pub use partition::{chunks, n_workers};
pub use pool::available_threads;
