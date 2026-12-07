//! Small helpers for the files of the build.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

/// A file's text. Bytes that are not UTF-8 become U+FFFD, as Node reads them.
pub fn read_text(file: &Path) -> Result<String> {
    let bytes = fs::read(file).with_context(|| format!("cannot read {}", file.display()))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

pub fn write(file: &Path, contents: impl AsRef<[u8]>) -> Result<()> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
    }
    fs::write(file, contents).with_context(|| format!("cannot write {}", file.display()))
}

pub fn copy_file(from: &Path, to: &Path) -> Result<()> {
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
    }
    fs::copy(from, to).with_context(|| format!("cannot copy {} to {}", from.display(), to.display()))?;
    Ok(())
}

/// Copies a folder and everything in it over another, replacing the files that are already there.
pub fn copy_dir_all(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to).with_context(|| format!("cannot create {}", to.display()))?;
    for entry in fs::read_dir(from).with_context(|| format!("cannot read {}", from.display()))? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir_all(&entry.path(), &target)?;
        } else {
            copy_file(&entry.path(), &target)?;
        }
    }
    Ok(())
}

/// Removes a file if it is there.
pub fn remove_file(file: &Path) {
    let _ = fs::remove_file(file);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_is_copied_over_another() {
        let base = std::env::temp_dir().join("goofy-build-test-copy");
        let _ = fs::remove_dir_all(&base);
        let (from, to) = (base.join("from"), base.join("to"));
        write(&from.join("a/b.txt"), "new").unwrap();
        write(&from.join("c.txt"), "c").unwrap();
        write(&to.join("a/b.txt"), "old").unwrap();
        write(&to.join("kept.txt"), "kept").unwrap();
        copy_dir_all(&from, &to).unwrap();
        assert_eq!(fs::read_to_string(to.join("a/b.txt")).unwrap(), "new");
        assert_eq!(fs::read_to_string(to.join("c.txt")).unwrap(), "c");
        assert_eq!(fs::read_to_string(to.join("kept.txt")).unwrap(), "kept");
        fs::remove_dir_all(&base).unwrap();
    }
}
