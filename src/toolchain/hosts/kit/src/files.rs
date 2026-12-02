//! File operations whose failure names the file, so no caller words the same error twice.

use std::path::Path;

/// The reason `verb` failed on `path`, worded once for every operation here.
fn failed<'path>(
    verb: &'path str,
    path: &'path Path,
) -> impl FnOnce(std::io::Error) -> String + 'path {
    move |problem| format!("cannot {verb} {}: {problem}", path.display())
}

/// The names of the files in `folder`, in order; folders and names that are not UTF-8 are left out.
pub(crate) fn names(folder: &Path) -> Result<Vec<String>, String> {
    let entries = std::fs::read_dir(folder).map_err(failed("read", folder))?;
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    Ok(names)
}

/// Creates `folder` and its parents.
pub(crate) fn folder(folder: &Path) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(failed("create", folder))
}

/// The bytes of `file`.
pub(crate) fn read(file: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(file).map_err(failed("read", file))
}

/// The text of `file`.
pub(crate) fn text(file: &Path) -> Result<String, String> {
    String::from_utf8(read(file)?)
        .map_err(|problem| format!("{} is not UTF-8: {problem}", file.display()))
}

/// Writes `bytes` to `file`, creating its folder.
pub(crate) fn write(file: &Path, bytes: &[u8]) -> Result<(), String> {
    file.parent().map_or(Ok(()), folder)?;
    unlinked(file)?;
    std::fs::write(file, bytes).map_err(failed("write", file))
}

/// Refuses a path that is a link: a project fetched from elsewhere must not point a write or a
/// delete at a file outside it.
pub(crate) fn unlinked(path: &Path) -> Result<(), String> {
    if path
        .symlink_metadata()
        .is_ok_and(|found| found.file_type().is_symlink())
    {
        Err(format!(
            "{} is a link; osprey-native writes only to real files and folders",
            path.display()
        ))
    } else {
        Ok(())
    }
}

/// Whether `name` is one plain file or host name: letters, digits, `-`, `_` and `.`, not
/// starting with a dot, so it can never name another folder.
pub(crate) fn plain(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && name
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_' | '.'))
}

/// Whether `name` can be a host's: a lowercase letter, then lowercase letters, digits, `-` and
/// `_`. Never a path, never a name a case-insensitive or Windows volume would read as another.
pub(crate) fn host_name(name: &str) -> bool {
    name.starts_with(|letter: char| letter.is_ascii_lowercase())
        && name.chars().all(|letter| {
            letter.is_ascii_lowercase() || letter.is_ascii_digit() || matches!(letter, '-' | '_')
        })
}

/// Refuses a link anywhere under `folder` that leads out of it: a project fetched from elsewhere
/// must not point a build's write at a file outside its own build folder. A link that stays
/// inside, such as a toolchain's own `debug` alias, is left alone.
pub(crate) fn contained(folder: &Path) -> Result<(), String> {
    let own = folder.canonicalize().map_err(failed("read", folder))?;
    let entries = std::fs::read_dir(folder).map_err(failed("read", folder))?;
    for path in entries.flatten().map(|entry| entry.path()) {
        let kind = path
            .symlink_metadata()
            .map_err(failed("read", &path))?
            .file_type();
        if kind.is_symlink() {
            if !path.canonicalize().is_ok_and(|to| to.starts_with(&own)) {
                return Err(format!(
                    "{} is a link out of {}; osprey-native writes only inside the build folder",
                    path.display(),
                    folder.display()
                ));
            }
        } else if kind.is_dir() {
            contained(&path)?;
        }
    }
    Ok(())
}

/// Deletes `folder` and everything in it.
pub(crate) fn remove(folder: &Path) -> Result<(), String> {
    std::fs::remove_dir_all(folder).map_err(failed("remove", folder))
}

/// Copies the tree at `from` to `to`.
pub(crate) fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    folder(to)?;
    let entries = std::fs::read_dir(from).map_err(failed("read", from))?;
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
