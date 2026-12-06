use super::{list_directories, listing, platform_hidden, read_listing, read_text, read_texts};
use crate::ffi;
use crate::rows::{Ask, Field};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "osprey-gpui-files-suite-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir(&path).expect("isolated files sandbox");
        Self(path)
    }

    fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn text(&self, name: &str) -> String {
        self.join(name).to_string_lossy().into_owned()
    }

    fn root(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn request(code: i64, paths: &[&str], limit: i64, slice: &str) -> Ask {
    let mut fields = paths
        .iter()
        .map(|path| Field {
            field: 1,
            number: 0,
            text: (*path).to_owned(),
        })
        .collect::<Vec<_>>();
    fields.extend([
        Field {
            field: 2,
            number: limit,
            text: String::new(),
        },
        Field {
            field: 3,
            number: 0,
            text: slice.to_owned(),
        },
    ]);
    Ask {
        code,
        ticket: format!("files-{code}"),
        fields,
    }
}

fn published(key: &str) -> Value {
    let text = ffi::get_slice(key).unwrap_or_else(|| panic!("missing slice {key}"));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("invalid JSON in {key}: {error}"))
}

fn list(path: &str, limit: i64, key: &str) -> Value {
    assert_eq!(
        list_directories(&request(2, &[path], limit, key)),
        Ok(String::new()),
        "listing {path}"
    );
    published(key)["paths"][0].clone()
}

fn read(paths: &[&str], limit: i64, key: &str) -> Vec<Value> {
    assert_eq!(
        read_texts(&request(4, paths, limit, key)),
        Ok(String::new()),
        "reading {paths:?}"
    );
    published(key)["files"]
        .as_array()
        .expect("files array")
        .clone()
}

fn named<'a>(listing: &'a Value, name: &str) -> &'a Value {
    listing["entries"]
        .as_array()
        .expect("entries array")
        .iter()
        .find(|entry| entry["name"] == json!(name))
        .unwrap_or_else(|| panic!("missing {name} in {listing}"))
}

#[test]
/// Real directories report mechanical facts, bounded lookahead and per-path failures.
fn directories_publish_facts_limits_and_errors_for_every_requested_path() {
    let dir = TestDir::new();
    std::fs::write(dir.join("plain"), "text").expect("plain file");
    std::fs::write(dir.join(".hidden"), "").expect("hidden file");
    std::fs::create_dir(dir.join("folder")).expect("folder");
    std::fs::create_dir(dir.join("empty")).expect("empty folder");
    let root = dir.root();
    let listed = list(&root, 10, "files-list-full");
    assert_eq!(listed["path"], json!(root));
    assert_eq!(listed["error"], json!(""));
    assert_eq!(listed["missing"], json!(false));
    assert_eq!(listed["truncated"], json!(false));
    assert_eq!(listed["entries"].as_array().map(Vec::len), Some(4));
    let plain = named(&listed, "plain");
    assert_eq!(plain["path"], json!(dir.text("plain")));
    assert_eq!(plain["directory"], json!(false));
    assert_eq!(plain["link"], json!(false));
    assert_eq!(plain["hidden"], json!(false));
    assert_eq!(named(&listed, "folder")["directory"], json!(true));
    assert_eq!(named(&listed, ".hidden")["hidden"], json!(true));
    for (limit, count, truncated) in [(0, 0, true), (1, 1, true), (4, 4, false)] {
        let bounded = list(&root, limit, &format!("files-list-{limit}"));
        assert_eq!(bounded["entries"].as_array().map(Vec::len), Some(count));
        assert_eq!(bounded["truncated"], json!(truncated), "limit {limit}");
    }
    assert_eq!(
        list(&dir.text("empty"), 0, "files-list-empty")["entries"],
        json!([])
    );
    let absent = dir.text("absent");
    let missing = listing(&absent, 5);
    assert_eq!(missing["path"], json!(absent));
    assert_eq!(missing["missing"], json!(true));
    assert_eq!(missing["error"], json!(""));
    assert_eq!(missing["entries"], json!([]));
    let file_error = std::fs::read_dir(dir.join("plain")).expect_err("file is not a folder");
    let not_folder = listing(&dir.text("plain"), 5);
    assert_eq!(not_folder["missing"], json!(false));
    assert_eq!(not_folder["error"], json!(file_error.to_string()));
    assert_eq!(not_folder["truncated"], json!(false));
    let (direct, truncated) = read_listing(&root, 100).expect("direct listing");
    assert_eq!((direct.len(), truncated), (4, false));
    let metadata = std::fs::symlink_metadata(dir.join("plain")).expect("metadata");
    #[cfg(not(windows))]
    assert!(!platform_hidden(&metadata), "Unix has no hidden attribute");
}

#[cfg(unix)]
#[test]
/// Links are identified without following them, including directory and dangling targets.
fn directories_distinguish_links_from_their_targets() {
    let dir = TestDir::new();
    std::fs::write(dir.join("plain"), "text").expect("plain file");
    std::fs::create_dir(dir.join("folder")).expect("target folder");
    for (link, target) in [
        ("file-link", "plain"),
        ("dir-link", "folder"),
        ("broken", "none"),
    ] {
        std::os::unix::fs::symlink(Path::new(target), dir.join(link)).expect("symbolic link");
    }
    let listed = list(&dir.root(), 10, "files-list-links");
    for (name, directory) in [("file-link", false), ("dir-link", true), ("broken", false)] {
        let link = named(&listed, name);
        assert_eq!(link["link"], json!(true), "{name}");
        assert_eq!(link["directory"], json!(directory), "{name}");
        assert_eq!(link["path"], json!(dir.text(name)), "{name}");
    }
    assert_eq!(
        read_text(&dir.text("file-link"), 10).err().as_deref(),
        Some(format!("{} is not a regular file", dir.text("file-link")).as_str())
    );
}

#[test]
/// Bounded reads cover exact boundaries, UTF-8, non-regular files and argument failures.
fn text_reads_enforce_every_boundary_and_publish_per_file_results() {
    let dir = TestDir::new();
    for (name, bytes) in [
        ("good", &b"hello"[..]),
        ("empty", &b""[..]),
        ("utf8", "héllo 🦀".as_bytes()),
        ("binary", &[0xff, 0xfe][..]),
    ] {
        std::fs::write(dir.join(name), bytes).expect("test input");
    }
    let good = dir.text("good");
    let empty = dir.text("empty");
    let utf8 = dir.text("utf8");
    let binary = dir.text("binary");
    let missing = dir.text("missing");
    let files = read(
        &[&good, &empty, &utf8, &binary, &missing, &dir.root()],
        100,
        "files-read-all",
    );
    assert_eq!(files.len(), 6, "one answer per input in input order");
    for (index, path) in [&good, &empty, &utf8, &binary, &missing, &dir.root()]
        .iter()
        .enumerate()
    {
        assert_eq!(files[index]["path"], json!(path), "path {index}");
    }
    assert_eq!(
        files[0],
        json!({"path": good, "error": "", "text": "hello"})
    );
    assert_eq!(files[1]["text"], json!(""));
    assert_eq!(files[2]["text"], json!("héllo 🦀"));
    assert_eq!(
        files[3],
        json!({"path": binary, "error": "Not UTF-8 text", "text": ""})
    );
    assert_eq!(files[4]["text"], json!(""));
    assert_eq!(
        files[4]["error"],
        json!(std::fs::symlink_metadata(&missing)
            .expect_err("absent")
            .to_string())
    );
    assert_eq!(
        files[5]["error"],
        json!(format!("{} is not a regular file", dir.root()))
    );
    assert_eq!(read_text(&good, 5).as_deref(), Ok("hello"));
    assert_eq!(
        read_text(&good, 4).err().as_deref(),
        Some("5 bytes exceeds the 4 byte limit")
    );
    assert_eq!(
        read_text(&good, 0).err().as_deref(),
        Some("1 bytes exceeds the 0 byte limit")
    );
    assert_eq!(read_text(&empty, 0).as_deref(), Ok(""));
    assert_eq!(
        read_text(&utf8, "héllo 🦀".len() as u64).as_deref(),
        Ok("héllo 🦀")
    );
    assert!(read_text(&missing, u64::MAX).is_err());
    assert_eq!(read(&[], 10, "files-read-none").len(), 0);
}

#[test]
/// Validation happens around publication and bad host slice keys remain explicit errors.
fn publication_validates_numbers_and_slice_names() {
    let dir = TestDir::new();
    std::fs::write(dir.join("good"), "abc").expect("good file");
    let path = dir.text("good");
    for (code, limit, expected) in [
        (4, -1, "read-texts has no valid limit"),
        (2, -2, "list-directories has no valid limit"),
    ] {
        let error = match code {
            2 => list_directories(&request(code, &[&dir.root()], limit, "never-published")),
            _ => read_texts(&request(code, &[&path], limit, "never-published")),
        };
        assert_eq!(error.err().as_deref(), Some(expected));
    }
    let mut no_limit = request(4, &[&path], 10, "never-published");
    no_limit.fields.retain(|field| field.field != 2);
    assert_eq!(
        read_texts(&no_limit).err().as_deref(),
        Some("read-texts has no valid limit")
    );
    let mut no_slice = request(4, &[&path], 10, "never-published");
    no_slice.fields.retain(|field| field.field != 3);
    assert_eq!(
        read_texts(&no_slice).err().as_deref(),
        Some("read-texts has no valid slice")
    );
    assert_eq!(
        read_texts(&request(4, &[&path], 10, "bad\0key")),
        Ok(String::new())
    );
    assert_eq!(published("bad\0key")["files"][0]["text"], json!("abc"));
    assert_eq!(
        list_directories(&request(2, &[], 0, "files-no-paths")),
        Ok(String::new())
    );
    assert_eq!(published("files-no-paths"), json!({"paths": []}));
}

#[cfg(unix)]
#[test]
/// A regular file whose permissions refuse open reports the open error after metadata succeeds.
fn text_reads_report_an_operating_system_open_failure() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TestDir::new();
    let path = dir.join("unreadable");
    std::fs::write(&path, "secret").expect("unreadable input");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).expect("deny reads");
    let expected = std::fs::File::open(&path)
        .expect_err("permission refusal")
        .to_string();
    assert_eq!(
        read_text(&dir.text("unreadable"), 100).err().as_deref(),
        Some(expected.as_str())
    );
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).expect("restore reads");
}
