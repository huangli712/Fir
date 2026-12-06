//
// Project : Fir (西湖)
// File    : src/toml/value.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the TOML subset value
//

use crate::toml::Table;

/// A TOML subset value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// Basic string.
    String(String),

    /// Decimal integer.
    Integer(i64),

    /// Finite float.
    Float(f64),

    /// `true` or `false`.
    Boolean(bool),

    /// Static array, written `[a, b]`; a header cannot extend it.
    Array(Vec<Value>),

    /// Array of tables written with `[[a]]`.
    TableArray(Vec<Table>),

    /// Table.
    Table(Table),
}

impl Value {
    /// Name of the value type used in diagnostics.
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::String(_) => "string",
            Value::Integer(_) => "integer",
            Value::Float(_) => "float",
            Value::Boolean(_) => "boolean",
            Value::Array(_) => "array",
            Value::TableArray(_) => "array of tables",
            Value::Table(_) => "table",
        }
    }

    /// Returns the table variant, if this value is a table.
    pub fn as_table(&self) -> Option<&Table> {
        match self {
            Value::Table(table) => Some(table),
            _ => None,
        }
    }

    /// Mutable counterpart of [`Value::as_table`].
    pub fn as_table_mut(&mut self) -> Option<&mut Table> {
        match self {
            Value::Table(table) => Some(table),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::toml::Origin;

    /// `type_name` names every variant of `Value`.
    #[test]
    fn type_name_covers_every_variant() {
        let table = Table::new(Origin::Inline);
        assert_eq!(Value::String(String::new()).type_name(), "string");
        assert_eq!(Value::Integer(0).type_name(), "integer");
        assert_eq!(Value::Float(0.0).type_name(), "float");
        assert_eq!(Value::Boolean(true).type_name(), "boolean");
        assert_eq!(Value::Array(Vec::new()).type_name(), "array");
        assert_eq!(Value::TableArray(Vec::new()).type_name(), "array of tables");
        assert_eq!(Value::Table(table).type_name(), "table");
    }
}
