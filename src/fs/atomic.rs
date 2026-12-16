//
// Project : Fir (西湖)
// File    : src/fs/atomic.rs
// Author  : Li Huang (email: huangli at caep.cn)
// Purpose : atomic file writing
//

use std::fs::OpenOptions;
use std::io::{BufWriter, Error, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use std::time::UNIX_EPOCH;

use std::fs::{remove_file, rename};
use std::process::id;

/// Removes a file when dropped, whatever the reason.
struct RemoveOnDrop(PathBuf);

impl Drop for RemoveOnDrop {
    /// Removes the file; a failing removal is ignored.
    fn drop(&mut self) {
        let _ = remove_file(&self.0);
    }
}

/// The directory that holds the temporary file: the parent of `path`, or
/// the current directory for a bare file name.
fn parent_dir(path: &Path) -> PathBuf {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => Path::new(".").to_path_buf(),
    }
}

/// Writes `path` atomically through a temporary file in the same directory.
///
/// `path` is the target file and `f` writes the content through a buffered
/// writer.
///
/// The target keeps its previous content on any error or panic in `f`; the
/// temporary file is then removed. The replacement is atomic (a rename
/// inside the directory). No `fsync` is issued, so durability across a
/// power loss is not promised.
///
/// # Errors
///
/// Returns an error when the directory of `path` does not exist, when
/// `path` has no file name, when no free temporary name is found within
/// 100 attempts, or when writing or renaming fails.
pub fn atomic_write<F>(path: &Path, f: F) -> Result<(), Error>
where
    F: FnOnce(&mut dyn Write) -> Result<(), Error>,
{
    let dir = parent_dir(path);
    if !dir.is_dir() {
        return Err(Error::new(
            ErrorKind::NotFound,
            format!("no such directory {}", dir.display()),
        ));
    }
    let Some(name) = path.file_name().map(|s| s.to_string_lossy().to_string()) else {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("atomic_write: {} has no file name", path.display()),
        ));
    };
    let pid = id();
    let mut opened = None;
    for _ in 0..100 {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let candidate = dir.join(format!(".tmp_{name}_{pid}_{nanos}"));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => {
                opened = Some((file, candidate));
                break;
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    let (file, tmp) = opened.ok_or_else(|| {
        Error::new(
            ErrorKind::AlreadyExists,
            format!(
                "atomic_write: no free temporary name for {}",
                path.display()
            ),
        )
    })?;
    let _guard = RemoveOnDrop(tmp.clone());
    let mut io = BufWriter::new(file);
    f(&mut io)?;
    io.flush()?;
    drop(io);
    rename(&tmp, path)?;
    Ok(())
}

/// Writes `text` to `path` atomically, see [`atomic_write`].
///
/// `path` is the target file and `text` its new content.
///
/// # Errors
///
/// Returns the errors of [`atomic_write`].
pub fn atomic_write_text(path: &Path, text: &str) -> Result<(), Error> {
    atomic_write(path, |w| w.write_all(text.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::panic::AssertUnwindSafe;

    use std::env::temp_dir;
    use std::fs::{create_dir_all, read, read_dir, read_to_string, remove_dir_all, write};
    use std::panic::catch_unwind;

    /// A fresh directory under the system temporary directory.
    fn scratch(line: u32) -> PathBuf {
        let dir = temp_dir().join(format!("fir-fs-test-{}-{line}", id()));
        create_dir_all(&dir).unwrap();
        dir
    }

    /// The sorted names of the entries of `dir`.
    fn entries(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        names
    }

    /// A write creates the target, a second write replaces its content, and
    /// no temporary file remains.
    #[test]
    fn writes_and_replaces_the_target() {
        let dir = scratch(line!());
        let path = dir.join("out.bin");
        atomic_write(&path, |w| w.write_all(b"first")).unwrap();
        assert_eq!(read(&path).unwrap(), b"first");
        atomic_write(&path, |w| w.write_all(b"second content")).unwrap();
        assert_eq!(read(&path).unwrap(), b"second content");
        assert_eq!(entries(&dir), ["out.bin"]);
        remove_dir_all(&dir).unwrap();
    }

    /// The directory of a bare file name is the current directory, the one
    /// of a path its parent.
    #[test]
    fn bare_file_name_resolves_to_the_current_directory() {
        assert_eq!(parent_dir(Path::new("out.txt")), Path::new("."));
        assert_eq!(parent_dir(Path::new("sub/out.txt")), Path::new("sub"));
    }

    /// A failing callback leaves the old content and no temporary file.
    #[test]
    fn failure_keeps_the_target_and_removes_the_temp() {
        let dir = scratch(line!());
        let path = dir.join("out.txt");
        write(&path, "old content").unwrap();
        let error = atomic_write(&path, |_| Err(Error::other("boom"))).unwrap_err();
        assert_eq!(error.to_string(), "boom");
        assert_eq!(read_to_string(&path).unwrap(), "old content");
        assert_eq!(entries(&dir), ["out.txt"]);
        remove_dir_all(&dir).unwrap();
    }

    /// A missing directory is reported before anything is created.
    #[test]
    fn missing_directory_is_not_found() {
        let dir = scratch(line!());
        let path = dir.join("missing").join("out.txt");
        let error = atomic_write(&path, |w| w.write_all(b"x")).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::NotFound);
        assert_eq!(entries(&dir), Vec::<String>::new());
        remove_dir_all(&dir).unwrap();
    }

    /// A panicking callback leaves the old content and no temporary file.
    #[test]
    fn panic_in_the_callback_cleans_up() {
        let dir = scratch(line!());
        let path = dir.join("out.txt");
        write(&path, "old content").unwrap();
        let result = catch_unwind(AssertUnwindSafe(|| {
            let _ = atomic_write(&path, |_| panic!("boom")).ok();
        }));
        assert!(result.is_err());
        assert_eq!(read_to_string(&path).unwrap(), "old content");
        assert_eq!(entries(&dir), ["out.txt"]);
        remove_dir_all(&dir).unwrap();
    }

    /// Fifty targets written back to back all succeed without a leftover.
    #[test]
    fn fifty_rapid_writes_do_not_collide() {
        let dir = scratch(line!());
        for n in 0..50 {
            let path = dir.join(format!("out{n}.txt"));
            atomic_write_text(&path, &format!("content {n}")).unwrap();
            assert_eq!(read_to_string(&path).unwrap(), format!("content {n}"));
        }
        let names = entries(&dir);
        assert_eq!(names.len(), 50);
        assert!(names.iter().all(|name| !name.starts_with(".tmp_")));
        remove_dir_all(&dir).unwrap();
    }

    /// A multi-line text with non-ASCII characters round-trips.
    #[test]
    fn atomic_write_text_writes_utf8() {
        let dir = scratch(line!());
        let path = dir.join("notes.txt");
        let text = concat!(
            "caf\u{e9} au lait\n",
            "\u{3a9} \u{d7} \u{b5} \u{2192} \u{3c9}\n",
            "na\u{ef}ve r\u{e9}sum\u{e9}: \u{3b5} = 1e-9\n",
        );
        atomic_write_text(&path, text).unwrap();
        assert_eq!(read_to_string(&path).unwrap(), text);
        remove_dir_all(&dir).unwrap();
    }
}
