//
// Project : Fir (西湖)
// File    : src/toml/mod.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : a TOML-subset parser with typed accessors
//

mod diagnostic;
mod dotted;
mod float;
mod header;
mod integer;
mod parser;
mod path;
mod string;
mod table;
mod value;

use table::Origin;

pub use diagnostic::Diagnostic;
pub use table::{Entry, Table};
pub use value::Value;

pub use float::{float_array, float_matrix, float_value};
pub use float::{float_scalar_or_array, positive_float, positive_fraction};
pub use integer::{even_integer_at_least, index_array, index_at_least};
pub use integer::{index_in_table, nonnegative_integer_array, positive_index_array};
pub use integer::{integer_array, integer_at_least, integer_in_range};
pub use parser::parse;
pub use path::join_path;
pub use string::{one_of_names, value_from_name};
