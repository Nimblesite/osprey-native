//! Tests for FerroUI's `choose-folder`, `save-file`, and `reveal` capabilities
//! ([GPUI-HOST-CAPABILITIES], [NATIVE-HOSTS-COVERAGE]).

use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use ferroui_base::threading::Dispatcher;
use ferroui_controls::testing::{TestServices, UnitTestApplication};
use ferroui_view::reactive::Owner;
use serde_json::json;

use crate::adapters::picker;
use crate::ffi;
use crate::host::Host;

use super::host_smoke::{answer, argument, folder_provider, poll_ready, refuses, request};
use super::shown_from_json;

#[test]
fn choose_folder_handles_all_outcomes() {
    let disposed = Rc::new(Cell::new(0));
    let cant = folder_provider(false, Ok(vec![]), false, Ok(None), &disposed);
    refuses(picker::choose_folder(cant), "no folder picker");

    let cancelled = folder_provider(true, Ok(vec![]), false, Ok(None), &disposed);
    assert_eq!(answer(picker::choose_folder(cancelled)), "");

    let io_err = folder_provider(true, Err("denied".into()), false, Ok(None), &disposed);
    assert!(poll_ready(Box::pin(picker::choose_folder(io_err))).is_err());

    let no_local = folder_provider(true, Ok(vec![None]), false, Ok(None), &disposed);
    refuses(picker::choose_folder(no_local), "no local path");
    assert_eq!(disposed.get(), 1);

    let ok = folder_provider(
        true,
        Ok(vec![Some("/tmp/media".into())]),
        false,
        Ok(None),
        &disposed,
    );
    assert_eq!(answer(picker::choose_folder(ok)), "/tmp/media");
    assert_eq!(disposed.get(), 2);
}

#[test]
fn save_file_writes_staged_slice_atomically_and_handles_all_outcomes() {
    let _serial = crate::ffi::test_support::serial();
    let dir = std::env::temp_dir().join(format!("ferroui-save-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let dest = dir.join("export.txt");
    let dest_str = dest.to_string_lossy().into_owned();
    let disposed = Rc::new(Cell::new(0));

    let ask = |name: &str, slice: &str| {
        request(
            15,
            "s1",
            vec![argument(1, 0, name), argument(2, 0, slice)],
        )
    };

    let cant = folder_provider(false, Ok(vec![]), false, Ok(None), &disposed);
    refuses(picker::save(cant, &ask("export.txt", "k")), "no save picker");

    let missing_slice = folder_provider(false, Ok(vec![]), true, Ok(None), &disposed);
    refuses(picker::save(missing_slice, &ask("export.txt", "no_such_slice")), "slice is missing");

    ffi::put_slice("save_slice", "saved content Zoë").expect("put slice");

    let cancelled = folder_provider(false, Ok(vec![]), true, Ok(None), &disposed);
    assert_eq!(answer(picker::save(cancelled, &ask("export.txt", "save_slice"))), "");

    let io_err = folder_provider(false, Ok(vec![]), true, Err("disk".into()), &disposed);
    assert!(poll_ready(Box::pin(picker::save(io_err, &ask("", "save_slice")))).is_err());

    let no_local = folder_provider(false, Ok(vec![]), true, Ok(Some(None)), &disposed);
    refuses(picker::save(no_local, &ask("export.txt", "save_slice")), "no local path");
    assert_eq!(disposed.get(), 1);

    let ok = folder_provider(false, Ok(vec![]), true, Ok(Some(Some(dest_str.clone()))), &disposed);
    let written_path = answer(picker::save(ok, &ask("export.txt", "save_slice")));
    assert_eq!(written_path, dest_str);
    assert_eq!(std::fs::read_to_string(&dest).expect("read saved"), "saved content Zoë");
    assert_eq!(disposed.get(), 2);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn reveal_validates_paths_and_host_dispatches_new_capabilities() {
    let _serial = crate::ffi::test_support::serial();
    let dir = std::env::temp_dir().join(format!("ferroui-reveal-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create reveal dir");
    let target = dir.join("item.txt");
    std::fs::write(&target, "hi").expect("write target");

    let reveal_ask = |path: &str| request(17, "r1", vec![argument(1, 0, path)]);

    assert!(picker::reveal_with(&reveal_ask("relative/file.txt"), |_| Ok(()))
        .unwrap_err()
        .contains("absolute path"));
    let missing = dir.join("missing.txt");
    assert!(picker::reveal_with(&reveal_ask(&missing.to_string_lossy()), |_| Ok(()))
        .unwrap_err()
        .contains("cannot find"));
    assert!(picker::reveal_with(&reveal_ask(&target.to_string_lossy()), |_| Err("viewer failed".into()))
        .unwrap_err()
        .contains("viewer failed"));

    let mut seen: Option<PathBuf> = None;
    let ok = picker::reveal_with(&reveal_ask(&target.to_string_lossy()), |p| {
        seen = Some(p.to_path_buf());
        Ok(())
    });
    assert_eq!(ok, Ok("{}".into()));
    assert_eq!(seen.as_deref(), Some(target.as_path()));

    // Dispatch choose-folder, save-file, and reveal through Host::answer_pending without opening UI panels.
    let _app = UnitTestApplication::start(TestServices::mock_platform_render_interface());
    let _ = ffi::Library::init();
    Owner::new_root().with(|| {
        let host = Host::new();
        let _root = host.element().mount();
        let asks = vec![
            request(14, "t-folder", vec![]),
            request(15, "t-save", vec![]),
            reveal_ask("relative-only"),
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
        std::thread::sleep(std::time::Duration::from_millis(80));
        Dispatcher::ui_thread().run_jobs(None);
    });

    let _ = std::fs::remove_dir_all(&dir);
}
