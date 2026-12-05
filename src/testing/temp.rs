//
// Project : Fir (西湖)
// File    : src/testing/temp.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : temporary directories and files guarded by Drop
//

use std::fs::OpenOptions;
use std::io::{Error, ErrorKind, Write};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use std::time::UNIX_EPOCH;

use std::env::temp_dir;
use std::fs::{create_dir, remove_dir_all, remove_file};
use std::process::id;

/// A temporary directory, removed with its content when dropped.
#[derive(Debug)]
pub struct TempDir(PathBuf);

impl TempDir {
    /// Creates a new directory under the system temporary directory.
    ///
    /// `tag` is the first part of the name, `fir-{tag}-{pid}-{nanos}`; it
    /// must be a single file-name component.
    ///
    /// # Errors
    /// Returns an error when `tag` is not a single file-name component, or
    /// when the directory cannot be created.
    pub fn new(tag: &str) -> Result<TempDir, Error> {
        if tag.is_empty() || tag == "." || tag == ".." || tag.contains('/') {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "TempDir::new: the tag must be a single file-name component",
            ));
        }
        for _ in 0..100 {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let path = temp_dir().join(format!("fir-{tag}-{}-{nanos}", id()));
            match create_dir(&path) {
                Ok(()) => return Ok(TempDir(path)),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        Err(Error::new(
            ErrorKind::AlreadyExists,
            "TempDir::new: no free directory name",
        ))
    }

    /// Takes the removal responsibility for a directory the caller created.
    ///
    /// `path` is the directory, removed when the guard is dropped.
    pub fn adopt(path: PathBuf) -> TempDir {
        TempDir(path)
    }

    /// The path of the directory.
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}

impl Deref for TempDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for TempDir {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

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
    /// Returns an error when `path` exists or cannot be created, or when
    /// the write fails; the file is then removed.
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

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = remove_file(&self.0);
    }
}

impl Deref for TempFile {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for TempFile {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::cell::RefCell;
    use std::panic::AssertUnwindSafe;

    use std::fs::{read_to_string, write};
    use std::panic::catch_unwind;

    /// A new directory exists and carries the tag and the process id.
    #[test]
    fn new_creates_a_tagged_directory() {
        let dir = TempDir::new("scratch").unwrap();
        let name = dir
            .path()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();
        assert!(name.starts_with("fir-scratch-"), "{name}");
        assert!(name.contains(&id().to_string()), "{name}");
        assert!(dir.path().is_dir());
    }

    /// A hundred directories created back to back are distinct and exist.
    #[test]
    fn hundred_directories_are_distinct() {
        let dirs: Vec<TempDir> = (0..100).map(|_| TempDir::new("many").unwrap()).collect();
        let mut paths: Vec<&Path> = dirs.iter().map(|dir| dir.path()).collect();
        paths.sort();
        paths.dedup();
        assert_eq!(paths.len(), 100);
        assert!(dirs.iter().all(|dir| dir.path().is_dir()));
    }

    /// Dropping the guard removes the directory and the file inside it.
    #[test]
    fn drop_removes_the_directory_and_its_content() {
        let dir = TempDir::new("inner").unwrap();
        let file = dir.path().join("content.txt");
        write(&file, "payload").unwrap();
        let path = dir.path().to_path_buf();
        drop(dir);
        assert!(!path.exists());
        assert!(!file.exists());
    }

    /// Dropping during a panic removes the directory.
    #[test]
    fn drop_runs_during_a_panic() {
        let stored = RefCell::new(None::<PathBuf>);
        let result = catch_unwind(AssertUnwindSafe(|| {
            let dir = TempDir::new("panic").unwrap();
            *stored.borrow_mut() = Some(dir.path().to_path_buf());
            panic!("boom");
        }));
        assert!(result.is_err());
        let path = stored.borrow().clone().expect("the path was stored");
        assert!(!path.exists());
    }

    /// `adopt` removes a directory the caller created.
    #[test]
    fn adopt_removes_an_existing_directory() {
        let base = TempDir::new("base").unwrap();
        let path = base.path().join("adopted");
        create_dir(&path).unwrap();
        let guard = TempDir::adopt(path.clone());
        assert!(path.is_dir());
        drop(guard);
        assert!(!path.exists());
    }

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
    fn temp_file_write_and_drop() {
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

    /// A tag that is empty, a dot component, or contains a slash is
    /// rejected.
    #[test]
    fn invalid_tag_is_rejected() {
        for tag in ["a/b", "", ".", ".."] {
            let error = TempDir::new(tag).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::InvalidInput, "{tag:?}");
        }
    }
}
