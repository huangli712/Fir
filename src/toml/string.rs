//
// Project : Fir (西湖)
// File    : src/toml/string.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : typed accessors for named strings
//

use crate::toml::{Diagnostic, Entry, Value};

/// The value of a field naming one of `names`: the string is looked up
/// by `from_name`.
///
/// `entry` holds the value, `path` is the dotted key path used in
/// diagnostics, `diags` collects the diagnostics, `names` lists the
/// accepted names in the message of a problem and `from_name` maps an
/// accepted name to its value.
pub fn value_from_name<T>(
    entry: &Entry,
    path: &str,
    diags: &mut Vec<Diagnostic>,
    names: &str,
    from_name: impl Fn(&str) -> Option<T>,
) -> Option<T> {
    let Value::String(name) = &entry.value else {
        diags.push(Diagnostic::at(
            path,
            entry.line,
            format!("expected string, found {}", entry.value.type_name()),
        ));
        return None;
    };
    from_name(name).or_else(|| {
        diags.push(Diagnostic::at(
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
pub fn one_of_names(
    entry: &Entry,
    path: &str,
    names: &[&str],
    diags: &mut Vec<Diagnostic>,
) -> Option<String> {
    let Value::String(s) = &entry.value else {
        diags.push(Diagnostic::at(
            path,
            entry.line,
            format!("expected string, found {}", entry.value.type_name()),
        ));
        return None;
    };
    if names.contains(&s.as_str()) {
        Some(s.clone())
    } else {
        diags.push(Diagnostic::at(
            path,
            entry.line,
            format!("expected one of {}, found \"{s}\"", names.join(", ")),
        ));
        None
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
            .get_entry(key)
            .cloned()
            .expect("the key is present")
    }

    /// A name is resolved through the closure; an unknown name is
    /// rejected.
    #[test]
    fn value_from_name_resolves_the_name_and_rejects_an_unknown_one() {
        let from_name = |name: &str| match name {
            "a" => Some(1),
            "b" => Some(2),
            _ => None,
        };
        let mut diags = Vec::new();
        let entry = entry_of("k = \"b\"\n", "k");
        assert_eq!(
            super::value_from_name(&entry, "k", &mut diags, "a, b", from_name),
            Some(2)
        );
        let entry = entry_of("k = \"c\"\n", "k");
        assert_eq!(
            super::value_from_name(&entry, "k", &mut diags, "a, b", from_name),
            None
        );
        assert_eq!(diags[0].message, "expected one of a, b, found \"c\"");
    }

    /// A string among the names is accepted; another string is rejected.
    #[test]
    fn one_of_names_accepts_a_name_and_rejects_another_string() {
        let mut diags = Vec::new();
        let entry = entry_of("k = \"x\"\n", "k");
        let got = super::one_of_names(&entry, "k", &["x", "y"], &mut diags);
        assert_eq!(got.as_deref(), Some("x"));
        let entry = entry_of("k = \"z\"\n", "k");
        assert_eq!(
            super::one_of_names(&entry, "k", &["x", "y"], &mut diags),
            None
        );
        assert_eq!(diags[0].message, "expected one of x, y, found \"z\"");
    }
}
