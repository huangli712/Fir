//
// Project : Fir (西湖)
// File    : src/toml/parser.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : the TOML-subset parser
//

use std::mem::discriminant;

use crate::toml::{Diagnostic, Origin, Table, Value};

use crate::toml::dotted::insert_dotted;
use crate::toml::header::{open_array_table, open_table, table_at};
use crate::toml::join_path;

/// Character-level parser of a configuration document.
struct Parser {
    /// The characters of the document.
    chars: Vec<char>,

    /// Index of the next character in `chars`.
    pos: usize,

    /// 1-based line of `chars[pos]`.
    line: usize,
}

impl Parser {
    /// Starts at the first character of `text`, on line 1.
    fn new(text: &str) -> Self {
        Parser {
            chars: text.chars().collect(),
            pos: 0,
            line: 1,
        }
    }

    // --- characters ---

    /// The next character, `None` at the end of the document.
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    /// Consumes the next character and counts a newline.
    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
        }
        Some(c)
    }

    /// A diagnostic at the current line.
    ///
    /// `path` is the dotted key path and `message` the description.
    fn err(&self, path: &str, message: impl Into<String>) -> Diagnostic {
        Diagnostic::at(path, self.line, message)
    }

    /// Skips spaces, tabs and carriage returns.
    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t' | '\r')) {
            self.pos += 1;
        }
    }

    /// Skips a comment up to, not including, the newline.
    fn skip_comment(&mut self) {
        while !matches!(self.peek(), None | Some('\n')) {
            self.pos += 1;
        }
    }

    /// Whitespace, newlines and comments between statements.
    fn skip_blank(&mut self) {
        loop {
            self.skip_ws();
            match self.peek() {
                Some('#') => self.skip_comment(),
                Some('\n') => {
                    self.pos += 1;
                    self.line += 1;
                }
                _ => break,
            }
        }
    }

    /// Consumes `wanted`, or reports the character found instead.
    ///
    /// `wanted` is the expected character and `path` the dotted key path used
    /// in the diagnostic.
    fn expect(&mut self, wanted: char, path: &str) -> Result<(), Diagnostic> {
        match self.peek() {
            Some(c) if c == wanted => {
                self.bump();
                Ok(())
            }
            Some(c) => Err(self.err(path, format!("expected `{wanted}`, found `{}`", shown(c)))),
            None => Err(self.err(path, format!("expected `{wanted}`, found end of file"))),
        }
    }

    /// End of a statement: whitespace, an optional comment, a newline or EOF.
    ///
    /// `path` is the dotted key path used in the diagnostic.
    fn end_of_line(&mut self, path: &str) -> Result<(), Diagnostic> {
        self.skip_ws();
        if self.peek() == Some('#') {
            self.skip_comment();
        }
        match self.peek() {
            None | Some('\n') => Ok(()),
            Some(c) => Err(self.err(path, format!("expected end of line, found `{}`", shown(c)))),
        }
    }

    // --- grammar ---

    /// Parses the whole document into its root table.
    fn document(&mut self) -> Result<Table, Diagnostic> {
        let mut root = Table::new(Origin::Implicit);
        let mut current: Vec<String> = Vec::new();
        loop {
            self.skip_blank();
            if self.peek().is_none() {
                return Ok(root);
            }
            let line = self.line;
            if self.peek() == Some('[') {
                self.bump();
                let is_array = self.peek() == Some('[');
                if is_array {
                    self.bump();
                }
                self.skip_ws();
                let path = self.key_path()?;
                let name = path.join(".");
                self.skip_ws();
                self.expect(']', &name)?;
                if is_array {
                    self.expect(']', &name)?;
                }
                self.end_of_line(&name)?;
                if is_array {
                    open_array_table(&mut root, &path, line)?;
                } else {
                    open_table(&mut root, &path, line)?;
                }
                current = path;
            } else {
                let prefix = current.join(".");
                let (keys, value) = self.key_value(&prefix)?;
                self.end_of_line(&join_path(&prefix, &keys.join(".")))?;
                let table = table_at(&mut root, &current);
                insert_dotted(table, &keys, value, line, &prefix)?;
            }
        }
    }

    /// Dotted key path; every segment is a bare key.
    fn key_path(&mut self) -> Result<Vec<String>, Diagnostic> {
        let mut keys = vec![self.bare_key()?];
        loop {
            self.skip_ws();
            if self.peek() != Some('.') {
                return Ok(keys);
            }
            self.bump();
            self.skip_ws();
            keys.push(self.bare_key()?);
        }
    }

    /// A bare key: ASCII letters, digits, `-` and `_`; quotes are rejected.
    fn bare_key(&mut self) -> Result<String, Diagnostic> {
        let is_key_char = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
        match self.peek() {
            Some('"') | Some('\'') => Err(self.err("", "quoted keys are not supported")),
            Some(c) if is_key_char(c) => {
                let mut key = String::new();
                while let Some(c) = self.peek().filter(|c| is_key_char(*c)) {
                    key.push(c);
                    self.pos += 1;
                }
                Ok(key)
            }
            Some(c) => Err(self.err("", format!("expected a key, found `{}`", shown(c)))),
            None => Err(self.err("", "expected a key, found end of file")),
        }
    }

    /// `key = value` with a dotted key; `prefix` names the enclosing table.
    fn key_value(&mut self, prefix: &str) -> Result<(Vec<String>, Value), Diagnostic> {
        let keys = self.key_path()?;
        let name = join_path(prefix, &keys.join("."));
        self.skip_ws();
        self.expect('=', &name)?;
        self.skip_ws();
        let value = self.value(&name)?;
        Ok((keys, value))
    }

    /// A value: basic string, inline table, array, boolean or number.
    ///
    /// `path` is the dotted key path used in diagnostics.
    fn value(&mut self, path: &str) -> Result<Value, Diagnostic> {
        match self.peek() {
            Some('"') => Ok(Value::String(self.string(path)?)),
            Some('{') => self.inline_table(path),
            Some('[') => self.array(path),
            Some('t' | 'f') => self.boolean(path),
            Some(c) if c.is_ascii_digit() || matches!(c, '-' | '+') => self.number(path),
            Some('\'') => Err(self.err(path, "literal strings are not supported")),
            Some(c) => Err(self.err(path, format!("expected a value, found `{}`", shown(c)))),
            None => Err(self.err(path, "expected a value, found end of file")),
        }
    }

    /// A basic string; the escapes `\\`, `\"`, `\n`, `\t` and `\r` are decoded,
    /// and a newline or the end of the document means it is unterminated.
    ///
    /// `path` is the dotted key path used in diagnostics.
    fn string(&mut self, path: &str) -> Result<String, Diagnostic> {
        self.pos += 1;
        let mut out = String::new();
        loop {
            match self.bump() {
                None | Some('\n') => return Err(self.err(path, "unterminated string")),
                Some('"') => return Ok(out),
                Some('\\') => {
                    let decoded = match self.bump() {
                        Some('\\') => '\\',
                        Some('"') => '"',
                        Some('n') => '\n',
                        Some('t') => '\t',
                        Some('r') => '\r',
                        Some(c) => {
                            return Err(
                                self.err(path, format!("unsupported escape `\\{}`", shown(c)))
                            );
                        }
                        None => return Err(self.err(path, "unterminated string")),
                    };
                    out.push(decoded);
                }
                Some(c) => out.push(c),
            }
        }
    }

    /// `true` or `false`, read from the word ahead.
    ///
    /// `path` is the dotted key path used in diagnostics.
    fn boolean(&mut self, path: &str) -> Result<Value, Diagnostic> {
        let mut word = String::new();
        while let Some(c) = self
            .peek()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        {
            word.push(c);
            self.pos += 1;
        }
        match word.as_str() {
            "true" => Ok(Value::Boolean(true)),
            "false" => Ok(Value::Boolean(false)),
            other => Err(self.err(path, format!("invalid value `{other}`"))),
        }
    }

    /// A decimal integer or float, read from the token ahead.
    ///
    /// `path` is the dotted key path used in diagnostics.
    fn number(&mut self, path: &str) -> Result<Value, Diagnostic> {
        let mut token = String::new();
        while let Some(c) = self
            .peek()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '+' | '-' | '_'))
        {
            token.push(c);
            self.pos += 1;
        }
        parse_number(&token).ok_or_else(|| self.err(path, format!("invalid number `{token}`")))
    }

    /// A single-line array; the elements share one type and a trailing comma
    /// is allowed.
    ///
    /// `path` is the dotted key path used in diagnostics.
    fn array(&mut self, path: &str) -> Result<Value, Diagnostic> {
        self.pos += 1;
        let mut items: Vec<Value> = Vec::new();
        loop {
            self.skip_ws();
            match self.peek() {
                Some(']') => {
                    self.pos += 1;
                    return Ok(Value::Array(items));
                }
                Some('\n') => return Err(self.err(path, "multi-line arrays are not supported")),
                _ => {}
            }
            let item = self.value(path)?;
            if let Some(first) = items.first()
                && discriminant(first) != discriminant(&item)
            {
                return Err(self.err(
                    path,
                    format!(
                        "array elements must have the same type, found {} and {}",
                        first.type_name(),
                        item.type_name()
                    ),
                ));
            }
            items.push(item);
            self.skip_ws();
            match self.peek() {
                Some(',') => self.pos += 1,
                Some(']') => {
                    self.pos += 1;
                    return Ok(Value::Array(items));
                }
                Some('\n') => return Err(self.err(path, "multi-line arrays are not supported")),
                Some(c) => {
                    return Err(
                        self.err(path, format!("expected `,` or `]`, found `{}`", shown(c)))
                    );
                }
                None => return Err(self.err(path, "expected `,` or `]`, found end of file")),
            }
        }
    }

    /// A single-line inline table; a trailing comma is allowed.
    ///
    /// `path` is the dotted key path used in diagnostics.
    fn inline_table(&mut self, path: &str) -> Result<Value, Diagnostic> {
        self.pos += 1;
        let mut table = Table::new(Origin::Inline);
        loop {
            self.skip_ws();
            match self.peek() {
                Some('}') => {
                    self.pos += 1;
                    return Ok(Value::Table(table));
                }
                Some('\n') => {
                    return Err(self.err(path, "multi-line inline tables are not supported"));
                }
                _ => {}
            }
            let line = self.line;
            let (keys, value) = self.key_value(path)?;
            insert_dotted(&mut table, &keys, value, line, path)?;
            self.skip_ws();
            match self.peek() {
                Some(',') => self.pos += 1,
                Some('}') => {
                    self.pos += 1;
                    return Ok(Value::Table(table));
                }
                Some('\n') => {
                    return Err(self.err(path, "multi-line inline tables are not supported"));
                }
                Some(c) => {
                    return Err(
                        self.err(path, format!("expected `,` or `}}`, found `{}`", shown(c)))
                    );
                }
                None => return Err(self.err(path, "expected `,` or `}`, found end of file")),
            }
        }
    }
}

/// Parses a configuration document into its root table.
///
/// `text` is the document to parse.
///
/// Supported: `[a]` and `[a.b]` headers, dotted keys, `#` comments, basic
/// strings, decimal integers and floats, booleans, single-line arrays,
/// inline tables and arrays of tables `[[a]]`.
///
/// # Errors
///
/// Returns a diagnostic when the document violates the supported syntax or
/// defines a key or a table twice. Every diagnostic carries the 1-based
/// source line; the path names the key being defined when known.
pub fn parse(text: &str) -> Result<Table, Diagnostic> {
    Parser::new(text).document()
}

/// Validates the TOML-subset number syntax and converts a token.
///
/// `token` is the number token, without surrounding whitespace.
fn parse_number(token: &str) -> Option<Value> {
    let body = token.strip_prefix(['+', '-']).unwrap_or(token);
    let is_float = body.contains(['.', 'e', 'E']);
    let (mantissa, exponent) = match body.find(['e', 'E']) {
        Some(i) => (&body[..i], Some(&body[i + 1..])),
        None => (body, None),
    };
    let (int_part, frac_part) = match mantissa.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (mantissa, None),
    };
    let digits_ok = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let no_leading_zero = |s: &str| s == "0" || !s.starts_with('0');
    if !digits_ok(int_part) || !no_leading_zero(int_part) {
        return None;
    }
    if frac_part.is_some_and(|frac| !digits_ok(frac)) {
        return None;
    }
    if let Some(exp) = exponent {
        let exp_digits = exp.strip_prefix(['+', '-']).unwrap_or(exp);
        if !digits_ok(exp_digits) {
            return None;
        }
    }
    if is_float {
        let x: f64 = token.parse().ok()?;
        x.is_finite().then_some(Value::Float(x))
    } else {
        token.parse::<i64>().ok().map(Value::Integer)
    }
}

/// `c` written for a diagnostic, with a control character escaped (`\n` for
/// a newline) so that the message stays on one line.
///
/// `c` is the character to write.
fn shown(c: char) -> String {
    if c.is_control() {
        c.escape_default().collect()
    } else {
        c.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Value at `path` of a document that must parse.
    fn value_of(text: &str, path: &[&str]) -> Value {
        parse(text).unwrap().lookup(path).cloned().unwrap()
    }

    /// Diagnostic of a document that must fail.
    fn error_of(text: &str) -> Diagnostic {
        parse(text).unwrap_err()
    }

    /// Table at `path` of a document that must parse.
    fn table_of(text: &str, path: &[&str]) -> Table {
        value_of(text, path).as_table().cloned().unwrap()
    }

    // --- syntax ---

    /// Root keys and nested headers land in their tables.
    #[test]
    fn parse_puts_root_keys_and_nested_headers_in_their_tables() {
        let text = "root = 1\n[a]\nx = 2\n[a.b]\ny = 3\n";
        assert_eq!(value_of(text, &["root"]), Value::Integer(1));
        assert_eq!(value_of(text, &["a", "x"]), Value::Integer(2));
        assert_eq!(value_of(text, &["a", "b", "y"]), Value::Integer(3));
    }

    /// A sub-table header may precede the header of its parent.
    #[test]
    fn parse_allows_a_sub_table_before_its_parent() {
        let text = "[a.b]\nx = 1\n[a]\ny = 2\n";
        assert_eq!(value_of(text, &["a", "b", "x"]), Value::Integer(1));
        assert_eq!(value_of(text, &["a", "y"]), Value::Integer(2));
        assert_eq!(table_of(text, &["a"]).origin, Origin::Header);
    }

    /// Dotted keys build nested tables of `DottedKey` origin.
    #[test]
    fn parse_builds_nested_tables_from_dotted_keys() {
        let text = "a.b.c = 1\na.b.d = 2\na.e = 3\n";
        assert_eq!(value_of(text, &["a", "b", "c"]), Value::Integer(1));
        assert_eq!(value_of(text, &["a", "b", "d"]), Value::Integer(2));
        assert_eq!(value_of(text, &["a", "e"]), Value::Integer(3));
        assert_eq!(table_of(text, &["a"]).origin, Origin::DottedKey);
    }

    /// A dotted key inside a header builds its table below the header.
    #[test]
    fn parse_builds_the_table_of_a_dotted_key_below_its_header() {
        let text = "[t]\na.b = 1\n";
        assert_eq!(value_of(text, &["t", "a", "b"]), Value::Integer(1));
        assert_eq!(table_of(text, &["t", "a"]).origin, Origin::DottedKey);
    }

    /// Leading, trailing and indented comments are skipped; a hash inside a
    /// string stays.
    #[test]
    fn parse_skips_comments_everywhere() {
        let text = "# lead\na = 1 # trailing\n\t# indented\nb = \"x#y\"  # hash inside string\n";
        assert_eq!(value_of(text, &["a"]), Value::Integer(1));
        assert_eq!(value_of(text, &["b"]), Value::String("x#y".to_string()));
    }

    /// The basic string escapes are decoded.
    #[test]
    fn parse_decodes_the_basic_string_escapes() {
        let text = r#"s = "a\\b\"c\nd\te\rf""#;
        assert_eq!(
            value_of(text, &["s"]),
            Value::String("a\\b\"c\nd\te\rf".to_string())
        );
    }

    /// Integers, with their sign, parse up to the `i64` bounds.
    #[test]
    fn parse_integers_up_to_the_i64_bounds() {
        let cases = [
            ("0", 0),
            ("-0", 0),
            ("+7", 7),
            ("12345", 12345),
            ("-9223372036854775808", i64::MIN),
        ];
        for (text, expected) in cases {
            assert_eq!(
                value_of(&format!("a = {text}\n"), &["a"]),
                Value::Integer(expected)
            );
        }
    }

    /// Floats parse in every decimal and exponent spelling.
    #[test]
    fn parse_floats_in_every_spelling() {
        let cases = [
            ("1.0", 1.0),
            ("-2.5", -2.5),
            ("+0.5", 0.5),
            ("1e5", 1e5),
            ("1E5", 1e5),
            ("1.5E-3", 1.5e-3),
            ("1e+02", 100.0),
            ("0.0", 0.0),
            ("1e01", 10.0),
        ];
        for (text, expected) in cases {
            assert_eq!(
                value_of(&format!("a = {text}\n"), &["a"]),
                Value::Float(expected)
            );
        }
    }

    /// `true` and `false` parse.
    #[test]
    fn parse_booleans() {
        assert_eq!(value_of("a = true\n", &["a"]), Value::Boolean(true));
        assert_eq!(value_of("a = false\n", &["a"]), Value::Boolean(false));
    }

    /// Single-line arrays parse: empty, nested, of strings, and with a
    /// trailing comma.
    #[test]
    fn parse_single_line_arrays() {
        let text = r#"a = [1, 2, 3]
b = []
c = [1, 2,]
d = [[1, 2], [3]]
e = ["x", "y"]
f = [ 1 , 2 ]
"#;
        let list = |path: &[&str]| match value_of(text, path) {
            Value::Array(items) => items,
            other => panic!("{other:?} is not an array"),
        };
        assert_eq!(
            list(&["a"]),
            vec![Value::Integer(1), Value::Integer(2), Value::Integer(3)]
        );
        assert!(list(&["b"]).is_empty());
        assert_eq!(list(&["c"]).len(), 2);
        assert_eq!(list(&["d"]).len(), 2);
        assert_eq!(
            list(&["e"]),
            vec![
                Value::String("x".to_string()),
                Value::String("y".to_string())
            ]
        );
        assert_eq!(list(&["f"]).len(), 2);
    }

    /// Inline tables parse: empty, with a trailing comma, and with dotted keys.
    #[test]
    fn parse_inline_tables() {
        let text = "a = {b = 1, c = \"x\"}\nd = {e = 2,}\nf = {}\ng = {h.i = 3}\n";
        assert_eq!(value_of(text, &["a", "b"]), Value::Integer(1));
        assert_eq!(value_of(text, &["a", "c"]), Value::String("x".to_string()));
        assert_eq!(table_of(text, &["a"]).origin, Origin::Inline);
        assert_eq!(value_of(text, &["d", "e"]), Value::Integer(2));
        assert!(table_of(text, &["f"]).is_empty());
        assert_eq!(value_of(text, &["g", "h", "i"]), Value::Integer(3));
    }

    /// `[[a]]` appends elements, and a header goes into the last one.
    #[test]
    fn parse_arrays_of_tables() {
        let text = "[[a]]\nx = 1\n[[a]]\nx = 2\n[a.b]\ny = 3\n[[c.d]]\nz = 4\n";
        let items = |path: &[&str]| match value_of(text, path) {
            Value::TableArray(items) => items,
            other => panic!("{other:?} is not an array of tables"),
        };
        assert_eq!(items(&["a"]).len(), 2);
        assert_eq!(items(&["a"])[1].get("x"), Some(&Value::Integer(2)));
        assert_eq!(
            items(&["a"])[1]
                .get("b")
                .and_then(Value::as_table)
                .map(Table::len),
            Some(1)
        );
        assert_eq!(items(&["c", "d"]).len(), 1);
        assert_eq!(items(&["c", "d"])[0].get("z"), Some(&Value::Integer(4)));
    }

    /// A header under an array of tables goes into its last element only.
    #[test]
    fn parse_puts_a_header_into_the_last_array_element() {
        let text = "[[a]]\n[[a]]\n[a.b]\nx = 1\n";
        let a = match value_of(text, &["a"]) {
            Value::TableArray(items) => items,
            other => panic!("{other:?} is not an array of tables"),
        };
        assert_eq!(a[0].get("b"), None);
        assert_eq!(
            a[1].get("b").and_then(Value::as_table).map(Table::len),
            Some(1)
        );
    }

    /// A deeper header may extend the table of a dotted key.
    #[test]
    fn parse_allows_a_sub_table_of_a_dotted_key_table() {
        // `[fruit.apple]` is invalid, but `[fruit.apple.texture]` adds a
        // sub-table
        let text = "[fruit]\napple.color = \"red\"\n[fruit.apple.texture]\nsmooth = true\n";
        assert_eq!(
            value_of(text, &["fruit", "apple", "texture", "smooth"]),
            Value::Boolean(true)
        );
    }

    /// The last statement needs no trailing newline.
    #[test]
    fn parse_accepts_a_last_statement_without_newline() {
        assert_eq!(value_of("a = 1", &["a"]), Value::Integer(1));
        assert_eq!(value_of("[a]\nb = 1", &["a", "b"]), Value::Integer(1));
    }

    /// An empty document, or one of comments only, gives an empty root table.
    #[test]
    fn parse_empty_documents_to_an_empty_table() {
        assert!(parse("").unwrap().is_empty());
        assert!(parse("# nothing here\n\n").unwrap().is_empty());
    }

    /// Bare keys may contain dashes and underscores.
    #[test]
    fn parse_bare_keys_with_dashes_and_underscores() {
        let text = "[hubbard-holstein]\nmy_key-1 = true\n";
        assert_eq!(
            value_of(text, &["hubbard-holstein", "my_key-1"]),
            Value::Boolean(true)
        );
    }

    /// Entries record the 1-based line of their definition.
    #[test]
    fn parse_records_the_source_line_of_an_entry() {
        let root = parse("a = 1\n\n[t]\nb = 2\n").unwrap();
        assert_eq!(root.line_of("a"), 1);
        assert_eq!(root.line_of("t"), 3);
        assert_eq!(table_of("a = 1\n\n[t]\nb = 2\n", &["t"]).line_of("b"), 4);
    }

    // --- errors ---

    /// A table declared twice by header is an error at the second header.
    #[test]
    fn parse_rejects_a_duplicate_table_header() {
        let diag = error_of("[a]\n[a]\n");
        assert_eq!(diag.path, "a");
        assert_eq!(diag.line, Some(2));
    }

    /// A table header cannot follow an array of tables.
    #[test]
    fn parse_rejects_a_table_header_after_an_array_of_tables() {
        let diag = error_of("[[a]]\n[a]\n");
        assert_eq!(diag.path, "a");
        assert_eq!(diag.line, Some(2));
    }

    /// An array of tables cannot follow a table header.
    #[test]
    fn parse_rejects_an_array_of_tables_after_a_table_header() {
        let diag = error_of("[a]\n[[a]]\n");
        assert_eq!(diag.path, "a");
        assert_eq!(diag.line, Some(2));
    }

    /// A header cannot redefine the table of a dotted key.
    #[test]
    fn parse_rejects_a_header_redefining_a_dotted_key_table() {
        let diag = error_of("a.b = 1\n[a]\n");
        assert_eq!(diag.path, "a");
        assert_eq!(diag.line, Some(2));
    }

    /// A nested table declared twice is reported with its full path.
    #[test]
    fn parse_reports_a_duplicate_nested_header_by_its_full_path() {
        let diag = error_of("[a.b]\n[a]\n[a.b]\n");
        assert_eq!(diag.path, "a.b");
        assert_eq!(diag.line, Some(3));
    }

    /// A control character is quoted escaped, so that a diagnostic stays
    /// on one line.
    #[test]
    fn parse_quotes_control_characters_in_diagnostics() {
        let diag = error_of("a =\n");
        assert_eq!(diag.message, "expected a value, found `\\n`");
        let diag = error_of("[a\u{0}]\n");
        assert_eq!(diag.message, "expected `]`, found `\\u{0}`");
        let diag = error_of("a = 1\u{1}\n");
        assert_eq!(diag.message, "expected end of line, found `\\u{1}`");
    }

    /// Integers with leading zeros are rejected.
    #[test]
    fn parse_rejects_integers_with_leading_zeros() {
        for text in ["01", "-01", "+007"] {
            let diag = error_of(&format!("a = {text}\n"));
            assert_eq!(diag.path, "a");
            assert_eq!(diag.line, Some(1));
        }
    }

    /// Malformed numbers are rejected.
    #[test]
    fn parse_rejects_malformed_floats() {
        for text in [
            ".5", "1.", "1.e5", "1.5.", "1e", "1e+", "1e1.5", "01.5", "+-1", "-",
        ] {
            error_of(&format!("a = {text}\n"));
        }
    }

    /// Escapes outside the basic set are rejected.
    #[test]
    fn parse_rejects_unsupported_escapes() {
        let diag = error_of("a = \"\\x41\"\n");
        assert_eq!(diag.path, "a");
        assert_eq!(diag.line, Some(1));
        error_of("a = \"\\'\"\n");
        error_of("a = \"\\u0041\"\n");
    }

    /// Strings without a closing quote are rejected.
    #[test]
    fn parse_rejects_unterminated_strings() {
        error_of("a = \"x\n");
        error_of("a = \"x\\");
    }

    /// Arrays mixing element types are rejected.
    #[test]
    fn parse_rejects_heterogeneous_arrays() {
        error_of("a = [1, \"x\"]\n");
        error_of("a = [1, 2.0]\n");
        error_of("a = [true, 1]\n");
    }

    /// Arrays spanning several lines are rejected.
    #[test]
    fn parse_rejects_multi_line_arrays() {
        let diag = error_of("a = [1,\n2]\n");
        assert_eq!(diag.line, Some(1));
        error_of("a = [\n]\n");
    }

    /// An inline table cannot be extended by a dotted key.
    #[test]
    fn parse_rejects_an_inline_table_extended_by_a_dotted_key() {
        let diag = error_of("a = {b = 1}\na.c = 2\n");
        assert_eq!(diag.path, "a");
        assert_eq!(diag.line, Some(2));
    }

    /// An inline table cannot be extended by a header.
    #[test]
    fn parse_rejects_an_inline_table_extended_by_a_header() {
        let diag = error_of("a = {b = 1}\n[a]\n");
        assert_eq!(diag.path, "a");
        assert_eq!(diag.line, Some(2));
        let diag = error_of("a = {b = {c = 1}}\n[a.b]\n");
        assert_eq!(diag.path, "a");
    }

    /// A key holding a value cannot become a table.
    #[test]
    fn parse_rejects_a_key_holding_a_value_becoming_a_table() {
        let diag = error_of("a = 1\na.b = 2\n");
        assert_eq!(diag.path, "a");
        assert_eq!(diag.line, Some(2));
        let diag = error_of("a = 1\n[a]\n");
        assert_eq!(diag.path, "a");
        let diag = error_of("[t]\na = 1\n[t.a]\n");
        assert_eq!(diag.path, "t.a");
    }

    /// A dotted key cannot descend into a value inside a table.
    #[test]
    fn parse_rejects_a_dotted_key_descending_into_a_value() {
        let diag = error_of("[t]\na = 1\na.b = 2\n");
        assert_eq!(diag.path, "t.a");
        assert_eq!(diag.line, Some(3));
    }

    /// A key defined twice is an error at the second definition.
    #[test]
    fn parse_rejects_a_key_defined_twice() {
        let diag = error_of("a = 1\na = 2\n");
        assert_eq!(diag.path, "a");
        assert_eq!(diag.line, Some(2));
        let diag = error_of("[t]\na.b = 1\na.b = 2\n");
        assert_eq!(diag.path, "t.a.b");
        assert_eq!(diag.line, Some(3));
        let diag = error_of("a = {b = 1, b = 2}\n");
        assert_eq!(diag.path, "a.b");
    }

    /// Non-finite floats, and the `nan` and `inf` words, are rejected.
    #[test]
    fn parse_rejects_non_finite_floats() {
        let diag = error_of("a = 1e999\n");
        assert_eq!(diag.path, "a");
        error_of("a = nan\n");
        error_of("a = inf\n");
        error_of("a = -inf\n");
    }

    /// Integers beyond the `i64` range are rejected.
    #[test]
    fn parse_rejects_integers_beyond_i64() {
        error_of("a = 9223372036854775808\n");
        error_of("a = -9223372036854775809\n");
    }

    /// Underscores inside numbers are rejected.
    #[test]
    fn parse_rejects_underscores_in_numbers() {
        error_of("a = 1_000\n");
        error_of("a = 1.5e1_0\n");
    }

    /// Hexadecimal, octal and binary integers are rejected.
    #[test]
    fn parse_rejects_hex_octal_and_binary_integers() {
        error_of("a = 0x1F\n");
        error_of("a = 0o17\n");
        error_of("a = 0b101\n");
    }

    /// Date-times are rejected.
    #[test]
    fn parse_rejects_date_times() {
        error_of("a = 1979-05-27\n");
        error_of("a = 1979-05-27T07:32:00Z\n");
    }

    /// Quoted and literal keys are rejected.
    #[test]
    fn parse_rejects_quoted_and_literal_keys() {
        error_of("\"a\" = 1\n");
        error_of("'a' = 1\n");
        error_of("[\"a\"]\n");
    }

    /// Literal strings and multi-line strings are rejected.
    #[test]
    fn parse_rejects_literal_and_multiline_strings() {
        error_of("a = 'x'\n");
        error_of("a = \"\"\"x\"\"\"\n");
        error_of("a = '''x'''\n");
    }

    /// A non-ASCII bare key is rejected.
    #[test]
    fn parse_rejects_a_non_ascii_bare_key() {
        error_of("\u{e9} = 1\n");
    }

    /// Malformed statements are rejected.
    #[test]
    fn parse_rejects_malformed_statements() {
        error_of("a\n");
        error_of("a 1\n");
        error_of("a =\n");
        error_of("a = 1 2\n");
        error_of("a = 1 b = 2\n");
        error_of("a = 1\n=\n");
        error_of("[]\n");
        error_of("[a\n");
        error_of("[a\nb = 1\n");
        error_of("a = [1\n");
        error_of("a = [1 2]\n");
        error_of("a = {b = 1\n");
        error_of("a = {b = 1 c = 2}\n");
        error_of("a = {b = 1,, c = 2}\n");
        error_of("a = truex\n");
        error_of("a = }\n");
        error_of("a = .\n");
    }

    /// An array of tables cannot follow a static array.
    #[test]
    fn parse_rejects_an_array_of_tables_after_a_static_array() {
        let diag = error_of("a = [{b = 1}]\n[[a]]\n");
        assert_eq!(diag.path, "a");
    }

    /// An array of tables cannot be nested in a value.
    #[test]
    fn parse_rejects_an_array_of_tables_inside_a_value() {
        let diag = error_of("a = 1\n[[a.b]]\n");
        assert_eq!(diag.path, "a");
    }

    /// A document with headers and inline tables.
    #[test]
    fn parse_reads_a_document_with_headers_and_inline_tables() {
        let text = r"[base]
contour = { nt = 10, ntau = 40, solve_order = 3 }
solver = { mats_max_iter = 100, bootstrap_max_iter = 50, corrector_steps = 3 }
[base.quick]
contour = { nt = 3, ntau = 80 }
";
        assert!(matches!(
            value_of(text, &["base", "contour"]),
            Value::Table(_)
        ));
        assert!(matches!(
            value_of(text, &["base", "solver"]),
            Value::Table(_)
        ));
        assert!(matches!(
            value_of(text, &["base", "quick", "contour"]),
            Value::Table(_)
        ));
        assert_eq!(
            parse(text)
                .unwrap()
                .lookup(&["base", "quick", "contour", "nt"]),
            Some(&Value::Integer(3))
        );
    }

    /// A document with numbers and numeric arrays.
    #[test]
    fn parse_reads_a_document_with_numbers_and_numeric_arrays() {
        let text = r"[solver]
max_iter = 200
beta = 40.0
U = 4.6
sectors = [0, 1, 2]
ed_shift = [0.0, 0.5]
";
        assert_eq!(value_of(text, &["solver", "max_iter"]), Value::Integer(200));
        assert_eq!(value_of(text, &["solver", "beta"]), Value::Float(40.0));
        assert_eq!(value_of(text, &["solver", "U"]), Value::Float(4.6));
        assert_eq!(
            value_of(text, &["solver", "sectors"]),
            Value::Array(vec![
                Value::Integer(0),
                Value::Integer(1),
                Value::Integer(2)
            ])
        );
        assert_eq!(
            value_of(text, &["solver", "ed_shift"]),
            Value::Array(vec![Value::Float(0.0), Value::Float(0.5)])
        );
    }
}
