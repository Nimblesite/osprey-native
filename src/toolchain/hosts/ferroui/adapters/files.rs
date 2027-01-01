//! Bounded directory listings and UTF-8 file reads ([NATIVE-HOST-CAPABILITIES]).

use std::fs::{self, Metadata};
use std::io::Read;

use serde_json::{json, Value};

use super::{number, text};
use crate::ffi;
use crate::rows::Ask;

/// Writes immediate-child directory facts to the requested slice.
pub fn list_directories(ask: &Ask) -> Result<String, String> {
    publish(ask, "paths", listing)
}

/// Answers every requested path within the request's limit and writes the answers to the
/// requested slice under `key`.
fn publish(ask: &Ask, key: &str, answer: fn(&str, u64) -> Value) -> Result<String, String> {
    let limit = number(ask, 2, "limit")?;
    let answers = ask
        .texts(1)
        .iter()
        .map(|path| answer(path, limit))
        .collect::<Vec<_>>();
    ffi::put_slice(
        &text(ask, 3, "slice")?,
        &json!({ key: answers }).to_string(),
    )?;
    Ok(String::new())
}

/// Reads one directory without descending and records absence separately from errors.
fn listing(path: &str, limit: u64) -> Value {
    match read_listing(path, limit) {
        Ok((entries, truncated)) => {
            json!({"path": path, "error": "", "missing": false, "truncated": truncated, "entries": entries})
        }
        Err(problem) => {
            let missing = problem.kind() == std::io::ErrorKind::NotFound;
            let error = if missing {
                String::new()
            } else {
                problem.to_string()
            };
            json!({"path": path, "error": error, "missing": missing, "truncated": false, "entries": []})
        }
    }
}

/// Reads at most `limit` children plus one lookahead entry.
fn read_listing(path: &str, limit: u64) -> std::io::Result<(Vec<Value>, bool)> {
    let mut entries = Vec::new();
    for child in fs::read_dir(path)? {
        let child = child?;
        if entries.len() as u64 == limit {
            return Ok((entries, true));
        }
        entries.push(entry(&child));
    }
    Ok((entries, false))
}

/// Converts one directory entry to the framework's mechanical JSON facts.
fn entry(child: &fs::DirEntry) -> Value {
    let path = child.path();
    let name = child.file_name().to_string_lossy().into_owned();
    let metadata = fs::symlink_metadata(&path).ok();
    let directory = fs::metadata(&path).is_ok_and(|metadata| metadata.is_dir());
    let link = metadata
        .as_ref()
        .is_some_and(|metadata| metadata.file_type().is_symlink());
    let hidden = name.starts_with('.') || metadata.as_ref().is_some_and(platform_hidden);
    json!({"name": name, "path": path.to_string_lossy(), "directory": directory, "link": link, "hidden": hidden})
}

/// Reports the Windows hidden attribute; Unix hidden names are handled by their dot prefix.
#[cfg(windows)]
fn platform_hidden(metadata: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    metadata.file_attributes() & 0x2 != 0
}

/// Reports no additional hidden attribute on non-Windows platforms.
#[cfg(not(windows))]
fn platform_hidden(_: &Metadata) -> bool {
    false
}

/// Writes bounded UTF-8 file contents to the requested slice.
pub fn read_texts(ask: &Ask) -> Result<String, String> {
    publish(ask, "files", text_result)
}

/// Converts one text read to a path, error and text triple.
fn text_result(path: &str, limit: u64) -> Value {
    match read_text(path, limit) {
        Ok(text) => json!({"path": path, "error": "", "text": text}),
        Err(problem) => json!({"path": path, "error": problem, "text": ""}),
    }
}

/// Reads one regular file of at most `limit` bytes as strict UTF-8, refusing
/// symlinks exactly as the Swift host's `O_NOFOLLOW` open does.
pub(super) fn read_text(path: &str, limit: u64) -> Result<String, String> {
    if !fs::symlink_metadata(path)
        .map_err(|problem| problem.to_string())?
        .is_file()
    {
        return Err(format!("{path} is not a regular file"));
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .map_err(|problem| problem.to_string())?
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|problem| problem.to_string())?;
    if bytes.len() as u64 > limit {
        return Err(too_large(bytes.len() as u64, limit));
    }
    String::from_utf8(bytes).map_err(|_| "Not UTF-8 text".to_owned())
}

/// Formats the stable bounded-read failure.
fn too_large(size: u64, limit: u64) -> String {
    format!("{size} bytes exceeds the {limit} byte limit")
}

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;
