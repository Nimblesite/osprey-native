//! File operations whose failure names the file, so no caller words the same error twice.

use std::path::Path;

/// Creates `folder` and its parents.
pub(crate) fn folder(folder: &Path) -> Result<(), String> {
    std::fs::create_dir_all(folder)
        .map_err(|problem| format!("cannot create {}: {problem}", folder.display()))
}

/// The bytes of `file`.
pub(crate) fn read(file: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(file).map_err(|problem| format!("cannot read {}: {problem}", file.display()))
}

/// The text of `file`.
pub(crate) fn text(file: &Path) -> Result<String, String> {
    String::from_utf8(read(file)?)
        .map_err(|problem| format!("{} is not UTF-8: {problem}", file.display()))
}

/// Writes `bytes` to `file`, creating its folder.
pub(crate) fn write(file: &Path, bytes: &[u8]) -> Result<(), String> {
    file.parent().map_or(Ok(()), folder)?;
    std::fs::write(file, bytes)
        .map_err(|problem| format!("cannot write {}: {problem}", file.display()))
}

/// Deletes `folder` and everything in it.
pub(crate) fn remove(folder: &Path) -> Result<(), String> {
    std::fs::remove_dir_all(folder)
        .map_err(|problem| format!("cannot remove {}: {problem}", folder.display()))
}

/// Copies the tree at `from` to `to`.
pub(crate) fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    folder(to)?;
    let entries = std::fs::read_dir(from)
        .map_err(|problem| format!("cannot read {}: {problem}", from.display()))?;
    for entry in entries.flatten() {
        let (source, target) = (entry.path(), to.join(entry.file_name()));
        if source.is_dir() {
            copy_tree(&source, &target)?;
        } else {
            write(&target, &read(&source)?)?;
        }
    }
    Ok(())
}
