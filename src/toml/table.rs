//
// Project : Fir (西湖)
// File    : src/toml/table.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the insertion-ordered table, its entries and the table origins
//

use crate::toml::Value;

/// How a table came into existence; decides which later definitions clash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Origin {
    /// Declared by a `[a]` or `[[a]]` header.
    Header,

    /// Created as an intermediate of a dotted key (`a.b = 1` makes `a`).
    DottedKey,

    /// Created implicitly as the parent of a header (`[a.b]` makes `a`).
    Implicit,

    /// An inline table `{ ... }`, closed to later extension.
    Inline,
}

/// One key of a table, with the 1-based source line of its definition
/// (0 for values that do not come from a file).
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// Key.
    pub key: String,

    /// 1-based source line, 0 if synthetic.
    pub line: usize,

    /// Value.
    pub value: Value,
}

/// An insertion-ordered table with unique keys.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// Entries in source order; keys are unique.
    entries: Vec<Entry>,

    /// How the table was created.
    pub(super) origin: Origin,
}

impl Table {
    /// A new empty table with the given origin.
    ///
    /// `origin` tells how the table was created.
    pub(super) fn new(origin: Origin) -> Self {
        Table {
            entries: Vec::new(),
            origin,
        }
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the table has no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Looks a key up.
    ///
    /// `key` is the key looked up.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.get_entry(key).map(|entry| &entry.value)
    }

    /// Looks a key up, returning the whole entry.
    ///
    /// `key` is the key looked up.
    pub fn get_entry(&self, key: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.key == key)
    }

    /// Mutable access to the value of a key.
    ///
    /// `key` is the key looked up.
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        self.entries
            .iter_mut()
            .find(|entry| entry.key == key)
            .map(|entry| &mut entry.value)
    }

    /// Mutable access to the table held by a key.
    ///
    /// `key` is the key of the table.
    pub fn table_mut(&mut self, key: &str) -> Option<&mut Table> {
        self.get_mut(key)?.as_table_mut()
    }

    /// Source line of a key, or 0 when absent or synthetic.
    ///
    /// `key` is the key looked up.
    pub fn line_of(&self, key: &str) -> usize {
        self.get_entry(key).map_or(0, |entry| entry.line)
    }

    /// Pushes a key; the caller guarantees the key is absent.
    ///
    /// `key` is the key, `line` the 1-based source line and `value` the value
    /// of the entry.
    pub(super) fn push(&mut self, key: String, line: usize, value: Value) {
        self.entries.push(Entry { key, line, value });
    }

    /// Resolves a non-empty dotted path (`["solver", "nt"]`) inside the
    /// tree; an empty path yields `None` (use the table itself instead).
    ///
    /// `path` is the dotted path of keys.
    pub fn lookup(&self, path: &[&str]) -> Option<&Value> {
        let (first, rest) = path.split_first()?;
        let value = self.get(first)?;
        rest.iter()
            .try_fold(value, |current, key| current.as_table()?.get(key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A root table holding one `solver` table with the key `nt`.
    fn sample() -> Table {
        let mut solver = Table::new(Origin::Header);
        solver.push("nt".to_string(), 2, Value::Integer(400));
        let mut root = Table::new(Origin::Implicit);
        root.push("solver".to_string(), 1, Value::Table(solver));
        root
    }

    /// `lookup` walks nested tables and stops at a missing or non-table
    /// key.
    #[test]
    fn lookup_walks_nested_tables() {
        let root = sample();
        assert_eq!(root.lookup(&["solver", "nt"]), Some(&Value::Integer(400)));
        assert_eq!(root.lookup(&["solver", "nt", "x"]), None);
        assert_eq!(root.lookup(&["solver"]), root.get("solver"));
    }

    /// `line_of` gives the line of an entry and 0 for a missing key.
    #[test]
    fn line_of_reports_entry_line() {
        let root = sample();
        assert_eq!(root.line_of("solver"), 1);
        assert_eq!(root.line_of("missing"), 0);
    }

    /// A hand-built table: `get` returns the value, `get_entry` the whole
    /// entry with its line, and a missing key gives `None`.
    #[test]
    fn table_get_entry_and_line() {
        let mut table = Table::new(Origin::Header);
        table.push("nt".to_string(), 7, Value::Integer(400));
        assert_eq!(table.get("nt"), Some(&Value::Integer(400)));
        let entry = table.get_entry("nt").expect("the key is present");
        assert_eq!(entry.key, "nt");
        assert_eq!(entry.line, 7);
        assert_eq!(entry.value, Value::Integer(400));
        assert!(table.get("missing").is_none());
        assert!(table.get_entry("missing").is_none());
    }
}
