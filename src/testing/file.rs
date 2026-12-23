//
// Project : Fir (西湖)
// File    : src/testing/file.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : temporary files guarded by Drop
//

use std::fs::OpenOptions;
use std::io::{Error, Write};
use std::ops::Deref;
use std::path::{Path, PathBuf};

use std::fs::remove_file;

/// A temporary file, removed when dropped.
#[derive(Debug)]
pub struct TempFile(PathBuf);

impl TempFile {
    /// Writes `contents` to a new file at `path`.
    ///
    /// `path` is the file to create and `contents` its text. An existing
    /// path is an error; it is never overwritten.
    ///
    /// # Errors
    ///
    /// Returns an error when `path` exists or cannot be created. When the
    /// write fails, the error is returned and the file is removed.
    pub fn write(path: &Path, contents: &str) -> Result<TempFile, Error> {
        let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
        if let Err(e) = file.write_all(contents.as_bytes()) {
            drop(file);
            let _ = remove_file(path);
            return Err(e);
        }
        Ok(TempFile(path.to_path_buf()))
    }

    /// Takes the removal responsibility for a file the caller created.
    ///
    /// `path` is the file, removed when the guard is dropped.
    pub fn adopt(path: PathBuf) -> TempFile {
        TempFile(path)
    }

    /// The path of the file.
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for TempFile {
    /// The path of the file.
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempFile {
    /// Removes the file; a failing removal is ignored.
    fn drop(&mut self) {
        let _ = remove_file(&self.0);
    }
}

impl Deref for TempFile {
    /// The path is the target of the dereference.
    type Target = Path;

    /// The path of the file.
    fn deref(&self) -> &Path {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::io::ErrorKind;

    use std::fs::{read_to_string, write};

    use crate::testing::TempDir;

    /// `adopt` removes a file the caller created.
    #[test]
    fn adopt_removes_an_existing_file() {
        let base = TempDir::new("base").unwrap();
        let path = base.path().join("adopted.txt");
        write(&path, "payload").unwrap();
        let guard = TempFile::adopt(path.clone());
        drop(guard);
        assert!(!path.exists());
    }

    /// A written file holds its content, an existing path is an error, and
    /// the drop removes the file.
    #[test]
    fn write_creates_the_file_and_drop_removes_it() {
        let base = TempDir::new("base").unwrap();
        let path = base.path().join("notes.txt");
        let file = TempFile::write(&path, "caf\u{e9}\n").unwrap();
        assert_eq!(read_to_string(file.path()).unwrap(), "caf\u{e9}\n");
        let error = TempFile::write(&path, "again").unwrap_err();
        assert_eq!(error.kind(), ErrorKind::AlreadyExists);
        assert_eq!(read_to_string(&path).unwrap(), "caf\u{e9}\n");
        drop(file);
        assert!(!path.exists());
    }
}
