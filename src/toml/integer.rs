//
// Project : Fir (西湖)
// File    : src/toml/integer.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : typed accessors for integers and index arrays
//

use crate::toml::{Diagnostic, Entry, Table, Value};

use crate::toml::join_path;

/// An even integer of at least `min`.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics, `min` is the lower bound and `diags` collects the
/// diagnostics.
pub fn even_integer_at_least(
    entry: &Entry,
    path: &str,
    min: i64,
    diags: &mut Vec<Diagnostic>,
) -> Option<i64> {
    let n = integer_at_least(entry, path, min, diags)?;
    if n % 2 != 0 {
        diags.push(Diagnostic::at(
            path,
            entry.line,
            format!("expected an even integer >= {min}, found {n}"),
        ));
        return None;
    }
    Some(n)
}

/// An integer of at least `min`.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics, `min` is the lower bound and `diags` collects the
/// diagnostics.
pub fn integer_at_least(
    entry: &Entry,
    path: &str,
    min: i64,
    diags: &mut Vec<Diagnostic>,
) -> Option<i64> {
    let Value::Integer(n) = entry.value else {
        diags.push(Diagnostic::at(
            path,
            entry.line,
            format!("expected integer, found {}", entry.value.type_name()),
        ));
        return None;
    };
    if n < min {
        diags.push(Diagnostic::at(
            path,
            entry.line,
            format!("expected an integer >= {min}, found {n}"),
        ));
        return None;
    }
    Some(n)
}

/// An integer in the closed range `lo..=hi`.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics, `lo` and `hi` bound the range and `diags` collects the
/// diagnostics.
pub fn integer_in_range(
    entry: &Entry,
    path: &str,
    lo: i64,
    hi: i64,
    diags: &mut Vec<Diagnostic>,
) -> Option<i64> {
    let Value::Integer(n) = entry.value else {
        diags.push(Diagnostic::at(
            path,
            entry.line,
            format!("expected integer, found {}", entry.value.type_name()),
        ));
        return None;
    };
    if !(lo..=hi).contains(&n) {
        diags.push(Diagnostic::at(
            path,
            entry.line,
            format!("expected an integer in {lo}..={hi}, found {n}"),
        ));
        return None;
    }
    Some(n)
}

/// An array of integers; `None` when not an array or an element is invalid.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
pub fn integer_array(entry: &Entry, path: &str, diags: &mut Vec<Diagnostic>) -> Option<Vec<i64>> {
    let Value::Array(items) = &entry.value else {
        diags.push(Diagnostic::at(
            path,
            entry.line,
            format!("expected array, found {}", entry.value.type_name()),
        ));
        return None;
    };
    let mut out = Vec::with_capacity(items.len());
    let mut ok = true;
    for (k, item) in items.iter().enumerate() {
        match item {
            Value::Integer(n) => out.push(*n),
            other => {
                diags.push(Diagnostic::without_line(
                    &join_path(path, &k.to_string()),
                    format!("expected integer, found {}", other.type_name()),
                ));
                ok = false;
            }
        }
    }
    ok.then_some(out)
}

/// An array of non-negative integers; an invalid element is reported at
/// the line of the array.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
pub fn nonnegative_integer_array(
    entry: &Entry,
    path: &str,
    diags: &mut Vec<Diagnostic>,
) -> Option<Vec<i64>> {
    let Value::Array(items) = &entry.value else {
        diags.push(Diagnostic::at(
            path,
            entry.line,
            format!("expected array, found {}", entry.value.type_name()),
        ));
        return None;
    };
    let mut out = Vec::with_capacity(items.len());
    let mut ok = true;
    for (n, item) in items.iter().enumerate() {
        match item {
            Value::Integer(x) if *x >= 0 => out.push(*x),
            Value::Integer(x) => {
                diags.push(Diagnostic::at(
                    &join_path(path, &n.to_string()),
                    entry.line,
                    format!("expected an integer >= 0, found {x}"),
                ));
                ok = false;
            }
            other => {
                diags.push(Diagnostic::at(
                    &join_path(path, &n.to_string()),
                    entry.line,
                    format!("expected integer, found {}", other.type_name()),
                ));
                ok = false;
            }
        }
    }
    ok.then_some(out)
}

/// An integer of at least `min`, returned as a `usize`.
///
/// A negative value that satisfies the bound, possible when `min` is
/// negative, gives `None` without a diagnostic.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics, `min` is the lower bound and `diags` collects the
/// diagnostics.
pub fn index_at_least(
    entry: &Entry,
    path: &str,
    min: i64,
    diags: &mut Vec<Diagnostic>,
) -> Option<usize> {
    let Value::Integer(n) = entry.value else {
        diags.push(Diagnostic::at(
            path,
            entry.line,
            format!("expected integer, found {}", entry.value.type_name()),
        ));
        return None;
    };
    if n < min {
        diags.push(Diagnostic::at(
            path,
            entry.line,
            format!("expected an integer >= {min}, found {n}"),
        ));
        return None;
    }
    usize::try_from(n).ok()
}

/// An array of indices, integers of at least zero; `None` when not an
/// array or an element is invalid.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
pub fn index_array(entry: &Entry, path: &str, diags: &mut Vec<Diagnostic>) -> Option<Vec<usize>> {
    let Value::Array(items) = &entry.value else {
        diags.push(Diagnostic::at(
            path,
            entry.line,
            format!("expected array, found {}", entry.value.type_name()),
        ));
        return None;
    };
    let mut out = Vec::with_capacity(items.len());
    let mut ok = true;
    for (k, item) in items.iter().enumerate() {
        match item {
            Value::Integer(n) if *n >= 0 => out.push(*n as usize),
            Value::Integer(n) => {
                diags.push(Diagnostic::without_line(
                    &join_path(path, &k.to_string()),
                    format!("expected an integer >= 0, found {n}"),
                ));
                ok = false;
            }
            other => {
                diags.push(Diagnostic::without_line(
                    &join_path(path, &k.to_string()),
                    format!("expected integer, found {}", other.type_name()),
                ));
                ok = false;
            }
        }
    }
    ok.then_some(out)
}

/// The non-negative integer `key` of an inline table; a missing or
/// invalid key is reported under `item_path`.
///
/// `table` is the inline table, `key` the key read from it, `item_path`
/// the dotted path of the table used in diagnostics and `diags` collects
/// the diagnostics.
pub fn index_in_table(
    table: &Table,
    key: &str,
    item_path: &str,
    diags: &mut Vec<Diagnostic>,
) -> Option<usize> {
    match table.get(key) {
        Some(Value::Integer(n)) if *n >= 0 => Some(*n as usize),
        Some(Value::Integer(n)) => {
            diags.push(Diagnostic::without_line(
                &join_path(item_path, key),
                format!("expected an integer >= 0, found {n}"),
            ));
            None
        }
        Some(other) => {
            diags.push(Diagnostic::without_line(
                &join_path(item_path, key),
                format!("expected integer, found {}", other.type_name()),
            ));
            None
        }
        None => {
            diags.push(Diagnostic::without_line(
                &join_path(item_path, key),
                "missing required key",
            ));
            None
        }
    }
}

/// A non-empty array of integers of at least 1; `None` when not an array
/// or an element is invalid.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
pub fn positive_index_array(
    entry: &Entry,
    path: &str,
    diags: &mut Vec<Diagnostic>,
) -> Option<Vec<usize>> {
    let Value::Array(items) = &entry.value else {
        diags.push(Diagnostic::at(
            path,
            entry.line,
            format!("expected array, found {}", entry.value.type_name()),
        ));
        return None;
    };
    if items.is_empty() {
        diags.push(Diagnostic::at(
            path,
            entry.line,
            "expected at least one entry",
        ));
        return None;
    }
    let mut out = Vec::with_capacity(items.len());
    let mut ok = true;
    for (k, item) in items.iter().enumerate() {
        match item {
            Value::Integer(n) if *n >= 1 => out.push(*n as usize),
            Value::Integer(n) => {
                diags.push(Diagnostic::without_line(
                    &join_path(path, &k.to_string()),
                    format!("expected an integer >= 1, found {n}"),
                ));
                ok = false;
            }
            other => {
                diags.push(Diagnostic::without_line(
                    &join_path(path, &k.to_string()),
                    format!("expected integer, found {}", other.type_name()),
                ));
                ok = false;
            }
        }
    }
    ok.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::toml::parse;

    /// The entry named `key` of a small document.
    fn entry_of(text: &str, key: &str) -> Entry {
        parse(text)
            .unwrap()
            .get_entry(key)
            .cloned()
            .expect("the key is present")
    }

    /// `integer_at_least` keeps an `i64`; `index_at_least` turns the value
    /// into a `usize`.
    #[test]
    fn integer_at_least_and_index_at_least() {
        let mut diags = Vec::new();
        let entry = entry_of("a = 7\n", "a");
        assert_eq!(integer_at_least(&entry, "a", 0, &mut diags), Some(7));
        assert_eq!(index_at_least(&entry, "a", 0, &mut diags), Some(7usize));
        let entry = entry_of("a = 3\n", "a");
        assert_eq!(integer_at_least(&entry, "a", 5, &mut diags), None);
        assert_eq!(diags[0].message, "expected an integer >= 5, found 3");
        assert_eq!(index_at_least(&entry, "a", 5, &mut diags), None);
        assert_eq!(diags[1].message, "expected an integer >= 5, found 3");
    }

    /// An integer inside the closed range is accepted; one outside is not.
    #[test]
    fn integer_in_range_accepts_the_closed_range() {
        let mut diags = Vec::new();
        let entry = entry_of("a = 5\n", "a");
        assert_eq!(
            super::integer_in_range(&entry, "a", 1, 5, &mut diags),
            Some(5)
        );
        let entry = entry_of("a = 6\n", "a");
        assert_eq!(super::integer_in_range(&entry, "a", 1, 5, &mut diags), None);
        assert_eq!(diags[0].message, "expected an integer in 1..=5, found 6");
    }

    /// An even integer of at least the bound is accepted; an odd one is
    /// rejected.
    #[test]
    fn even_integer_at_least_accepts_an_even_value_only() {
        let mut diags = Vec::new();
        let entry = entry_of("a = 4\n", "a");
        assert_eq!(
            super::even_integer_at_least(&entry, "a", 2, &mut diags),
            Some(4)
        );
        let entry = entry_of("a = 3\n", "a");
        assert_eq!(
            super::even_integer_at_least(&entry, "a", 2, &mut diags),
            None
        );
        assert_eq!(diags[0].message, "expected an even integer >= 2, found 3");
    }

    /// The four integer arrays, with their lower bounds and the empty
    /// array.
    #[test]
    fn the_integer_arrays_check_their_lower_bounds() {
        let mut diags = Vec::new();
        let entry = entry_of("a = [0, 3]\n", "a");
        assert_eq!(index_array(&entry, "a", &mut diags), Some(vec![0usize, 3]));
        assert_eq!(
            nonnegative_integer_array(&entry, "a", &mut diags),
            Some(vec![0i64, 3])
        );
        assert_eq!(positive_index_array(&entry, "a", &mut diags), None);
        assert_eq!(diags[0].message, "expected an integer >= 1, found 0");

        let mut diags = Vec::new();
        let entry = entry_of("a = [-1, 2]\n", "a");
        assert_eq!(integer_array(&entry, "a", &mut diags), Some(vec![-1, 2]));
        assert_eq!(index_array(&entry, "a", &mut diags), None);
        assert_eq!(diags[0].message, "expected an integer >= 0, found -1");

        let entry = entry_of("a = [1, 1]\n", "a");
        assert_eq!(
            positive_index_array(&entry, "a", &mut diags),
            Some(vec![1usize, 1])
        );

        let mut diags = Vec::new();
        let entry = entry_of("a = [0, 2]\n", "a");
        assert_eq!(
            nonnegative_integer_array(&entry, "a", &mut diags),
            Some(vec![0, 2])
        );
        let entry = entry_of("a = []\n", "a");
        assert_eq!(positive_index_array(&entry, "a", &mut diags), None);
        assert_eq!(diags[0].message, "expected at least one entry");
    }

    /// The index of an inline table; a missing key, a float and a negative
    /// integer are recorded under `item_path.key`.
    #[test]
    fn index_in_table_reads_a_key_and_records_the_invalid_ones() {
        let mut diags = Vec::new();
        let root = parse("t = { i = 2 }\n").unwrap();
        let table = root.get_entry("t").unwrap().value.as_table().unwrap();
        assert_eq!(super::index_in_table(table, "i", "t", &mut diags), Some(2));
        assert_eq!(super::index_in_table(table, "j", "t", &mut diags), None);
        assert_eq!(diags[0].path, "t.j");
        assert_eq!(diags[0].message, "missing required key");
        let root = parse("t = { i = 2.5 }\n").unwrap();
        let table = root.get_entry("t").unwrap().value.as_table().unwrap();
        assert_eq!(super::index_in_table(table, "i", "t", &mut diags), None);
        assert_eq!(diags[1].path, "t.i");
        assert_eq!(diags[1].message, "expected integer, found float");
        let root = parse("t = { i = -3 }\n").unwrap();
        let table = root.get_entry("t").unwrap().value.as_table().unwrap();
        assert_eq!(super::index_in_table(table, "i", "t", &mut diags), None);
        assert_eq!(diags[2].path, "t.i");
        assert_eq!(diags[2].message, "expected an integer >= 0, found -3");
    }
}
