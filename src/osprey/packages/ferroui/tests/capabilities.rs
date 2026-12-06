//! Tests for FerroUI's `choose-folder`, `save-file`, and `reveal` capabilities
//! ([GPUI-HOST-CAPABILITIES], [NATIVE-HOSTS-COVERAGE]).

use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use ferroui_base::input::LocalBoxFuture;
use ferroui_base::platform::storage::{
    FilePickerOpenOptions, FilePickerSaveOptions, FolderPickerOpenOptions, IStorageFolder,
    IStorageProvider, OpenFilePickerResult, SaveFilePickerResult,
};
use ferroui_base::threading::Dispatcher;
use ferroui_controls::testing::{TestServices, UnitTestApplication};
use ferroui_view::reactive::Owner;
use serde_json::json;

use crate::adapters::picker;
use crate::ffi;
use crate::host::Host;

use super::host_smoke::{argument, poll_ready, request, TestStorageItem};
use super::shown_from_json;

struct StubProvider {
    can_pick_folder: bool,
    folders: Result<Vec<Option<String>>, String>,
    can_save: bool,
    saved: Result<Option<Option<String>>, String>,
    disposed: Rc<Cell<usize>>,
}

impl ferroui_base::platform::storage::file_io::BclStorageProvider for StubProvider {
    fn can_open(&self) -> bool {
        false
    }
    fn open_file_picker_with_result_async(
        &self,
        _options: FilePickerOpenOptions,
    ) -> LocalBoxFuture<std::io::Result<OpenFilePickerResult>> {
        Box::pin(std::future::ready(Ok(OpenFilePickerResult::default())))
    }
    fn can_save(&self) -> bool {
        self.can_save
    }
    fn save_file_picker_with_result_async(
        &self,
        _options: FilePickerSaveOptions,
    ) -> LocalBoxFuture<std::io::Result<SaveFilePickerResult>> {
        let out = match &self.saved {
            Ok(Some(path)) => Ok(SaveFilePickerResult {
                file: Some(Rc::new(TestStorageItem::new(path, &self.disposed))),
                selected_file_type: None,
            }),
            Ok(None) => Ok(SaveFilePickerResult::default()),
            Err(msg) => Err(std::io::Error::other(msg.clone())),
        };
        Box::pin(std::future::ready(out))
    }
    fn can_pick_folder(&self) -> bool {
        self.can_pick_folder
    }
    fn open_folder_picker_async(
        &self,
        _options: FolderPickerOpenOptions,
    ) -> LocalBoxFuture<std::io::Result<Vec<Rc<dyn IStorageFolder>>>> {
        let out = match &self.folders {
            Ok(paths) => Ok(paths
                .iter()
                .map(|p| -> Rc<dyn IStorageFolder> {
                    Rc::new(TestStorageItem::new(p, &self.disposed))
                })
                .collect()),
            Err(msg) => Err(std::io::Error::other(msg.clone())),
        };
        Box::pin(std::future::ready(out))
    }
}

fn provider(
    can_pick_folder: bool,
    folders: Result<Vec<Option<String>>, String>,
    can_save: bool,
    saved: Result<Option<Option<String>>, String>,
    disposed: &Rc<Cell<usize>>,
) -> Rc<dyn IStorageProvider> {
    Rc::new(StubProvider {
        can_pick_folder,
        folders,
        can_save,
        saved,
        disposed: disposed.clone(),
    })
}

#[test]
fn choose_folder_handles_all_outcomes() {
    let disposed = Rc::new(Cell::new(0));
    let cant = provider(false, Ok(vec![]), false, Ok(None), &disposed);
    assert!(poll_ready(Box::pin(picker::choose_folder(cant)))
        .unwrap_err()
        .contains("no folder picker"));

    let cancelled = provider(true, Ok(vec![]), false, Ok(None), &disposed);
    assert_eq!(poll_ready(Box::pin(picker::choose_folder(cancelled))).unwrap(), "");

    let io_err = provider(true, Err("denied".into()), false, Ok(None), &disposed);
    assert!(poll_ready(Box::pin(picker::choose_folder(io_err))).is_err());

    let no_local = provider(true, Ok(vec![None]), false, Ok(None), &disposed);
    assert!(poll_ready(Box::pin(picker::choose_folder(no_local)))
        .unwrap_err()
        .contains("no local path"));
    assert_eq!(disposed.get(), 1);

    let ok = provider(true, Ok(vec![Some("/tmp/media".into())]), false, Ok(None), &disposed);
    assert_eq!(poll_ready(Box::pin(picker::choose_folder(ok))).unwrap(), "/tmp/media");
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

    let cant = provider(false, Ok(vec![]), false, Ok(None), &disposed);
    assert!(poll_ready(Box::pin(picker::save(cant, &ask("export.txt", "k"))))
        .unwrap_err()
        .contains("no save picker"));

    let missing_slice = provider(false, Ok(vec![]), true, Ok(None), &disposed);
    assert!(poll_ready(Box::pin(picker::save(missing_slice, &ask("export.txt", "no_such_slice"))))
        .unwrap_err()
        .contains("slice is missing"));

    ffi::put_slice("save_slice", "saved content Zoë").expect("put slice");

    let cancelled = provider(false, Ok(vec![]), true, Ok(None), &disposed);
    assert_eq!(
        poll_ready(Box::pin(picker::save(cancelled, &ask("export.txt", "save_slice")))).unwrap(),
        ""
    );

    let io_err = provider(false, Ok(vec![]), true, Err("disk".into()), &disposed);
    assert!(poll_ready(Box::pin(picker::save(io_err, &ask("", "save_slice")))).is_err());

    let no_local = provider(false, Ok(vec![]), true, Ok(Some(None)), &disposed);
    assert!(poll_ready(Box::pin(picker::save(no_local, &ask("export.txt", "save_slice"))))
        .unwrap_err()
        .contains("no local path"));
    assert_eq!(disposed.get(), 1);

    let ok = provider(false, Ok(vec![]), true, Ok(Some(Some(dest_str.clone()))), &disposed);
    let written_path = poll_ready(Box::pin(picker::save(ok, &ask("export.txt", "save_slice")))).unwrap();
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
        ];
        host.adopt_for_test(shown_from_json(
            &[("root", json!({"kind": "text", "text": "ok"}))],
            None,
            HashMap::new(),
            asks,
        ));
        host.answer_pending_for_test();
        Dispatcher::ui_thread().run_jobs(None);
    });

    let _ = std::fs::remove_dir_all(&dir);
}
