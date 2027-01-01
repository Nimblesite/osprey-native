//! Tests for FerroUI C ABI host's `choose-folder`, `save-file`, `reveal`, and process capabilities
//! ([NATIVE-HOST-CAPABILITIES], [NATIVE-HOSTS-COVERAGE]).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use serde_json::json;

use crate::adapters::picker::{self, PickerBackend};
use crate::cabi;
use crate::ffi;
use crate::host::Host;

use crate::adapters::tests::{ask as request, field as argument};
use super::{on_ui_thread, shown_from_json};

pub(super) struct FakePicker {
    pub can_open: bool,
    pub can_pick_folder: bool,
    pub can_save: bool,
    pub file: Result<Option<PathBuf>, String>,
    pub folder: Result<Option<PathBuf>, String>,
    pub save: Result<Option<PathBuf>, String>,
}

impl FakePicker {
    pub(super) fn none() -> Self {
        Self {
            can_open: false,
            can_pick_folder: false,
            can_save: false,
            file: Ok(None),
            folder: Ok(None),
            save: Ok(None),
        }
    }
}

impl PickerBackend for FakePicker {
    fn can_open(&self) -> bool {
        self.can_open
    }
    fn can_pick_folder(&self) -> bool {
        self.can_pick_folder
    }
    fn can_save(&self) -> bool {
        self.can_save
    }
    fn open_file(&self, _types: &[String]) -> Result<Option<PathBuf>, String> {
        self.file.clone()
    }
    fn open_folder(&self) -> Result<Option<PathBuf>, String> {
        self.folder.clone()
    }
    fn save_file(&self, _suggested: &str) -> Result<Option<PathBuf>, String> {
        self.save.clone()
    }
}

#[test]
fn choose_folder_handles_all_outcomes() {
    let cant = FakePicker::none();
    assert!(picker::choose_folder_with(&cant)
        .unwrap_err()
        .contains("no folder picker"));

    let cancelled = FakePicker {
        can_pick_folder: true,
        ..cant
    };
    assert_eq!(picker::choose_folder_with(&cancelled).unwrap(), "");

    let io_err = FakePicker {
        folder: Err("denied".into()),
        ..cancelled
    };
    assert!(picker::choose_folder_with(&io_err).is_err());

    let ok = FakePicker {
        folder: Ok(Some(PathBuf::from("/tmp/media"))),
        ..io_err
    };
    assert_eq!(picker::choose_folder_with(&ok).unwrap(), "/tmp/media");
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ferroui-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn save_file_writes_staged_slice_atomically_and_handles_all_outcomes() {
    let _serial = crate::ffi::test_support::serial();
    let dir = temp_dir("save-test");
    let dest = dir.join("export.txt");
    let dest_str = dest.to_string_lossy().into_owned();

    let ask = |name: &str, slice: &str| {
        request(
            15,
            "s1",
            vec![argument(1, 0, name), argument(2, 0, slice)],
        )
    };

    let base = FakePicker::none();
    assert!(picker::save_with(&base, &ask("export.txt", "k"))
        .unwrap_err()
        .contains("no save picker"));

    let can_save = FakePicker { can_save: true, ..base };
    assert!(picker::save_with(&can_save, &ask("export.txt", "no_such_slice"))
        .unwrap_err()
        .contains("slice is missing"));

    ffi::put_slice("save_slice", "saved content Zoë").expect("put slice");
    assert_eq!(
        picker::save_with(&can_save, &ask("export.txt", "save_slice")).unwrap(),
        ""
    );

    let io_err = FakePicker {
        save: Err("disk".into()),
        ..can_save
    };
    assert!(picker::save_with(&io_err, &ask("", "save_slice")).is_err());

    let ok = FakePicker {
        save: Ok(Some(dest.clone())),
        ..io_err
    };
    let written_path = picker::save_with(&ok, &ask("export.txt", "save_slice")).unwrap();
    assert_eq!(written_path, dest_str);
    assert_eq!(
        std::fs::read_to_string(&dest).expect("read saved"),
        "saved content Zoë"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn reveal_validates_paths_and_host_dispatches_new_capabilities() {
    let _serial = crate::ffi::test_support::serial();
    let dir = temp_dir("reveal-test");
    let target = dir.join("item.txt");
    std::fs::write(&target, "hi").expect("write target");

    let reveal_ask = |path: &str| request(17, "r1", vec![argument(1, 0, path)]);

    assert!(picker::reveal_with(&reveal_ask("relative/file.txt"), |_| Ok(()))
        .unwrap_err()
        .contains("absolute path"));
    let missing = dir.join("missing.txt");
    assert!(
        picker::reveal_with(&reveal_ask(&missing.to_string_lossy()), |_| Ok(()))
            .unwrap_err()
            .contains("cannot find")
    );
    assert!(
        picker::reveal_with(&reveal_ask(&target.to_string_lossy()), |_| Err("viewer failed".into()))
            .unwrap_err()
            .contains("viewer failed")
    );

    let mut seen: Option<PathBuf> = None;
    let ok = picker::reveal_with(&reveal_ask(&target.to_string_lossy()), |p| {
        seen = Some(p.to_path_buf());
        Ok(())
    });
    assert_eq!(ok, Ok("{}".into()));
    assert_eq!(seen.as_deref(), Some(target.as_path()));
    let _ = picker::reveal_command(&target);

    on_ui_thread(|| {
        let _ = ffi::Library::init();
        let root = cabi::create("Border").expect("root");
        let host = Host::new();
        host.attach(root).expect("attach");
        host.set_picker(Arc::new(FakePicker {
            can_open: true,
            can_pick_folder: true,
            can_save: true,
            ..FakePicker::none()
        }));
        let asks = vec![
            request(13, "t-file", vec![argument(2, 100, ""), argument(3, 0, "s")]),
            request(14, "t-folder", vec![]),
            request(15, "t-save", vec![]),
            request(17, "r-rel", vec![argument(1, 0, "relative-only")]),
            request(
                11,
                "t-process-run-ok",
                vec![
                    argument(1, 0, "process"),
                    argument(2, 0, "run"),
                    argument(3, 0, "executable"),
                    argument(3, 0, "/bin/echo"),
                    argument(4, 1_000, ""),
                    argument(5, 64, ""),
                    argument(6, 0, "cap-run-slice"),
                ],
            ),
            request(
                11,
                "t-process-run-cancel",
                vec![
                    argument(1, 0, "process"),
                    argument(2, 0, "run"),
                    argument(3, 0, "executable"),
                    argument(3, 0, "/bin/sleep"),
                    argument(3, 0, "argv"),
                    argument(3, 0, "2"),
                    argument(4, 3_000, ""),
                    argument(5, 64, ""),
                    argument(6, 0, "cap-cancel-slice"),
                ],
            ),
            request(19, "t-cancel-run", vec![argument(1, 0, "t-process-run-cancel")]),
        ];
        host.adopt_for_test(shown_from_json(
            &[("root", json!({"kind": "text", "text": "ok"}))],
            None,
            HashMap::new(),
            asks,
        ));
        host.answer_pending_for_test();
        std::thread::sleep(std::time::Duration::from_millis(20));
        cabi::run_jobs().expect("run UI jobs");
        cabi::frame_clear(root);
        cabi::release(root);
    });

    let _ = std::fs::remove_dir_all(&dir);
}
