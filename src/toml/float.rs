//
// Project : Fir (西湖)
// File    : src/toml/float.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : typed accessors for floats and float arrays
//

use crate::toml::{Diagnostic, Entry, Value};

use crate::toml::join_path;

/// The value of a float field; an integer literal is accepted.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
///
/// A non-finite float is rejected: the parser never produces one, but a
/// value tree built by hand may hold it.
pub fn float_value(entry: &Entry, path: &str, diags: &mut Vec<Diagnostic>) -> Option<f64> {
    match entry.value {
        Value::Float(x) if x.is_finite() => Some(x),
        Value::Float(x) => {
            diags.push(Diagnostic::at(
                path,
                entry.line,
                format!("expected a finite float, found {x}"),
            ));
            None
        }
        Value::Integer(n) => Some(n as f64),
        _ => {
            diags.push(Diagnostic::at(
                path,
                entry.line,
                format!("expected float, found {}", entry.value.type_name()),
            ));
            None
        }
    }
}

/// An array of floats (integers accepted); `None` when not an array or an
/// element is invalid. As in `float_value`, a non-finite float is invalid.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
pub fn float_array(entry: &Entry, path: &str, diags: &mut Vec<Diagnostic>) -> Option<Vec<f64>> {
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
            Value::Float(x) if x.is_finite() => out.push(*x),
            Value::Float(x) => {
                diags.push(Diagnostic::without_line(
                    &join_path(path, &k.to_string()),
                    format!("expected a finite float, found {x}"),
                ));
                ok = false;
            }
            Value::Integer(n) => out.push(*n as f64),
            other => {
                diags.push(Diagnostic::without_line(
                    &join_path(path, &k.to_string()),
                    format!("expected float, found {}", other.type_name()),
                ));
                ok = false;
            }
        }
    }
    ok.then_some(out)
}

/// An array of arrays of floats (integers accepted); `None` when not an
/// array of arrays or an element is invalid. The rows may differ in
/// length; a non-finite float is invalid, as in `float_value`.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
pub fn float_matrix(
    entry: &Entry,
    path: &str,
    diags: &mut Vec<Diagnostic>,
) -> Option<Vec<Vec<f64>>> {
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
        let Value::Array(row) = item else {
            diags.push(Diagnostic::without_line(
                &join_path(path, &k.to_string()),
                format!("expected array, found {}", item.type_name()),
            ));
            ok = false;
            continue;
        };
        let mut values = Vec::with_capacity(row.len());
        for (l, x) in row.iter().enumerate() {
            match x {
                Value::Float(x) if x.is_finite() => values.push(*x),
                Value::Float(x) => {
                    diags.push(Diagnostic::without_line(
                        &join_path(&join_path(path, &k.to_string()), &l.to_string()),
                        format!("expected a finite float, found {x}"),
                    ));
                    ok = false;
                }
                Value::Integer(n) => values.push(*n as f64),
                other => {
                    diags.push(Diagnostic::without_line(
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

/// A float or an array of floats (integers accepted): a scalar becomes a
/// list of one entry; `None` when not a number or an array, or when an
/// element is invalid.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
pub fn float_scalar_or_array(
    entry: &Entry,
    path: &str,
    diags: &mut Vec<Diagnostic>,
) -> Option<Vec<f64>> {
    match entry.value {
        Value::Float(_) | Value::Integer(_) => float_value(entry, path, diags).map(|x| vec![x]),
        Value::Array(_) => float_array(entry, path, diags),
        _ => {
            diags.push(Diagnostic::at(
                path,
                entry.line,
                format!("expected float or array, found {}", entry.value.type_name()),
            ));
            None
        }
    }
}

/// A float `> 0`; an integer literal is accepted.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
pub fn positive_float(entry: &Entry, path: &str, diags: &mut Vec<Diagnostic>) -> Option<f64> {
    let x = float_value(entry, path, diags)?;
    if x <= 0.0 {
        diags.push(Diagnostic::at(
            path,
            entry.line,
            format!("expected a float > 0, found {x}"),
        ));
        return None;
    }
    Some(x)
}

/// A float in `(0, 1]`; an integer literal is accepted.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics and `diags` collects the diagnostics.
pub fn positive_fraction(entry: &Entry, path: &str, diags: &mut Vec<Diagnostic>) -> Option<f64> {
    let x = float_value(entry, path, diags)?;
    if !(0.0 < x && x <= 1.0) {
        diags.push(Diagnostic::at(
            path,
            entry.line,
            format!("expected a float in (0, 1], found {x}"),
        ));
        return None;
    }
    Some(x)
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
            vec![Diagnostic::at("a", 1, "expected float, found string")]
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
            float_scalar_or_array(&entry, "a", &mut diags),
            Some(vec![1.0, 2.5])
        );
        let entry = entry_of("a = 3\n", "a");
        assert_eq!(
            float_scalar_or_array(&entry, "a", &mut diags),
            Some(vec![3.0])
        );
        let entry = entry_of("a = [\"a\"]\n", "a");
        assert_eq!(float_scalar_or_array(&entry, "a", &mut diags), None);
        assert_eq!(
            diags,
            vec![Diagnostic::without_line(
                "a.0",
                "expected float, found string"
            )]
        );
    }

    /// Rows may differ in length; an element that is not an array is
    /// recorded under `path.k`.
    #[test]
    fn float_matrix_accepts_rows_of_different_lengths() {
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
            vec![Diagnostic::without_line(
                "a.0",
                "expected array, found integer"
            )]
        );
    }

    /// A non-finite float is rejected in an array, as in `float_value`.
    #[test]
    fn float_array_rejects_non_finite_elements() {
        let entry = Entry {
            key: "a".to_string(),
            line: 1,
            value: Value::Array(vec![Value::Float(1.0), Value::Float(f64::NAN)]),
        };
        let mut diags = Vec::new();
        assert_eq!(float_array(&entry, "a", &mut diags), None);
        assert_eq!(
            diags,
            vec![Diagnostic::without_line(
                "a.1",
                "expected a finite float, found NaN"
            )]
        );
        let entry = Entry {
            key: "a".to_string(),
            line: 1,
            value: Value::Array(vec![Value::Array(vec![Value::Float(f64::INFINITY)])]),
        };
        let mut diags = Vec::new();
        assert_eq!(super::float_matrix(&entry, "a", &mut diags), None);
        assert_eq!(
            diags,
            vec![Diagnostic::without_line(
                "a.0.0",
                "expected a finite float, found inf"
            )]
        );
    }

    /// Both take a positive fraction; `positive_fraction` stops at 1, and
    /// `positive_float` rejects 0.
    #[test]
    fn positive_float_and_positive_fraction_check_their_bounds() {
        let mut diags = Vec::new();
        let entry = entry_of("a = 0.5\n", "a");
        assert_eq!(positive_float(&entry, "a", &mut diags), Some(0.5));
        assert_eq!(positive_fraction(&entry, "a", &mut diags), Some(0.5));
        let entry = entry_of("a = 0.0\n", "a");
        assert_eq!(positive_float(&entry, "a", &mut diags), None);
        assert_eq!(positive_fraction(&entry, "a", &mut diags), None);
        let entry = entry_of("a = 1.5\n", "a");
        assert_eq!(positive_float(&entry, "a", &mut diags), Some(1.5));
        assert_eq!(positive_fraction(&entry, "a", &mut diags), None);
        let entry = entry_of("a = -1.0\n", "a");
        assert_eq!(positive_float(&entry, "a", &mut diags), None);
        assert_eq!(
            diags.last().map(|d| d.message.as_str()),
            Some("expected a float > 0, found -1")
        );
    }

    /// A diagnostic names the key and its 1-based line.
    #[test]
    fn the_float_accessors_name_the_key_and_its_line() {
        let entry = entry_of("a = \"x\"\n", "a");
        let mut diags = Vec::new();
        assert_eq!(float_value(&entry, "a", &mut diags), None);
        assert_eq!(
            diags,
            vec![Diagnostic {
                path: "a".into(),
                line: Some(1),
                message: "expected float, found string".into(),
            }]
        );
    }
}
