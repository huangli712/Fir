//
// Project : Fir (西湖)
// File    : src/toml/dotted.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : dotted keys of the TOML subset
//

use crate::toml::{Diagnostic, Origin, Table, Value};

use crate::toml::join_path;

/// Descends into the sub-table `key` of `table`, creating it as a
/// dotted-key parent when absent.
///
/// `table` is the parent table, `key` the sub-table key, `line` the 1-based
/// source line of the created entry and `name` the dotted path used in
/// diagnostics.
///
/// # Errors
///
/// Returns an error when the key holds an inline table, which cannot be
/// extended, or a value that is not a table.
pub(super) fn child_table_mut<'a>(
    table: &'a mut Table,
    key: &str,
    line: usize,
    name: &str,
) -> Result<&'a mut Table, Diagnostic> {
    if table.get(key).is_none() {
        table.push(
            key.to_string(),
            line,
            Value::Table(Table::new(Origin::DottedKey)),
        );
    }
    match table.get_mut(key) {
        Some(Value::Table(inner)) if inner.origin == Origin::Inline => Err(Diagnostic::at(
            name,
            line,
            "an inline table cannot be extended",
        )),
        Some(Value::Table(inner)) => Ok(inner),
        Some(other) => Err(Diagnostic::at(
            name,
            line,
            format!("key already holds a value of type {}", other.type_name()),
        )),
        None => unreachable!("the entry pushed above exists"),
    }
}

/// Inserts a dotted key `keys = value` into `table`; `prefix` is the dotted
/// path of `table` for diagnostics.
///
/// `table` is the target, `keys` the key path, `value` the value, `line` the
/// 1-based source line and `prefix` the dotted path of `table`.
///
/// # Errors
///
/// Returns an error when an intermediate key holds an inline table or a
/// value that is not a table, or when the full key is defined twice.
///
/// # Panics
///
/// Panics when `keys` is empty.
pub(super) fn insert_dotted(
    table: &mut Table,
    keys: &[String],
    value: Value,
    line: usize,
    prefix: &str,
) -> Result<(), Diagnostic> {
    let (last, parents) = keys.split_last().expect("key paths are never empty");
    let mut current = table;
    for (depth, key) in parents.iter().enumerate() {
        let name = join_path(prefix, &keys[..=depth].join("."));
        current = child_table_mut(current, key, line, &name)?;
    }
    let name = join_path(prefix, &keys.join("."));
    match current.get(last) {
        Some(_) => Err(Diagnostic::at(&name, line, "key is defined twice")),
        None => {
            current.push(last.clone(), line, value);
            Ok(())
        }
    }
}
