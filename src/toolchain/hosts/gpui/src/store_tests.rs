use super::{
    answer, completion, linux_root, macos_root, root, root_from, temporary, windows_root,
};
use crate::events::{kind, Touch};
use crate::ffi;
use crate::rows::{Ask, Field};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The Windows roaming profile the store root tests resolve against.
const ROAMING: &str = r"C:\Users\a\AppData\Roaming";

/// The store's capability codes, as the application's `Requests::kind` numbers them.
const READ: i64 = 6;
const WRITE: i64 = 7;
const LIST: i64 = 8;
const DELETE: i64 = 9;

/// Points this platform's store root at one temporary folder for the rest of the test
/// process: environment values are process-wide, so every store test shares this root,
/// keeps to its own entry names and leaves the folder for the OS to sweep.
fn sandbox() -> &'static Path {
    static SANDBOX: OnceLock<PathBuf> = OnceLock::new();
    SANDBOX.get_or_init(|| {
        let base =
            std::env::temp_dir().join(format!("osprey-gpui-store-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).expect("the store sandbox");
        std::env::set_var("OSPREY_GPUI_APP_NAME", "store-tests");
        if cfg!(target_os = "macos") {
            std::env::set_var("HOME", &base);
        } else if cfg!(windows) {
            std::env::set_var("APPDATA", &base);
        } else {
            std::env::set_var("XDG_DATA_HOME", &base);
        }
        base
    })
}

/// The store root `root()` resolves inside the sandbox by the running platform's
/// convention, created so every test starts from an existing root.
fn store_root() -> PathBuf {
    let base = sandbox();
    let expected = if cfg!(target_os = "macos") {
        base.join("Library/Application Support/Osprey/store-tests")
    } else if cfg!(windows) {
        base.join("Osprey").join("store-tests")
    } else {
        base.join("osprey").join("store-tests")
    };
    assert_eq!(root().as_deref(), Ok(expected.as_path()));
    std::fs::create_dir_all(&expected).expect("the store root");
    expected
}

/// The host's message when `attempt` fails: the operation's own I/O error, spelled as is.
fn failure<T: std::fmt::Debug>(attempt: impl FnOnce() -> std::io::Result<T>) -> String {
    let error = attempt().expect_err("the operation should fail");
    format!("store operation failed: {error}")
}

/// One ask field at argument position `field`.
fn field(field: i64, number: i64, text: &str) -> Field {
    Field {
        field,
        number,
        text: text.to_owned(),
    }
}

/// A capability request under `ticket` carrying exactly these fields.
fn ask(code: i64, ticket: &str, fields: Vec<Field>) -> Ask {
    Ask {
        code,
        ticket: ticket.to_owned(),
        fields,
    }
}

/// A `store-read` of `name` bounded by `limit` bytes into the slice `slice`.
fn read(name: &str, limit: i64, slice: &str) -> Ask {
    ask(
        READ,
        "read-ticket",
        vec![field(1, 0, name), field(2, limit, ""), field(3, 0, slice)],
    )
}

/// A `store-write` of the slice `slice` to `name`.
fn write(name: &str, slice: &str) -> Ask {
    ask(
        WRITE,
        "write-ticket",
        vec![field(1, 0, name), field(2, 0, slice)],
    )
}

/// A `store-list` of `folder`.
fn list(folder: &str) -> Ask {
    ask(LIST, "list-ticket", vec![field(1, 0, folder)])
}

/// A `store-delete` of `name`.
fn delete(name: &str) -> Ask {
    ask(DELETE, "delete-ticket", vec![field(1, 0, name)])
}

/// The same ask under another ticket.
fn reticketed(ask: &Ask, ticket: &str) -> Ask {
    Ask {
        ticket: ticket.to_owned(),
        ..ask.clone()
    }
}

/// Holds `text` under `key` for the runtime, as the application's slice write would.
fn put(key: &str, text: &str) {
    ffi::put_slice(key, text).expect("a host slice");
}

/// The completion of `ticket` with `outcome`, as the whole event.
fn completed(ticket: &str, outcome: Result<&str, &str>) -> Touch {
    let (down, detail) = match outcome {
        Ok(text) => (true, text),
        Err(reason) => (false, reason),
    };
    Touch {
        kind: kind::COMPLETED,
        ordinal: 0,
        words: ticket.to_owned(),
        detail: detail.to_owned(),
        x: 0.,
        y: 0.,
        down,
        shift: false,
    }
}

#[test]
/// Selects each platform's root from environment values alone, never the disk.
fn root_selection_is_pure_over_environment_values() {
    assert_eq!(
        macos_root("/Users/a", "app"),
        Path::new("/Users/a/Library/Application Support/Osprey/app")
    );
    for (data_home, expected) in [
        (Some("/data"), "/data/osprey/app"),
        (Some(""), "/home/a/.local/share/osprey/app"),
        (None, "/home/a/.local/share/osprey/app"),
    ] {
        assert_eq!(
            linux_root(Some("/home/a"), data_home, "app").as_deref(),
            Ok(Path::new(expected))
        );
    }
    assert_eq!(
        windows_root(Some(ROAMING), "app").as_deref(),
        Ok(Path::new(ROAMING).join("Osprey").join("app").as_path())
    );
    for (missing, message) in [
        (linux_root(None, None, "app"), "HOME is not set"),
        (windows_root(None, "app"), "APPDATA is not set"),
    ] {
        assert_eq!(missing.err().as_deref(), Some(message));
    }
}

#[test]
/// Picks the convention of the platform the test binary runs on.
fn root_from_uses_the_current_platform() {
    let selected = root_from(Some("/h"), Some("/d"), Some("C:/ad"), "app");
    #[cfg(target_os = "macos")]
    let expected = "/h/Library/Application Support/Osprey/app";
    #[cfg(all(unix, not(target_os = "macos")))]
    let expected = "/d/osprey/app";
    #[cfg(windows)]
    let expected = "C:/ad/Osprey/app";
    assert_eq!(selected.as_deref(), Ok(Path::new(expected)));
    #[cfg(target_os = "macos")]
    assert_eq!(
        root_from(None, None, None, "app").err().as_deref(),
        Some("HOME is not set")
    );
    #[cfg(not(target_os = "macos"))]
    assert!(selected.is_ok());
}

#[test]
/// `root()` resolves the sandbox through the environment and `temporary` names the
/// sibling the atomic replacement protocol writes first.
fn root_resolves_the_sandbox_and_temporary_names_the_sibling() {
    let root = store_root();
    assert_eq!(
        temporary(&root.join("notes.txt")),
        root.join("notes.txt.tmp")
    );
    assert_eq!(temporary(Path::new("a/b")), Path::new("a/b.tmp"));
    assert!(
        std::fs::metadata(&root).expect("the root").is_dir(),
        "the root is a folder"
    );
}

#[test]
/// A write lands at its nested path without its staged sibling and a read publishes the
/// same bytes under the requested slice; a later write replaces the first, and `.` or a
/// doubled separator still resolves to the same entry.
fn write_then_read_round_trips_nested_text_through_slices() {
    let root = store_root();
    let path = root.join("w2/deeper/still/notes.txt");
    put("w2-in", "héllo\nwörld\n");
    assert_eq!(
        answer(&write("w2/deeper/still/notes.txt", "w2-in")),
        Ok(String::new())
    );
    assert_eq!(
        std::fs::read_to_string(&path).ok().as_deref(),
        Some("héllo\nwörld\n")
    );
    assert!(
        !temporary(&path).exists(),
        "the staged sibling is renamed away"
    );
    assert_eq!(ffi::get_slice("w2-out"), None);
    let limit = "héllo\nwörld\n".len() as i64;
    assert_eq!(
        answer(&read("w2/deeper/still/notes.txt", limit, "w2-out")),
        Ok(String::new())
    );
    assert_eq!(ffi::get_slice("w2-out").as_deref(), Some("héllo\nwörld\n"));
    put("w2-in", "second");
    assert_eq!(
        answer(&write("w2/deeper/still/notes.txt", "w2-in")),
        Ok(String::new())
    );
    assert_eq!(
        std::fs::read_to_string(&path).ok().as_deref(),
        Some("second")
    );
    assert_eq!(
        answer(&read("w2/deeper/still/notes.txt", 6, "w2-out")),
        Ok(String::new())
    );
    assert_eq!(ffi::get_slice("w2-out").as_deref(), Some("second"));
    put("w2-in", "./same");
    assert_eq!(
        answer(&write("./w2//deeper/still/notes.txt", "w2-in")),
        Ok(String::new())
    );
    assert_eq!(
        std::fs::read_to_string(&path).ok().as_deref(),
        Some("./same")
    );
    put("w2-in", "");
    assert_eq!(answer(&write("w2/empty", "w2-in")), Ok(String::new()));
    assert_eq!(answer(&read("w2/empty", 0, "w2-empty")), Ok(String::new()));
    assert_eq!(ffi::get_slice("w2-empty").as_deref(), Some(""));
}

#[test]
/// A limit one byte too small, a missing entry, a folder, a missing argument and a
/// negative limit each fail with their stable message and publish nothing.
fn read_refuses_sizes_over_the_limit_missing_entries_and_arguments() {
    let root = store_root();
    put("w3-in", "abc");
    assert_eq!(answer(&write("w3", "w3-in")), Ok(String::new()));
    assert_eq!(answer(&read("w3", 3, "w3-out")), Ok(String::new()));
    assert_eq!(answer(&read("w3", i64::MAX, "w3-max")), Ok(String::new()));
    assert_eq!(ffi::get_slice("w3-out").as_deref(), Some("abc"));
    assert_eq!(ffi::get_slice("w3-max").as_deref(), Some("abc"));
    assert_eq!(
        answer(&read("w3", 2, "w3-small")),
        Err("store entry w3 exceeds limit 2".to_owned())
    );
    assert_eq!(ffi::get_slice("w3-small"), None);
    let missing = "no such store entry w3-absent";
    assert_eq!(
        answer(&read("w3-absent", 8, "w3-refused")),
        Err(missing.to_owned())
    );
    assert_eq!(
        completion(&read("w3-absent", 8, "w3-refused")),
        completed("read-ticket", Err(missing))
    );
    std::fs::create_dir_all(root.join("w3-folder")).expect("a folder entry");
    let folder = format!(
        "could not read store entry w3-folder: {}",
        std::fs::read(root.join("w3-folder")).expect_err("a folder cannot be read")
    );
    assert_eq!(
        answer(&read("w3-folder", 1 << 20, "w3-refused")),
        Err(folder.clone())
    );
    assert_eq!(
        completion(&read("w3-folder", 1 << 20, "w3-refused")),
        completed("read-ticket", Err(&folder))
    );
    let no_name = ask(READ, "t", vec![field(2, 8, ""), field(3, 0, "w3-refused")]);
    let no_limit = ask(
        READ,
        "t",
        vec![field(1, 0, "w3"), field(3, 0, "w3-refused")],
    );
    for (request, reason) in [
        (no_name, "store-read has no valid name"),
        (no_limit, "store-read has no valid limit"),
        (
            read("w3", -1, "w3-refused"),
            "store-read has no valid limit",
        ),
        (
            read("w3", i64::MIN, "w3-refused"),
            "store-read has no valid limit",
        ),
    ] {
        let reason = reason.to_owned();
        let ticket = request.ticket.clone();
        assert_eq!(answer(&request), Err(reason.clone()), "{request:?}");
        assert_eq!(
            completion(&request),
            completed(&ticket, Err(&reason)),
            "{request:?}"
        );
    }
    assert_eq!(
        ffi::get_slice("w3-refused"),
        None,
        "a refused read publishes nothing"
    );
}

#[test]
/// An entry that is not UTF-8, or carries a NUL no C string can hold, is refused with its
/// own message and publishes nothing.
fn read_refuses_non_utf8_and_nul_bearing_entries() {
    let root = store_root();
    std::fs::write(root.join("w4-bytes"), [0xFF, 0xFE, b'a']).expect("raw bytes");
    let not_utf8 = "store entry w4-bytes is not UTF-8";
    assert_eq!(answer(&read("w4-bytes", 3, "w4")), Err(not_utf8.to_owned()));
    assert_eq!(
        completion(&read("w4-bytes", 3, "w4")),
        completed("read-ticket", Err(not_utf8))
    );
    std::fs::write(root.join("w4-nul"), b"a\0b").expect("a NUL-bearing entry");
    let nul = "Host text contained a NUL byte, which no C string can carry";
    assert_eq!(answer(&read("w4-nul", 3, "w4")), Err(nul.to_owned()));
    assert_eq!(
        completion(&read("w4-nul", 3, "w4")),
        completed("read-ticket", Err(nul))
    );
    assert_eq!(ffi::get_slice("w4"), None);
}

#[test]
/// A write without a name or without its slice, and every kind naming `..`, an absolute
/// path or a path through `..`, fail with their stable message and touch nothing.
fn writes_reads_lists_and_deletes_refuse_names_that_escape_the_root() {
    let root = store_root();
    put("w5-in", "never");
    let no_name = ask(WRITE, "t", vec![field(2, 0, "w5-in")]);
    assert_eq!(
        answer(&no_name),
        Err("store-write has no valid name".to_owned())
    );
    assert_eq!(
        completion(&no_name),
        completed("t", Err("store-write has no valid name"))
    );
    let no_slice = "store-write slice is missing";
    assert_eq!(
        answer(&write("w5-noslice", "w5-absent")),
        Err(no_slice.to_owned())
    );
    assert_eq!(
        completion(&write("w5-noslice", "w5-absent")),
        completed("write-ticket", Err(no_slice))
    );
    assert!(!root.join("w5-noslice").exists());
    for name in ["..", "../w5", "/w5", "a/../w5", "a/b/../../../w5"] {
        let invalid = format!("invalid store entry {name}");
        for request in [
            write(name, "w5-in"),
            read(name, 1 << 20, "w5"),
            list(name),
            delete(name),
        ] {
            assert_eq!(answer(&request), Err(invalid.clone()), "{request:?}");
            assert_eq!(
                completion(&request),
                completed(&request.ticket, Err(&invalid)),
                "{request:?}"
            );
        }
    }
    assert!(
        !root.parent().expect("a parent").join("w5").exists(),
        "nothing escapes above the root"
    );
    assert!(!root.join("w5").exists());
    assert!(!Path::new("/w5").exists());
    assert_eq!(ffi::get_slice("w5"), None);
}

#[test]
/// A parent that is a file, a staged sibling that is a folder and a destination that is a
/// non-empty folder each fail with the OS's message and leave the destination as it was.
fn write_fails_when_the_file_system_refuses_it() {
    let root = store_root();
    put("w6-in", "text");
    std::fs::write(root.join("w6-parent"), "file").expect("a file where a folder is needed");
    let parent = failure(|| std::fs::create_dir_all(root.join("w6-parent")));
    assert_eq!(
        answer(&write("w6-parent/child", "w6-in")),
        Err(parent.clone())
    );
    assert_eq!(
        std::fs::read_to_string(root.join("w6-parent"))
            .ok()
            .as_deref(),
        Some("file")
    );
    std::fs::create_dir_all(root.join("w6-staged.tmp"))
        .expect("a folder where the staging file goes");
    let staged_path = temporary(&root.join("w6-staged"));
    let staged = failure(|| std::fs::write(&staged_path, "text"));
    assert_eq!(answer(&write("w6-staged", "w6-in")), Err(staged.clone()));
    assert!(!root.join("w6-staged").exists());
    std::fs::create_dir_all(root.join("w6-dest/kept")).expect("a non-empty destination");
    let swap = || -> std::io::Result<()> {
        std::fs::write(temporary(&root.join("w6-dest")), "text")?;
        std::fs::rename(temporary(&root.join("w6-dest")), root.join("w6-dest"))
    };
    let swap = failure(swap);
    assert_eq!(answer(&write("w6-dest", "w6-in")), Err(swap.clone()));
    assert_eq!(
        std::fs::read_dir(root.join("w6-dest"))
            .expect("the destination")
            .count(),
        1,
        "the folder keeps its own content"
    );
    #[cfg(unix)]
    for (message, expected) in [
        (parent, "store operation failed: File exists (os error 17)"),
        (
            staged,
            "store operation failed: Is a directory (os error 21)",
        ),
        (swap, "store operation failed: Is a directory (os error 21)"),
    ] {
        assert_eq!(message, expected);
    }
}

#[test]
/// A listing is a JSON array of the folder's entry names in byte order, folders included;
/// an empty folder lists `[]`, a missing folder or a file fails with the OS's message.
fn list_names_a_folder_in_byte_order_as_json() {
    let root = store_root();
    put("w7-in", "x");
    for name in [
        "w7/z",
        "w7/a",
        "w7/M",
        "w7/0",
        "w7/sub/inner",
        "w7/empty/placeholder",
    ] {
        assert_eq!(answer(&write(name, "w7-in")), Ok(String::new()), "{name}");
    }
    assert_eq!(answer(&delete("w7/empty/placeholder")), Ok(String::new()));
    for (folder, listed) in [
        ("w7", r#"["0","M","a","empty","sub","z"]"#),
        ("w7/sub", r#"["inner"]"#),
        ("w7/empty", "[]"),
        ("./w7/sub", r#"["inner"]"#),
    ] {
        assert_eq!(answer(&list(folder)), Ok(listed.to_owned()), "{folder}");
        assert_eq!(
            completion(&list(folder)),
            completed("list-ticket", Ok(listed)),
            "{folder}"
        );
    }
    assert_eq!(
        answer(&list("w7-absent")),
        Err(failure(|| std::fs::read_dir(root.join("w7-absent"))))
    );
    assert_eq!(
        answer(&list("w7/a")),
        Err(failure(|| std::fs::read_dir(root.join("w7/a"))))
    );
    let no_folder = ask(LIST, "t", vec![field(2, 0, "w7")]);
    assert_eq!(
        answer(&no_folder),
        Err("store-list has no valid folder".to_owned())
    );
    assert_eq!(
        completion(&no_folder),
        completed("t", Err("store-list has no valid folder"))
    );
}

/// A file name no UTF-8 decoding accepts, on a volume that holds such names (APFS refuses
/// them with EILSEQ, so macOS cannot reach the listing's refusal).
#[cfg(all(unix, not(target_os = "macos")))]
fn raw_name() -> std::ffi::OsString {
    use std::os::unix::ffi::OsStringExt;
    std::ffi::OsString::from_vec(vec![b'?', 0xFF])
}

#[cfg(windows)]
fn raw_name() -> std::ffi::OsString {
    use std::os::windows::ffi::OsStringExt;
    std::ffi::OsString::from_wide(&[0x61, 0xD800])
}

#[cfg(not(target_os = "macos"))]
#[test]
/// A folder holding an entry whose name is not UTF-8 cannot be listed as JSON text.
fn list_refuses_a_folder_holding_a_name_that_is_not_utf8() {
    let root = store_root();
    put("w8-in", "x");
    assert_eq!(answer(&write("w8/ok", "w8-in")), Ok(String::new()));
    std::fs::write(root.join("w8").join(raw_name()), "x").expect("a raw name");
    let raw = "store entry name is not UTF-8";
    assert_eq!(answer(&list("w8")), Err(raw.to_owned()));
    assert_eq!(completion(&list("w8")), completed("list-ticket", Err(raw)));
}

#[test]
/// A delete removes the entry and then reports it absent; a missing name and a folder
/// each fail with their stable message and the folder stays.
fn delete_removes_present_entries_and_reports_absent_ones() {
    let root = store_root();
    put("w9-in", "gone");
    assert_eq!(answer(&write("w9", "w9-in")), Ok(String::new()));
    assert_eq!(
        completion(&delete("w9")),
        completed("delete-ticket", Ok(""))
    );
    assert!(!root.join("w9").exists());
    let absent = failure(|| std::fs::remove_file(root.join("w9")));
    assert_eq!(answer(&delete("w9")), Err(absent.clone()));
    assert_eq!(
        completion(&delete("w9")),
        completed("delete-ticket", Err(&absent))
    );
    let no_name = ask(DELETE, "t", vec![field(2, 0, "w9")]);
    assert_eq!(
        answer(&no_name),
        Err("store-delete has no valid name".to_owned())
    );
    assert_eq!(
        completion(&no_name),
        completed("t", Err("store-delete has no valid name"))
    );
    std::fs::create_dir_all(root.join("w9-folder")).expect("a folder entry");
    assert_eq!(
        answer(&delete("w9-folder")),
        Err(failure(|| std::fs::remove_file(root.join("w9-folder"))))
    );
    assert!(root.join("w9-folder").is_dir());
    #[cfg(unix)]
    assert_eq!(
        absent,
        "store operation failed: No such file or directory (os error 2)"
    );
}

#[test]
/// Any capability the store does not answer is refused by name, known or not, and still
/// completes under its ticket.
fn answer_refuses_capabilities_beyond_the_store() {
    for (code, name) in [
        (1, "run"),
        (5, "fingerprint"),
        (10, "http"),
        (25, "process-stop"),
        (0, ""),
        (26, ""),
        (-1, ""),
        (100, ""),
    ] {
        let request = ask(code, "other-ticket", vec![field(1, 0, "x")]);
        let reason = format!("unsupported capability {name}");
        assert_eq!(answer(&request), Err(reason.clone()), "code {code}");
        assert_eq!(
            completion(&request),
            completed("other-ticket", Err(&reason)),
            "code {code}"
        );
        let bare = ask(code, "bare", vec![]);
        assert_eq!(
            completion(&bare),
            completed("bare", Err(&reason)),
            "code {code}"
        );
    }
}

#[test]
/// Every store completion is a COMPLETED touch under its ask's ticket: `down` with an
/// empty detail on success, not `down` with the reason on failure.
fn completion_carries_the_ticket_of_every_store_outcome() {
    let root = store_root();
    put("w11-in", "v");
    let ticket = "ticket-7f3a";
    let ok = Touch {
        kind: kind::COMPLETED,
        ordinal: 0,
        words: ticket.to_owned(),
        detail: String::new(),
        x: 0.,
        y: 0.,
        down: true,
        shift: false,
    };
    for request in [
        write("w11-folder/x", "w11-in"),
        write("w11", "w11-in"),
        read("w11", 1, "w11-out"),
        delete("w11"),
    ] {
        assert_eq!(completion(&reticketed(&request, ticket)), ok, "{request:?}");
    }
    assert_eq!(
        completion(&reticketed(&list("w11-folder"), ticket)),
        completed(ticket, Ok(r#"["x"]"#))
    );
    assert_eq!(ffi::get_slice("w11-out").as_deref(), Some("v"));
    assert!(!root.join("w11").exists());
    let absent = failure(|| std::fs::read_dir(root.join("w11-absent")));
    for (request, reason) in [
        (
            read("w11", -1, "k"),
            "store-read has no valid limit".to_owned(),
        ),
        (
            write("w11", "w11-missing"),
            "store-write slice is missing".to_owned(),
        ),
        (list("w11-absent"), absent),
        (
            delete("w11"),
            failure(|| std::fs::remove_file(root.join("w11"))),
        ),
        (
            ask(1, ticket, vec![]),
            "unsupported capability run".to_owned(),
        ),
    ] {
        assert_eq!(answer(&request), Err(reason.clone()), "{request:?}");
        assert_eq!(
            completion(&reticketed(&request, ticket)),
            completed(ticket, Err(&reason)),
            "{request:?}"
        );
    }
}

#[test]
/// An empty name is the root itself, not an entry beneath it, so read, write and delete
/// refuse it like `..`: a write otherwise stages `.tmp` inside the root before failing.
fn an_empty_entry_name_is_refused_like_every_other_escape() {
    let root = store_root();
    put("w12-in", "text");
    std::fs::write(root.join("w12-occupied"), "x").expect("a non-empty root");
    let invalid = || Err("invalid store entry ".to_owned());
    assert_eq!(
        [
            answer(&read("", 1 << 20, "w12")),
            answer(&write("", "w12-in")),
            answer(&delete("")),
        ],
        [invalid(), invalid(), invalid()]
    );
    assert_eq!(ffi::get_slice("w12"), None);
}
