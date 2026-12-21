//
// Project : Fir (西湖)
// File    : src/fs/table.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : reading whitespace-separated numeric tables
//

use std::io::{Error, ErrorKind};
use std::path::Path;

use std::fs::read_to_string;

/// Reads a whitespace-separated table of numbers from the file `path`.
///
/// `path` is the file to read. A line whose first non-blank character is
/// `#` and a line of blanks only are skipped; every other line gives a
/// row holding its words as `f64`, so the rows may differ in length.
///
/// # Errors
///
/// Returns the error of reading the file, or an error of the kind
/// [`ErrorKind::InvalidData`] that names the file, the line and the word
/// when a word is not a number.
pub fn read_table(path: &Path) -> Result<Vec<Vec<f64>>, Error> {
    let text = read_to_string(path)?;
    let mut table: Vec<Vec<f64>> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') || trimmed.is_empty() {
            continue;
        }
        let mut row: Vec<f64> = Vec::new();
        for word in trimmed.split_whitespace() {
            row.push(word.parse::<f64>().map_err(|_| {
                Error::new(
                    ErrorKind::InvalidData,
                    format!(
                        "read_table: {}: line {}: {word} is not a number",
                        path.display(),
                        n + 1
                    ),
                )
            })?);
        }
        table.push(row);
    }
    Ok(table)
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::io::ErrorKind;

    use std::fs::write;

    use crate::testing::TempDir;

    /// Comment lines, blank lines and rows of different lengths.
    #[test]
    fn reads_comments_blanks_and_ragged_rows() {
        let dir = TempDir::new("table").expect("temp dir");
        let path = dir.path().join("table.txt");
        write(
            &path,
            "# energy weight\n\n1 2.5 3e-2\n  # an indented comment\n  -4   \n5\n",
        )
        .expect("write");
        let table = read_table(&path).expect("table");
        assert_eq!(table, vec![vec![1.0, 2.5, 3e-2], vec![-4.0], vec![5.0]]);
    }

    /// A file without data gives an empty table, a missing file the error
    /// of the read.
    #[test]
    fn empty_and_missing_files() {
        let dir = TempDir::new("table-empty").expect("temp dir");
        let path = dir.path().join("empty.txt");
        write(&path, "# nothing\n \n").expect("write");
        assert_eq!(read_table(&path).expect("table"), Vec::<Vec<f64>>::new());
        let error = read_table(&dir.path().join("absent.txt")).expect_err("missing");
        assert_eq!(error.kind(), ErrorKind::NotFound);
    }

    /// A word that is not a number is reported with the file and the
    /// line; the rows before it are not returned.
    #[test]
    fn a_word_that_is_not_a_number_is_reported() {
        let dir = TempDir::new("table-bad").expect("temp dir");
        let path = dir.path().join("bad.txt");
        write(&path, "1 2\n3 x 5\n").expect("write");
        let error = read_table(&path).expect_err("not a number");
        assert_eq!(error.kind(), ErrorKind::InvalidData);
        assert_eq!(
            error.to_string(),
            format!("read_table: {}: line 2: x is not a number", path.display())
        );
    }
}
