use super::{accepted, chosen, completion, dispatch, options, publish_chosen, reply, write_chosen};
use crate::events::{kind, Touch};
use crate::ffi;
use crate::host::HostView;
use crate::rows::{Ask, Field};
use crate::store;
use gpui_kit::TestAppContext;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll, Waker};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "osprey-gpui-platform-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir(&path).expect("platform sandbox");
        Self(path)
    }

    fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut context = Context::from_waker(Waker::noop());
    let mut future = Box::pin(future);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return output,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

fn ask(code: i64, ticket: &str) -> Ask {
    Ask {
        code,
        ticket: ticket.to_owned(),
        fields: vec![Field {
            field: 1,
            number: 0,
            text: "unused".to_owned(),
        }],
    }
}

#[test]
/// Extension acceptance covers case, normalization inputs, missing extensions and empty types.
fn chosen_file_extensions_and_paths_have_exact_completion_semantics() {
    let types = vec!["txt".to_owned(), "md".to_owned(), "tar.gz".to_owned()];
    for path in ["/tmp/notes.TXT", "/tmp/readme.Md", "relative.txt"] {
        assert!(accepted(Path::new(path), &types), "accepted {path}");
    }
    for path in [
        "/tmp/photo.png",
        "/tmp/Makefile",
        "/tmp/trailing.",
        "/tmp/archive.gz",
        "/tmp/archive.TAR.GZ",
        "/tmp/txt",
        ".txt",
    ] {
        assert!(!accepted(Path::new(path), &types), "refused {path}");
    }
    for path in ["/tmp/anything", "/tmp/Makefile", ""] {
        assert!(accepted(Path::new(path), &[]), "empty types accept {path}");
    }
    for (path, expected) in [
        (Some(PathBuf::from("/tmp/notes.txt")), "/tmp/notes.txt"),
        (Some(PathBuf::from("relative")), "relative"),
        (Some(PathBuf::new()), ""),
        (None, ""),
    ] {
        assert_eq!(chosen(path), expected, "chosen path {expected}");
    }
}

#[cfg(unix)]
#[test]
/// A non-UTF-8 extension is refused rather than lossily accepted.
fn non_utf8_extensions_are_not_accepted() {
    use std::os::unix::ffi::OsStringExt;
    let path = PathBuf::from(std::ffi::OsString::from_vec(vec![b'f', b'.', 0xff]));
    assert!(!accepted(&path, &["txt".to_owned()]));
    assert!(accepted(&path, &[]));
}

#[test]
/// Native path options select exactly one file or folder without a custom prompt.
fn prompt_options_are_single_selection_and_explicit() {
    for (files, directories) in [(true, false), (false, true), (false, false), (true, true)] {
        let options = options(files, directories);
        assert_eq!(options.files, files, "files flag");
        assert_eq!(options.directories, directories, "directories flag");
        assert!(!options.multiple, "native prompts choose one path");
        assert!(options.prompt.is_none(), "no synthetic prompt label");
    }
}

#[test]
/// Chosen-file publication skips disabled reads and otherwise shares strict bounded file reads.
fn chosen_content_is_published_only_when_requested() {
    let dir = TestDir::new();
    let path = dir.join("choice.txt");
    std::fs::write(&path, "chosen text").expect("chosen input");
    let missing = dir.join("missing");
    for (candidate, slice, limit) in [(&missing, "", 100), (&missing, "unused", 0), (&path, "", 0)]
    {
        assert_eq!(
            publish_chosen(candidate, slice, limit),
            Ok(()),
            "disabled read"
        );
    }
    assert_eq!(publish_chosen(&path, "platform-chosen", 11), Ok(()));
    assert_eq!(
        ffi::get_slice("platform-chosen").as_deref(),
        Some("chosen text")
    );
    assert_eq!(
        publish_chosen(&path, "platform-small", 5).err().as_deref(),
        Some("6 bytes exceeds the 5 byte limit")
    );
    let nul = dir.join("nul.txt");
    std::fs::write(&nul, b"a\0b").expect("NUL-bearing chosen input");
    assert_eq!(
        publish_chosen(&nul, "platform-nul", 3).err().as_deref(),
        Some("Host text contained a NUL byte, which no C string can carry")
    );
    assert!(publish_chosen(&missing, "platform-missing", 10).is_err());
}

#[test]
/// Save writes replace the destination through its sibling and preserve filesystem failures.
fn chosen_save_writes_atomically_and_reports_refusals() {
    let dir = TestDir::new();
    let path = dir.join("saved.txt");
    std::fs::write(&path, "old").expect("old save");
    assert_eq!(write_chosen(&path, "new\n🦀"), Ok(()));
    assert_eq!(
        std::fs::read_to_string(&path).ok().as_deref(),
        Some("new\n🦀")
    );
    assert!(
        !store::temporary(&path).exists(),
        "staged sibling renamed away"
    );
    let missing = dir.join("absent/child");
    let expected = std::fs::write(store::temporary(&missing), "x")
        .expect_err("no parent")
        .to_string();
    assert_eq!(
        write_chosen(&missing, "x").err().as_deref(),
        Some(expected.as_str())
    );
    let staged_folder = dir.join("staged");
    std::fs::create_dir(store::temporary(&staged_folder)).expect("staging folder");
    let expected = std::fs::write(store::temporary(&staged_folder), "x")
        .expect_err("folder stage")
        .to_string();
    assert_eq!(
        write_chosen(&staged_folder, "x").err().as_deref(),
        Some(expected.as_str())
    );
    let destination = dir.join("destination");
    std::fs::create_dir(&destination).expect("destination folder");
    let staged = store::temporary(&destination);
    std::fs::write(&staged, "x").expect("first stage");
    let expected = std::fs::rename(&staged, &destination)
        .expect_err("folder destination")
        .to_string();
    assert_eq!(
        write_chosen(&destination, "x").err().as_deref(),
        Some(expected.as_str())
    );
}

#[test]
/// Both prompt-channel failure layers keep their original messages.
fn prompt_replies_surface_cancellation_and_refusal() {
    let ok = std::future::ready(Ok::<Result<&str, &str>, &str>(Ok("selected")));
    assert_eq!(block_on(reply(ok)), Ok("selected"));
    let refused = std::future::ready(Ok::<Result<&str, &str>, &str>(Err("refused")));
    assert_eq!(block_on(reply(refused)).err().as_deref(), Some("refused"));
    let cancelled = std::future::ready(Err::<Result<&str, &str>, &str>("cancelled"));
    assert_eq!(
        block_on(reply(cancelled)).err().as_deref(),
        Some("cancelled")
    );
}

#[test]
/// Synchronous platform completions retain the ticket and full touch shape.
fn platform_completion_preserves_success_and_failure_receipts() {
    for (code, ticket, result) in [
        (17, "revealed", Ok("{}".to_owned())),
        (13, "bad-choice", Err("bad extension".to_owned())),
    ] {
        let touch = completion(&ask(code, ticket), result.clone());
        assert_eq!(touch.kind, kind::COMPLETED);
        assert_eq!(touch.words, ticket);
        assert_eq!(touch.detail, result.clone().unwrap_or_else(|error| error));
        assert_eq!(touch.down, result.is_ok());
        assert_eq!(
            (touch.ordinal, touch.x, touch.y, touch.shift),
            (0, 0.0, 0.0, false)
        );
    }
    assert_eq!(
        completion(&ask(19, "cancel",), Ok(String::new())),
        Touch {
            kind: kind::COMPLETED,
            ordinal: 0,
            words: "cancel".to_owned(),
            detail: String::new(),
            x: 0.0,
            y: 0.0,
            down: true,
            shift: false,
        }
    );
}

#[gpui_kit::test]
/// Headless GPUI windows drive reveal, validation and every native prompt through real replies.
fn native_dispatch_covers_reveal_prompt_choices_cancellation_and_save(app: &mut TestAppContext) {
    let dir = TestDir::new();
    let text_file = dir.join("CHOICE.TXT");
    let image_file = dir.join("choice.png");
    std::fs::write(&text_file, "native panel text").expect("chosen text");
    std::fs::write(&image_file, "not text").expect("rejected choice");
    app.update(gpui_kit::init);
    let window = app.add_window(|_, _| HostView::new(None));
    app.update(|cx| {
        window
            .update(cx, |_, window, cx| {
                let mut relative = ask(17, "relative-reveal");
                relative.fields[0].text = "relative/path".to_owned();
                let touch = dispatch(&relative, window, cx).expect("synchronous refusal");
                assert_eq!(touch.detail, "Reveal needs an absolute path");
                assert!(!touch.down);
                let unsupported = dispatch(&ask(19, "unsupported"), window, cx).expect("refusal");
                assert_eq!(unsupported.detail, "unsupported capability cancel");
                let mut invalid = ask(13, "invalid-choice");
                invalid.fields[0].text = ".TXT".to_owned();
                let touch = dispatch(&invalid, window, cx).expect("validation refusal");
                assert_eq!(touch.detail, "choose-file has no valid limit");
                let mut save = ask(15, "missing-save-input");
                save.fields = vec![
                    Field {
                        field: 1,
                        number: 0,
                        text: "name.txt".to_owned(),
                    },
                    Field {
                        field: 2,
                        number: 0,
                        text: "absent-save-slice".to_owned(),
                    },
                ];
                let touch = dispatch(&save, window, cx).expect("save refusal");
                assert_eq!(touch.detail, "save-file slice is missing");
            })
            .expect("host window")
    });
    let mut choose = ask(13, "choose-accepted");
    choose.fields = vec![
        Field {
            field: 1,
            number: 0,
            text: ".TXT".to_owned(),
        },
        Field {
            field: 2,
            number: 100,
            text: String::new(),
        },
        Field {
            field: 3,
            number: 0,
            text: "native-choice-output".to_owned(),
        },
    ];
    let pending = app.update(|cx| {
        window
            .update(cx, |_, window, cx| dispatch(&choose, window, cx))
            .expect("window")
    });
    assert!(
        pending.is_none(),
        "accepted prompt completes asynchronously"
    );
    assert!(app.did_prompt_for_paths());
    app.simulate_path_prompt_response(|options| {
        assert!(options.files && !options.directories && !options.multiple);
        Some(vec![text_file.clone()])
    });
    app.run_until_parked();
    assert_eq!(
        ffi::get_slice("native-choice-output").as_deref(),
        Some("native panel text")
    );
    let mut reject = choose.clone();
    reject.ticket = "choose-rejected".to_owned();
    reject.fields[2].text = "native-rejected-output".to_owned();
    let pending = app.update(|cx| {
        window
            .update(cx, |_, window, cx| dispatch(&reject, window, cx))
            .expect("window")
    });
    assert!(pending.is_none());
    app.simulate_path_prompt_response(|_| Some(vec![image_file.clone()]));
    app.run_until_parked();
    assert_eq!(ffi::get_slice("native-rejected-output"), None);
    let pending = app.update(|cx| {
        window
            .update(cx, |_, window, cx| dispatch(&choose, window, cx))
            .expect("window")
    });
    assert!(pending.is_none());
    app.simulate_path_prompt_response(|_| None);
    app.run_until_parked();
    let folder = ask(14, "choose-folder");
    let pending = app.update(|cx| {
        window
            .update(cx, |_, window, cx| dispatch(&folder, window, cx))
            .expect("window")
    });
    assert!(pending.is_none());
    app.simulate_path_prompt_response(|options| {
        assert!(!options.files && options.directories && !options.multiple);
        Some(vec![dir.0.clone()])
    });
    app.run_until_parked();
    ffi::put_slice("native-save-input", "saved through GPUI").expect("save input");
    let mut save = ask(15, "save-accepted");
    save.fields = vec![
        Field {
            field: 1,
            number: 0,
            text: "suggested.txt".to_owned(),
        },
        Field {
            field: 2,
            number: 0,
            text: "native-save-input".to_owned(),
        },
    ];
    let pending = app.update(|cx| {
        window
            .update(cx, |_, window, cx| dispatch(&save, window, cx))
            .expect("window")
    });
    assert!(pending.is_none());
    assert!(app.did_prompt_for_new_path());
    let destination = dir.join("actual.txt");
    app.simulate_new_path_selection(|suggested| {
        assert_eq!(
            suggested,
            Path::new(&crate::home().expect("home directory"))
        );
        Some(destination.clone())
    });
    app.run_until_parked();
    assert_eq!(
        std::fs::read_to_string(&destination).ok().as_deref(),
        Some("saved through GPUI")
    );
    let pending = app.update(|cx| {
        window
            .update(cx, |_, window, cx| dispatch(&save, window, cx))
            .expect("window")
    });
    assert!(pending.is_none());
    app.simulate_new_path_selection(|_| None);
    app.run_until_parked();
}
