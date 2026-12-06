//
// Project : Fir (西湖)
// File    : src/toml/header.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : table headers of the TOML subset
//

use crate::toml::{Diagnostic, Origin, Table, Value};

/// Table holding the current header; the path only names tables and arrays
/// of tables (their last element), as created by the header handlers.
///
/// `root` is the document and `path` the header path.
///
/// # Panics
///
/// Panics when a key of `path` holds neither a table nor an array of tables.
pub(super) fn table_at<'a>(root: &'a mut Table, path: &[String]) -> &'a mut Table {
    let mut current = root;
    for key in path {
        current = match current.get_mut(key) {
            Some(Value::Table(inner)) => inner,
            Some(Value::TableArray(items)) => items
                .last_mut()
                .expect("arrays of tables hold at least one table"),
            _ => panic!("current header path only names tables"),
        };
    }
    current
}

/// Walks to the table at `path`, creating implicit parents.
///
/// `root` is the document, `path` the header path and `line` the 1-based
/// source line of the header.
///
/// # Errors
///
/// Returns an error when a key holds an inline table, or a value that is
/// neither a table nor an array of tables.
pub(super) fn header_walk<'a>(
    root: &'a mut Table,
    path: &[String],
    line: usize,
) -> Result<&'a mut Table, Diagnostic> {
    let mut current = root;
    for (depth, key) in path.iter().enumerate() {
        let name = path[..=depth].join(".");
        if current.get(key).is_none() {
            current.push(
                key.clone(),
                line,
                Value::Table(Table::new(Origin::Implicit)),
            );
        }
        current = match current.get_mut(key) {
            Some(Value::Table(inner)) if inner.origin == Origin::Inline => {
                return Err(Diagnostic::at(
                    &name,
                    line,
                    "an inline table cannot be extended by a header",
                ));
            }
            Some(Value::Table(inner)) => inner,
            Some(Value::TableArray(items)) => items
                .last_mut()
                .expect("arrays of tables hold at least one table"),
            Some(other) => {
                return Err(Diagnostic::at(
                    &name,
                    line,
                    format!("key is not a table: found {}", other.type_name()),
                ));
            }
            None => unreachable!("the entry pushed above exists"),
        };
    }
    Ok(current)
}

/// Defines `[a.b]`; conflicts are decided on the full resolved path.
///
/// `root` is the document, `path` the header path and `line` the 1-based
/// source line of the header.
///
/// # Errors
///
/// Returns an error under the conditions of [`header_walk`], or when the
/// final key is declared twice, defined by a dotted key, an inline table,
/// an array of tables or a value of another type.
///
/// # Panics
///
/// Panics when `path` is empty.
pub(super) fn open_table(root: &mut Table, path: &[String], line: usize) -> Result<(), Diagnostic> {
    let name = path.join(".");
    let (last, parents) = path.split_last().expect("header paths are never empty");
    let parent = header_walk(root, parents, line)?;
    match parent.get_mut(last) {
        None => {
            parent.push(last.clone(), line, Value::Table(Table::new(Origin::Header)));
            Ok(())
        }
        Some(Value::Table(inner)) if inner.origin == Origin::Implicit => {
            inner.origin = Origin::Header;
            Ok(())
        }
        Some(Value::Table(inner)) if inner.origin == Origin::Header => {
            Err(Diagnostic::at(&name, line, "table is declared twice"))
        }
        Some(Value::Table(inner)) if inner.origin == Origin::DottedKey => Err(Diagnostic::at(
            &name,
            line,
            "table is already defined by a dotted key",
        )),
        Some(Value::Table(_)) => Err(Diagnostic::at(
            &name,
            line,
            "an inline table cannot be extended by a header",
        )),
        Some(Value::TableArray(_)) => Err(Diagnostic::at(
            &name,
            line,
            "table header cannot be mixed with an array of tables",
        )),
        Some(other) => Err(Diagnostic::at(
            &name,
            line,
            format!("key already holds a value of type {}", other.type_name()),
        )),
    }
}

/// Appends an element to `[[a.b]]`.
///
/// `root` is the document, `path` the header path and `line` the 1-based
/// source line of the header.
///
/// # Errors
///
/// Returns an error under the conditions of [`header_walk`], or when the
/// final key holds a table, a static array or a value of another type.
///
/// # Panics
///
/// Panics when `path` is empty.
pub(super) fn open_array_table(
    root: &mut Table,
    path: &[String],
    line: usize,
) -> Result<(), Diagnostic> {
    let name = path.join(".");
    let (last, parents) = path.split_last().expect("header paths are never empty");
    let parent = header_walk(root, parents, line)?;
    match parent.get_mut(last) {
        None => {
            parent.push(
                last.clone(),
                line,
                Value::TableArray(vec![Table::new(Origin::Header)]),
            );
            Ok(())
        }
        Some(Value::TableArray(items)) => {
            items.push(Table::new(Origin::Header));
            Ok(())
        }
        Some(Value::Table(_)) => Err(Diagnostic::at(
            &name,
            line,
            "array of tables cannot be mixed with a table header",
        )),
        Some(Value::Array(_)) => Err(Diagnostic::at(
            &name,
            line,
            "a static array cannot be extended by a header",
        )),
        Some(other) => Err(Diagnostic::at(
            &name,
            line,
            format!("key already holds a value of type {}", other.type_name()),
        )),
    }
}
