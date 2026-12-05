//
// Project : Fir (西湖)
// File    : src/toml/typed.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : typed accessors with accumulated diagnostics
//

use crate::toml::value::{Diag, Entry, Table, Value};

use crate::toml::value::join_path;

/// The value of a float field; an integer literal is accepted.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
///
/// A non-finite float is rejected: the parser never produces one, but a
/// value tree built by hand may hold it.
pub fn float_value(entry: &Entry, path: &str, diags: &mut Vec<Diag>) -> Option<f64> {
    match entry.value {
        Value::Float(x) if x.is_finite() => Some(x),
        Value::Float(x) => {
            diags.push(Diag::at(
                path,
                entry.line,
                format!("expected a finite float, found {x}"),
            ));
            None
        }
        Value::Integer(n) => Some(n as f64),
        _ => {
            diags.push(Diag::at(
                path,
                entry.line,
                format!("expected float, found {}", entry.value.type_name()),
            ));
            None
        }
    }
}

/// An integer of at least `min`.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics, `min` is the lower bound and `diags` collects the
/// diagnostics.
pub fn integer_at_least(entry: &Entry, path: &str, min: i64, diags: &mut Vec<Diag>) -> Option<i64> {
    let Value::Integer(n) = entry.value else {
        diags.push(Diag::at(
            path,
            entry.line,
            format!("expected integer, found {}", entry.value.type_name()),
        ));
        return None;
    };
    if n < min {
        diags.push(Diag::at(
            path,
            entry.line,
            format!("expected an integer >= {min}, found {n}"),
        ));
        return None;
    }
    Some(n)
}

/// An integer of at least `min`, returned as a `usize`.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics, `min` is the lower bound and `diags` collects the
/// diagnostics.
pub fn index_at_least(entry: &Entry, path: &str, min: i64, diags: &mut Vec<Diag>) -> Option<usize> {
    let Value::Integer(n) = entry.value else {
        diags.push(Diag::at(
            path,
            entry.line,
            format!("expected integer, found {}", entry.value.type_name()),
        ));
        return None;
    };
    if n < min {
        diags.push(Diag::at(
            path,
            entry.line,
            format!("expected an integer >= {min}, found {n}"),
        ));
        return None;
    }
    usize::try_from(n).ok()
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
    diags: &mut Vec<Diag>,
) -> Option<i64> {
    let Value::Integer(n) = entry.value else {
        diags.push(Diag::at(
            path,
            entry.line,
            format!("expected integer, found {}", entry.value.type_name()),
        ));
        return None;
    };
    if !(lo..=hi).contains(&n) {
        diags.push(Diag::at(
            path,
            entry.line,
            format!("expected an integer in {lo}..={hi}, found {n}"),
        ));
        return None;
    }
    Some(n)
}

/// A float `> 0`; an integer literal is accepted.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
pub fn positive_float(entry: &Entry, path: &str, diags: &mut Vec<Diag>) -> Option<f64> {
    let x = float_value(entry, path, diags)?;
    if x <= 0.0 {
        diags.push(Diag::at(
            path,
            entry.line,
            format!("expected a float > 0, found {x}"),
        ));
        return None;
    }
    Some(x)
}

/// A mixing parameter: a float in `(0, 1]`.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
pub fn unit_fraction(entry: &Entry, path: &str, diags: &mut Vec<Diag>) -> Option<f64> {
    let x = float_value(entry, path, diags)?;
    if !(0.0 < x && x <= 1.0) {
        diags.push(Diag::at(
            path,
            entry.line,
            format!("expected a float in (0, 1], found {x}"),
        ));
        return None;
    }
    Some(x)
}

/// An even integer of at least `min`.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics, `min` is the lower bound and `diags` collects the
/// diagnostics.
pub fn even_integer(entry: &Entry, path: &str, min: i64, diags: &mut Vec<Diag>) -> Option<i64> {
    let n = integer_at_least(entry, path, min, diags)?;
    if n % 2 != 0 {
        diags.push(Diag::at(
            path,
            entry.line,
            format!("expected an even integer >= {min}, found {n}"),
        ));
        return None;
    }
    Some(n)
}

/// The value of a field naming one of `names`: the string is looked up
/// by `from_name`.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics, `diags` collects the diagnostics, `names` lists the
/// accepted names in the message of a problem and `from_name` maps an
/// accepted name to its value.
pub fn named_value<T>(
    entry: &Entry,
    path: &str,
    diags: &mut Vec<Diag>,
    names: &str,
    from_name: impl Fn(&str) -> Option<T>,
) -> Option<T> {
    let Value::String(name) = &entry.value else {
        diags.push(Diag::at(
            path,
            entry.line,
            format!("expected string, found {}", entry.value.type_name()),
        ));
        return None;
    };
    from_name(name).or_else(|| {
        diags.push(Diag::at(
            path,
            entry.line,
            format!("expected one of {names}, found \"{name}\""),
        ));
        None
    })
}

/// A string among `names`; the message of a problem quotes the names.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics, `names` are the accepted strings and `diags` collects the
/// diagnostics.
pub fn name_value(
    entry: &Entry,
    path: &str,
    names: &[&str],
    diags: &mut Vec<Diag>,
) -> Option<String> {
    let Value::String(s) = &entry.value else {
        diags.push(Diag::at(
            path,
            entry.line,
            format!("expected string, found {}", entry.value.type_name()),
        ));
        return None;
    };
    if names.contains(&s.as_str()) {
        Some(s.clone())
    } else {
        diags.push(Diag::at(
            path,
            entry.line,
            format!("expected one of {}, found \"{s}\"", names.join(", ")),
        ));
        None
    }
}

/// An array of floats (integers accepted); `None` when not an array or an
/// element is invalid.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
pub fn float_array(entry: &Entry, path: &str, diags: &mut Vec<Diag>) -> Option<Vec<f64>> {
    let Value::Array(items) = &entry.value else {
        diags.push(Diag::at(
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
            Value::Float(x) => out.push(*x),
            Value::Integer(n) => out.push(*n as f64),
            other => {
                diags.push(Diag::nowhere(
                    &join_path(path, &k.to_string()),
                    format!("expected float, found {}", other.type_name()),
                ));
                ok = false;
            }
        }
    }
    ok.then_some(out)
}

/// An array of indices, integers of at least zero; `None` when not an
/// array or an element is invalid.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
pub fn index_array(entry: &Entry, path: &str, diags: &mut Vec<Diag>) -> Option<Vec<usize>> {
    let Value::Array(items) = &entry.value else {
        diags.push(Diag::at(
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
                diags.push(Diag::nowhere(
                    &join_path(path, &k.to_string()),
                    format!("expected an integer >= 0, found {n}"),
                ));
                ok = false;
            }
            other => {
                diags.push(Diag::nowhere(
                    &join_path(path, &k.to_string()),
                    format!("expected integer, found {}", other.type_name()),
                ));
                ok = false;
            }
        }
    }
    ok.then_some(out)
}

/// An array of integers; `None` when not an array or an element is invalid.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
pub fn integer_vector(entry: &Entry, path: &str, diags: &mut Vec<Diag>) -> Option<Vec<i64>> {
    let Value::Array(items) = &entry.value else {
        diags.push(Diag::at(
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
                diags.push(Diag::nowhere(
                    &join_path(path, &k.to_string()),
                    format!("expected integer, found {}", other.type_name()),
                ));
                ok = false;
            }
        }
    }
    ok.then_some(out)
}

/// A non-empty array of integers of at least 1; `None` when not an array
/// or an element is invalid.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
pub fn positive_index_array(
    entry: &Entry,
    path: &str,
    diags: &mut Vec<Diag>,
) -> Option<Vec<usize>> {
    let Value::Array(items) = &entry.value else {
        diags.push(Diag::at(
            path,
            entry.line,
            format!("expected array, found {}", entry.value.type_name()),
        ));
        return None;
    };
    if items.is_empty() {
        diags.push(Diag::at(path, entry.line, "expected at least one entry"));
        return None;
    }
    let mut out = Vec::with_capacity(items.len());
    let mut ok = true;
    for (k, item) in items.iter().enumerate() {
        match item {
            Value::Integer(n) if *n >= 1 => out.push(*n as usize),
            Value::Integer(n) => {
                diags.push(Diag::nowhere(
                    &join_path(path, &k.to_string()),
                    format!("expected an integer >= 1, found {n}"),
                ));
                ok = false;
            }
            other => {
                diags.push(Diag::nowhere(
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
    diags: &mut Vec<Diag>,
) -> Option<Vec<i64>> {
    let Value::Array(items) = &entry.value else {
        diags.push(Diag::at(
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
                diags.push(Diag::at(
                    &join_path(path, &n.to_string()),
                    entry.line,
                    format!("expected an integer >= 0, found {x}"),
                ));
                ok = false;
            }
            other => {
                diags.push(Diag::at(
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

/// A float or an array of floats (integers accepted): a scalar becomes a
/// list of one entry; `None` when not a number or an array, or when an
/// element is invalid.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
pub fn scalar_or_array(entry: &Entry, path: &str, diags: &mut Vec<Diag>) -> Option<Vec<f64>> {
    match entry.value {
        Value::Float(_) | Value::Integer(_) => float_value(entry, path, diags).map(|x| vec![x]),
        Value::Array(_) => float_array(entry, path, diags),
        _ => {
            diags.push(Diag::at(
                path,
                entry.line,
                format!("expected float or array, found {}", entry.value.type_name()),
            ));
            None
        }
    }
}

/// An array of arrays of floats (integers accepted); `None` when not an
/// array of arrays or an element is invalid. The rows may differ in
/// length.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
pub fn float_matrix(entry: &Entry, path: &str, diags: &mut Vec<Diag>) -> Option<Vec<Vec<f64>>> {
    let Value::Array(items) = &entry.value else {
        diags.push(Diag::at(
            path,
            entry.line,
            format!("expected array, found {}", entry.value.type_name()),
        ));
        return None;
    };
    let mut out = Vec::with_capacity(items.len());
    let mut ok = true;
    for (k, item) in items.iter().enumerate() {
        let Value::Array(row) = item else {
            diags.push(Diag::nowhere(
                &join_path(path, &k.to_string()),
                format!("expected array, found {}", item.type_name()),
            ));
            ok = false;
            continue;
        };
        let mut values = Vec::with_capacity(row.len());
        for (l, x) in row.iter().enumerate() {
            match x {
                Value::Float(x) => values.push(*x),
                Value::Integer(n) => values.push(*n as f64),
                other => {
                    diags.push(Diag::nowhere(
                        &join_path(&join_path(path, &k.to_string()), &l.to_string()),
                        format!("expected float, found {}", other.type_name()),
                    ));
                    ok = false;
                }
            }
        }
        out.push(values);
    }
    ok.then_some(out)
}

/// The non-negative integer `key` of an inline table; a missing or
/// invalid key is reported under `item_path`.
///
/// `table` is the inline table, `key` the key read from it, `item_path`
/// the dotted path of the table used in diagnostics and `diags` collects
/// the diagnostics.
pub fn table_index(
    table: &Table,
    key: &str,
    item_path: &str,
    diags: &mut Vec<Diag>,
) -> Option<usize> {
    match table.get(key) {
        Some(Value::Integer(n)) if *n >= 0 => Some(*n as usize),
        Some(other) => {
            diags.push(Diag::nowhere(
                &join_path(item_path, key),
                format!("expected integer, found {}", other.type_name()),
            ));
            None
        }
        None => {
            diags.push(Diag::nowhere(
                &join_path(item_path, key),
                "missing required key",
            ));
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::toml::parse;

    /// The entry named `key` of a small document.
    fn entry_of(text: &str, key: &str) -> Entry {
        parse(text)
            .unwrap()
            .entry(key)
            .cloned()
            .expect("the key is present")
    }

    /// An integer literal reads as a float; a string is rejected.
    #[test]
    fn float_value_accepts_an_integer_literal_and_rejects_a_string() {
        let mut diags = Vec::new();
        let entry = entry_of("a = 3\n", "a");
        assert_eq!(float_value(&entry, "a", &mut diags), Some(3.0));
        let entry = entry_of("a = \"x\"\n", "a");
        assert_eq!(float_value(&entry, "a", &mut diags), None);
        assert_eq!(
            diags,
            vec![Diag::at("a", 1, "expected float, found string")]
        );
    }

    /// A non-finite float, which only a hand-built tree can hold, is
    /// rejected.
    #[test]
    fn float_value_rejects_non_finite() {
        for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let entry = Entry {
                key: "a".to_string(),
                line: 4,
                value: Value::Float(x),
            };
            let mut diags = Vec::new();
            assert_eq!(float_value(&entry, "a", &mut diags), None);
            assert_eq!(diags.len(), 1);
            assert_eq!(diags[0].path, "a");
            assert_eq!(diags[0].line, Some(4));
            assert_eq!(
                diags[0].message,
                format!("expected a finite float, found {x}")
            );
        }
        let entry = Entry {
            key: "a".to_string(),
            line: 4,
            value: Value::Float(f64::NAN),
        };
        let mut diags = Vec::new();
        assert_eq!(float_value(&entry, "a", &mut diags), None);
        assert_eq!(diags[0].message, "expected a finite float, found NaN");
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
    fn integer_in_range() {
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

    /// Both take a positive fraction; `unit_fraction` stops at 1, and
    /// `positive_float` rejects 0.
    #[test]
    fn positive_float_and_unit_fraction() {
        let mut diags = Vec::new();
        let entry = entry_of("a = 0.5\n", "a");
        assert_eq!(positive_float(&entry, "a", &mut diags), Some(0.5));
        assert_eq!(unit_fraction(&entry, "a", &mut diags), Some(0.5));
        let entry = entry_of("a = 0.0\n", "a");
        assert_eq!(positive_float(&entry, "a", &mut diags), None);
        assert_eq!(unit_fraction(&entry, "a", &mut diags), None);
        let entry = entry_of("a = 1.5\n", "a");
        assert_eq!(positive_float(&entry, "a", &mut diags), Some(1.5));
        assert_eq!(unit_fraction(&entry, "a", &mut diags), None);
        let entry = entry_of("a = -1.0\n", "a");
        assert_eq!(positive_float(&entry, "a", &mut diags), None);
        assert_eq!(
            diags.last().map(|d| d.message.as_str()),
            Some("expected a float > 0, found -1")
        );
    }

    /// An even integer of at least the bound is accepted; an odd one is
    /// rejected.
    #[test]
    fn even_integer() {
        let mut diags = Vec::new();
        let entry = entry_of("a = 4\n", "a");
        assert_eq!(super::even_integer(&entry, "a", 2, &mut diags), Some(4));
        let entry = entry_of("a = 3\n", "a");
        assert_eq!(super::even_integer(&entry, "a", 2, &mut diags), None);
        assert_eq!(diags[0].message, "expected an even integer >= 2, found 3");
    }

    /// A name is resolved through the closure; an unknown name is
    /// rejected.
    #[test]
    fn named_value() {
        let from_name = |name: &str| match name {
            "a" => Some(1),
            "b" => Some(2),
            _ => None,
        };
        let mut diags = Vec::new();
        let entry = entry_of("k = \"b\"\n", "k");
        assert_eq!(
            super::named_value(&entry, "k", &mut diags, "a, b", from_name),
            Some(2)
        );
        let entry = entry_of("k = \"c\"\n", "k");
        assert_eq!(
            super::named_value(&entry, "k", &mut diags, "a, b", from_name),
            None
        );
        assert_eq!(diags[0].message, "expected one of a, b, found \"c\"");
    }

    /// A string among the names is accepted; another string is rejected.
    #[test]
    fn name_value() {
        let mut diags = Vec::new();
        let entry = entry_of("k = \"x\"\n", "k");
        let got = super::name_value(&entry, "k", &["x", "y"], &mut diags);
        assert_eq!(got.as_deref(), Some("x"));
        let entry = entry_of("k = \"z\"\n", "k");
        assert_eq!(
            super::name_value(&entry, "k", &["x", "y"], &mut diags),
            None
        );
        assert_eq!(diags[0].message, "expected one of x, y, found \"z\"");
    }

    /// Arrays of numbers; a scalar becomes one entry; a string element is
    /// recorded under the path of the element.
    #[test]
    fn float_array_and_scalar_or_array() {
        let mut diags = Vec::new();
        // the parser rejects mixed arrays; a tree built by hand may hold one
        let entry = Entry {
            key: "a".to_string(),
            line: 1,
            value: Value::Array(vec![Value::Integer(1), Value::Float(2.5)]),
        };
        assert_eq!(float_array(&entry, "a", &mut diags), Some(vec![1.0, 2.5]));
        assert_eq!(
            scalar_or_array(&entry, "a", &mut diags),
            Some(vec![1.0, 2.5])
        );
        let entry = entry_of("a = 3\n", "a");
        assert_eq!(scalar_or_array(&entry, "a", &mut diags), Some(vec![3.0]));
        let entry = entry_of("a = [\"a\"]\n", "a");
        assert_eq!(scalar_or_array(&entry, "a", &mut diags), None);
        assert_eq!(
            diags,
            vec![Diag::nowhere("a.0", "expected float, found string")]
        );
    }

    /// The four integer arrays, with their lower bounds and the empty
    /// array.
    #[test]
    fn index_array_integer_vector_and_variants() {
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
        assert_eq!(integer_vector(&entry, "a", &mut diags), Some(vec![-1, 2]));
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

    /// Rows may differ in length; an element that is not an array is
    /// recorded under `path.k`.
    #[test]
    fn float_matrix() {
        let mut diags = Vec::new();
        let entry = entry_of("a = [[1, 2], [3]]\n", "a");
        assert_eq!(
            super::float_matrix(&entry, "a", &mut diags),
            Some(vec![vec![1.0, 2.0], vec![3.0]])
        );
        let entry = entry_of("a = [1]\n", "a");
        assert_eq!(super::float_matrix(&entry, "a", &mut diags), None);
        assert_eq!(
            diags,
            vec![Diag::nowhere("a.0", "expected array, found integer")]
        );
    }

    /// The index of an inline table; a missing key and a float are recorded
    /// under `item_path.key`.
    #[test]
    fn table_index() {
        let mut diags = Vec::new();
        let root = parse("t = { i = 2 }\n").unwrap();
        let table = root.entry("t").unwrap().value.as_table().unwrap();
        assert_eq!(super::table_index(table, "i", "t", &mut diags), Some(2));
        assert_eq!(super::table_index(table, "j", "t", &mut diags), None);
        assert_eq!(diags[0].path, "t.j");
        assert_eq!(diags[0].message, "missing required key");
        let root = parse("t = { i = 2.5 }\n").unwrap();
        let table = root.entry("t").unwrap().value.as_table().unwrap();
        assert_eq!(super::table_index(table, "i", "t", &mut diags), None);
        assert_eq!(diags[1].path, "t.i");
        assert_eq!(diags[1].message, "expected integer, found float");
    }

    /// A diagnostic names the key and its 1-based line.
    #[test]
    fn diagnostics_carry_path_and_line() {
        let entry = entry_of("a = \"x\"\n", "a");
        let mut diags = Vec::new();
        assert_eq!(float_value(&entry, "a", &mut diags), None);
        assert_eq!(
            diags,
            vec![Diag {
                path: "a".into(),
                line: Some(1),
                message: "expected float, found string".into(),
            }]
        );
    }
}
