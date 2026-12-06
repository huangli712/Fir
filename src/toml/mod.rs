//
// Project : Fir (西湖)
// File    : src/toml/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : a TOML-subset parser with typed accessors
//

mod diag;
mod dotted;
mod float;
mod header;
mod integer;
mod parser;
mod path;
mod string;
mod table;
mod value;

pub use diag::Diag;
pub use table::{Entry, Origin, Table};
pub use value::Value;

pub use float::{float_array, float_matrix, float_value};
pub use float::{positive_float, scalar_or_array, unit_fraction};
pub use integer::{even_integer, index_array, index_at_least};
pub use integer::{integer_at_least, integer_in_range, integer_vector};
pub use integer::{nonnegative_integer_array, positive_index_array, table_index};
pub use parser::parse;
pub use path::join_path;
pub use string::{name_value, named_value};
