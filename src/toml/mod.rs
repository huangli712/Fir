//
// Project : Fir (西湖)
// File    : src/toml/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : a TOML-subset parser with typed accessors
//

mod parser;
mod typed;
mod value;

pub use value::{Diag, Entry, Origin, Table, Value};

pub use parser::parse;
pub use typed::{even_integer, float_array, float_matrix, float_value};
pub use typed::{index_array, index_at_least};
pub use typed::{integer_at_least, integer_in_range, integer_vector};
pub use typed::{name_value, named_value, nonnegative_integer_array};
pub use typed::{positive_float, positive_index_array};
pub use typed::{scalar_or_array, table_index, unit_fraction};
pub use value::join_path;
