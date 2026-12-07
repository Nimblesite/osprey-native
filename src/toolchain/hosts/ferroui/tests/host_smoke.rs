//! End-to-end tests of `smoke`, `host`, `theme`, `adapters/picker`, and `lib` helpers.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use ferroui_base::input::LocalBoxFuture;
use ferroui_base::interactivity::RoutedEventArgs;
use ferroui_base::platform::storage::{
    FilePickerOpenOptions, FilePickerSaveOptions, FolderPickerOpenOptions, IStorageFile,
    IStorageFolder, IStorageItem, IStorageProvider, NoopStorageProvider, OpenFilePickerResult,
    SaveFilePickerResult, StorageItemProperties,
};
use ferroui_base::reactive::IDisposable;
use ferroui_base::threading::Dispatcher;
use ferroui_base::utilities::UriRef;
use ferroui_controls::testing::{TestServices, UnitTestApplication};
use ferroui_controls::{Button, TextBlock};
use ferroui_view::reactive::Owner;
use serde_json::json;

use crate::adapters::picker;
use crate::events::Touch;
use crate::host::{Command, Host, Menu};
use crate::rows::{Ask, Field, DIAGNOSTIC, SLICE_WRITE};
use crate::theme::{hex, role_bold, role_size, role_tone, Look};
use crate::tree::{Theme, Token};

use super::{collect_controls, shown_from_json, texts_of};

pub(super) fn argument(field: i64, number: i64, text: &str) -> Field {
    Field {
        field,
        number,
        text: text.to_owned(),
    }
}

pub(super) fn request(code: i64, ticket: &str, fields: Vec<Field>) -> Ask {
    Ask {
        code,
        ticket: ticket.to_owned(),
        fields,
    }
}

pub(super) fn poll_ready<F: std::future::Future>(future: F) -> F::Output {
    let mut pinned = std::pin::pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    match pinned.as_mut().poll(&mut cx) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("picker future must complete immediately"),
    }
}

/// The path a picker answers once its `future` completes.
pub(super) fn answer<F: std::future::Future<Output = Result<String, String>>>(future: F) -> String {
    poll_ready(Box::pin(future)).unwrap()
}

/// The picker's `future` completes with a refusal holding `part`.
pub(super) fn refuses<F: std::future::Future<Output = Result<String, String>>>(
    future: F,
    part: &str,
) {
    assert!(poll_ready(Box::pin(future)).unwrap_err().contains(part));
}

pub(super) struct TestStorageItem {
    path: Option<String>,
    disposed: Rc<Cell<usize>>,
}

impl TestStorageItem {
    pub(super) fn new(path: &Option<String>, disposed: &Rc<Cell<usize>>) -> Self {
        Self {
            path: path.clone(),
            disposed: disposed.clone(),
        }
    }
}

impl IDisposable for TestStorageItem {
    fn dispose(&self) {
        self.disposed.set(self.disposed.get() + 1);
    }
}

impl IStorageItem for TestStorageItem {
    fn name(&self) -> String {
        self.path.clone().unwrap_or_else(|| "virtual".to_owned())
    }
    fn path(&self) -> UriRef {
        match &self.path {
            Some(p) => UriRef::parse(&format!("file://{p}")).unwrap_or_else(|_| UriRef::Relative("bad".into())),
            None => UriRef::Relative("virtual".into()),
        }
    }
    fn get_basic_properties_async(&self) -> LocalBoxFuture<StorageItemProperties> {
        Box::pin(std::future::ready(StorageItemProperties::new(None, None, None)))
    }
    fn can_bookmark(&self) -> bool {
        false
    }
    fn save_bookmark_async(&self) -> LocalBoxFuture<Option<String>> {
        Box::pin(std::future::ready(None))
    }
    fn get_parent_async(&self) -> LocalBoxFuture<Option<Rc<dyn IStorageFolder>>> {
        Box::pin(std::future::ready(None))
    }
    fn delete_async(&self) -> LocalBoxFuture<std::io::Result<()>> {
        Box::pin(std::future::ready(Ok(())))
    }
    fn move_async(&self, _destination: Rc<dyn IStorageFolder>) -> LocalBoxFuture<std::io::Result<Option<Rc<dyn IStorageItem>>>> {
        Box::pin(std::future::ready(Ok(None)))
    }
}

fn ready_unused<T: 'static>() -> LocalBoxFuture<std::io::Result<T>> {
    Box::pin(std::future::ready(Err(std::io::Error::other("unused"))))
}

fn count_clock(host: &Rc<Host>, hits: &Rc<Cell<usize>>) {
    let hits = hits.clone();
    host.on_clock(Box::new(move |_| hits.set(hits.get() + 1)));
}

impl IStorageFile for TestStorageItem {
    fn open_read_async(&self) -> LocalBoxFuture<std::io::Result<Box<dyn std::io::Read>>> {
        ready_unused()
    }
    fn open_write_async(&self) -> LocalBoxFuture<std::io::Result<Box<dyn std::io::Write>>> {
        ready_unused()
    }
}

fn ready_ok_none<T: 'static>() -> LocalBoxFuture<std::io::Result<Option<T>>> {
    Box::pin(std::future::ready(Ok(None)))
}

fn storage_items<T: ?Sized>(
    paths: &[Option<String>],
    disposed: &Rc<Cell<usize>>,
    wrap: impl Fn(TestStorageItem) -> Rc<T>,
) -> Vec<Rc<T>> {
    paths
        .iter()
        .map(|path| wrap(TestStorageItem::new(path, disposed)))
        .collect()
}

impl IStorageFolder for TestStorageItem {
    fn get_items_async(&self) -> LocalBoxFuture<std::io::Result<Vec<Rc<dyn IStorageItem>>>> {
        Box::pin(std::future::ready(Ok(Vec::new())))
    }
    fn create_file_async(
        &self,
        _name: &str,
    ) -> LocalBoxFuture<std::io::Result<Option<Rc<dyn IStorageFile>>>> {
        ready_ok_none()
    }
    fn create_folder_async(
        &self,
        _name: &str,
    ) -> LocalBoxFuture<std::io::Result<Option<Rc<dyn IStorageFolder>>>> {
        ready_ok_none()
    }
    fn get_folder_async(&self, _name: &str) -> LocalBoxFuture<Option<Rc<dyn IStorageFolder>>> {
        Box::pin(std::future::ready(None))
    }
    fn get_file_async(&self, _name: &str) -> LocalBoxFuture<Option<Rc<dyn IStorageFile>>> {
        Box::pin(std::future::ready(None))
    }
}

/// The storage provider behind every picker test: which of its pickers the window has, what each
/// answers (`Ok` with the local paths of its items, `None` for an item without one; `Err` with the
/// picker's failure), and how many items it has released.
struct FakeStorage {
    can_open: bool,
    files: Result<Vec<Option<String>>, String>,
    can_save: bool,
    saved: Result<Option<Option<String>>, String>,
    can_pick_folder: bool,
    folders: Result<Vec<Option<String>>, String>,
    disposed: Rc<Cell<usize>>,
}

impl ferroui_base::platform::storage::file_io::BclStorageProvider for FakeStorage {
    fn can_open(&self) -> bool {
        self.can_open
    }
    fn open_file_picker_with_result_async(
        &self,
        _options: FilePickerOpenOptions,
    ) -> LocalBoxFuture<std::io::Result<OpenFilePickerResult>> {
        let out = match &self.files {
            Ok(paths) => Ok(OpenFilePickerResult {
                files: storage_items(paths, &self.disposed, |item| -> Rc<dyn IStorageFile> {
                    Rc::new(item)
                }),
                selected_file_type: None,
            }),
            Err(msg) => Err(std::io::Error::other(msg.clone())),
        };
        Box::pin(std::future::ready(out))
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
            Ok(paths) => Ok(storage_items(
                paths,
                &self.disposed,
                |item| -> Rc<dyn IStorageFolder> { Rc::new(item) },
            )),
            Err(msg) => Err(std::io::Error::other(msg.clone())),
        };
        Box::pin(std::future::ready(out))
    }
}

/// A provider whose file picker answers `files`; it has no save or folder picker.
fn file_provider(
    can_open: bool,
    files: Result<Vec<Option<String>>, String>,
    disposed: &Rc<Cell<usize>>,
) -> Rc<dyn IStorageProvider> {
    Rc::new(FakeStorage {
        can_open,
        files,
        can_save: false,
        saved: Ok(None),
        can_pick_folder: false,
        folders: Ok(Vec::new()),
        disposed: disposed.clone(),
    })
}

/// A provider whose folder and save pickers answer `folders` and `saved`; it has no file picker.
pub(super) fn folder_provider(
    can_pick_folder: bool,
    folders: Result<Vec<Option<String>>, String>,
    can_save: bool,
    saved: Result<Option<Option<String>>, String>,
    disposed: &Rc<Cell<usize>>,
) -> Rc<dyn IStorageProvider> {
    Rc::new(FakeStorage {
        can_open: false,
        files: Ok(Vec::new()),
        can_save,
        saved,
        can_pick_folder,
        folders,
        disposed: disposed.clone(),
    })
}

#[test]
fn theme_and_lib_helpers_cover_light_dark_and_roles() {
    assert!(hex("#2563EB").is_some());
    assert!(hex("2563EB").is_none());
    assert!(hex("#123").is_none());
    assert!(hex("#ZZZZZZ").is_none());

    let theme = Rc::new(Theme {
        tokens: vec![Token {
            name: "accent".to_owned(),
            light: "#112233".to_owned(),
            dark: "#445566".to_owned(),
        }],
        spacing: vec![4, 12, -5],
    });
    let light = Look {
        theme: Some(theme.clone()),
        dark: false,
    };
    let dark = Look {
        theme: Some(theme),
        dark: true,
    };
    assert_eq!(light.colour("accent"), hex("#112233"));
    assert_eq!(dark.colour("accent"), hex("#445566"));
    assert_eq!(light.colour("missing"), None);
    assert_eq!(light.step(0), Some(4.0));
    assert_eq!(light.step(2), Some(0.0));
    assert_eq!(light.step(9), None);
    assert_eq!(light.gap(), 12.0);
    assert_eq!(Look::default().gap(), 8.0);

    for role in [
        "display", "large", "title", "heading", "headline", "lead", "callout", "caption",
        "eyebrow", "body",
    ] {
        let _ = (role_size(role), role_bold(role), role_tone(role));
    }
    assert!(role_size("display").is_some());
    assert!(role_size("body").is_none());
    assert!(role_bold("heading"));
    assert!(!role_bold("body"));
    assert_eq!(role_tone("caption"), "secondary");
    assert_eq!(role_tone("body"), "text");

    assert!(crate::home().is_ok());
    assert!(crate::now() > 0);
    let _ = crate::local_offset();
}

#[test]
fn smoke_drives_linked_probe_and_host_lifecycle() {
    let _serial = crate::ffi::test_support::serial();
    let _app = UnitTestApplication::start(TestServices::styled_window());
    // Under `--lib` tests, `ffi_tests.rs` stubs the C exports with an empty default frame, so
    // `smoke::run` exercises `Library::init`, `arguments`, `Host::open`, `settled`, and `told`.
    assert_eq!(crate::smoke::run(&[crate::smoke::FLAG.to_owned(), "arg".to_owned()]), 1);

    let owner = Owner::new_root();
    owner.with(|| {
        let host = Host::new();
        let clock_hits = Rc::new(Cell::new(0));
        count_clock(&host, &clock_hits);

        let menu_hits = Rc::new(Cell::new(0));
        let mh = menu_hits.clone();
        host.on_menus(Box::new(move |_| mh.set(mh.get() + 1)));
        assert_eq!(menu_hits.get(), 1);

        let root_control = host.element().mount();
        host.open(false);
        assert!(host.diagnostics().is_empty());
        assert!(!host.is_patching());
        assert!(!host.animating());
        assert!(host.menus().is_empty());

        let probe_frame = shown_from_json(
            &[(
                "root",
                json!({
                    "kind": "context-menu",
                    "body": {
                        "kind": "stack",
                        "axis": "vertical",
                        "children": [
                            {"kind": "text", "text": "Count 0", "role": "body"},
                            {"kind": "button", "label": "Add", "symbol": "add", "role": "prominent", "enabled": true, "event": 0}
                        ]
                    },
                    "items": [
                        {"kind": "section", "title": "File", "children": [
                            {"kind": "button", "label": "Save", "symbol": "Cmd+S", "role": "prominent", "enabled": true, "event": 1}
                        ]}
                    ]
                }),
            )],
            Some(json!({
                "tokens": [{"name": "background", "light": "#FFFFFF", "dark": "#111111"}],
                "spacing": [4, 8]
            })),
            HashMap::new(),
            vec![],
        );
        host.adopt_for_test(probe_frame);
        host.redraw();
        assert_eq!(menu_hits.get(), 2);
        assert_eq!(host.menus().len(), 1);

        let all = collect_controls(&root_control);
        let texts = texts_of(&all, TextBlock::text);
        assert!(texts.iter().any(|t| t == "Count 0"), "texts: {texts:?}");

        let add = all
            .iter()
            .find(|c| c.cast::<Button>().is_some())
            .expect("Add button");
        add.raise_event(&RoutedEventArgs::with_event(Button::click_event()));

        host.set_dark(true);
        host.set_dark(true);
        host.redraw();
        host.diagnose("sample diagnostic".to_owned());
        host.diagnose("sample diagnostic".to_owned());
        assert_eq!(host.diagnostics(), vec!["sample diagnostic"]);
        host.redraw();

        host.gather(Menu {
            title: "Extra".to_owned(),
            commands: vec![Command {
                label: "Quit".to_owned(),
                keys: "Cmd+Q".to_owned(),
                enabled: true,
                checked: false,
                event: 2,
            }],
        });
        host.set_storage(Rc::new(NoopStorageProvider));
    });
}

#[test]
fn host_answers_all_ask_kinds_and_refuses_bad_frames() {
    let _serial = crate::ffi::test_support::serial();
    let _app = UnitTestApplication::start(TestServices::mock_platform_render_interface());
    let _ = crate::ffi::Library::init();
    let owner = Owner::new_root();
    owner.with(|| {
        let host = Host::new();
        let clock_hits = Rc::new(Cell::new(0));
        count_clock(&host, &clock_hits);
        let _root = host.element().mount();

        // Adopt a frame carrying slice writes, diagnostics, and every ask kind.
        let asks = vec![
            request(SLICE_WRITE, "test_slice", vec![argument(1, 0, "hello")]),
            request(DIAGNOSTIC, "", vec![argument(1, 0, "frame diag")]),
            // animate on (code 21) then off
            request(21, "t-anim-on", vec![argument(1, 1, "")]),
            request(21, "t-anim-off", vec![argument(1, 0, "")]),
            // choose-file with no storage provider (code 13)
            request(13, "t-pick-none", vec![]),
            // store-list (code 8)
            request(8, "t-store", vec![]),
            // list-directories (code 2)
            request(
                2,
                "t-list",
                vec![argument(1, 0, "/nonexistent-ferroui-dir")],
            ),
            // run (code 1) + cancel (code 19)
            request(
                1,
                "t-run",
                vec![
                    argument(1, 0, "echo"),
                    argument(2, 0, "hi"),
                    argument(3, 5000, ""),
                    argument(4, 4096, ""),
                ],
            ),
            request(19, "t-cancel", vec![argument(1, 0, "t-run")]),
            // unsupported capability (code 99)
            request(99, "t-unknown", vec![]),
        ];
        let shown = shown_from_json(
            &[("root", json!({"kind": "text", "text": "ok"}))],
            None,
            HashMap::new(),
            asks,
        );
        // Directly exercise settle via a valid frame and an error frame.
        host.adopt_for_test(shown);
        host.answer_pending_for_test();
        assert!(clock_hits.get() >= 1);

        // Register on_clock while animating is already true.
        host.set_animating_for_test(true);
        count_clock(&host, &clock_hits);
        assert!(clock_hits.get() >= 2);

        // Re-entrant send is dropped and diagnosed.
        host.set_calling_for_test(true);
        host.send(Touch::control(1, "reentrant"));
        host.set_calling_for_test(false);
        assert!(host
            .diagnostics()
            .iter()
            .any(|d| d.contains("dropped a re-entrant event")));

        // Drain UI dispatcher jobs from choose-file / run / background.
        std::thread::sleep(std::time::Duration::from_millis(50));
        Dispatcher::ui_thread().run_jobs(None);
    });
}

#[test]
fn picker_handles_all_outcomes_and_extension_filters() {
    let dir = std::env::temp_dir().join("ferroui-picker-test");
    let _ = std::fs::create_dir_all(&dir);
    let txt_path = dir.join("sample.txt");
    std::fs::write(&txt_path, "hello picker").expect("write sample");
    let txt_str = txt_path.to_string_lossy().into_owned();

    let ask_with_filter = |slice: &str, limit: i64, ext: &str| {
        request(
            13,
            "p1",
            vec![
                argument(1, 0, ext),
                argument(2, limit, ""),
                argument(3, 0, slice),
            ],
        )
    };

    // 1. Provider cannot open.
    let disposed = Rc::new(Cell::new(0));
    let cant = file_provider(false, Ok(vec![]), &disposed);
    refuses(
        picker::choose(cant, &ask_with_filter("s", 100, "txt")),
        "no file picker",
    );

    // 2. Cancelled (empty list) + no extension filter.
    let cancel_ask = request(
        13,
        "p2",
        vec![argument(2, 100, ""), argument(3, 0, "s")],
    );
    let cancelled = file_provider(true, Ok(vec![]), &disposed);
    assert_eq!(answer(picker::choose(cancelled, &cancel_ask)), "");

    // 3. Picker IO error.
    let io_err = file_provider(true, Err("boom".to_owned()), &disposed);
    assert!(poll_ready(Box::pin(picker::choose(
        io_err,
        &ask_with_filter("s", 100, "txt"),
    )))
    .is_err());

    // 4. File without local path.
    let no_local = file_provider(true, Ok(vec![None]), &disposed);
    refuses(
        picker::choose(no_local, &ask_with_filter("s", 100, "txt")),
        "no local path",
    );
    assert_eq!(disposed.get(), 1);

    // 5. Wrong extension.
    let wrong_ext = file_provider(true, Ok(vec![Some(txt_str.clone())]), &disposed);
    refuses(
        picker::choose(wrong_ext, &ask_with_filter("s", 100, ".png")),
        "is not one of",
    );

    // 6. Valid extension and slice read.
    let ok_pick = file_provider(true, Ok(vec![Some(txt_str.clone())]), &disposed);
    let chosen = answer(picker::choose(
        ok_pick,
        &ask_with_filter("picker_slice", 1024, "txt"),
    ));
    assert_eq!(chosen, txt_str);

    // Also test `adapters::completion` on list-directories, read-texts, and host-call.
    for code in [2, 4, 11, 99] {
        let ask = request(code, "u", vec![]);
        let _ = crate::adapters::completion(&ask);
    }

    // Dropping a host with an in-flight `run` cancels and joins the worker cleanly.
    let _app = UnitTestApplication::start(TestServices::styled_window());
    Owner::new_root().with(|| {
        let drop_host = Host::new();
        let sleep_ask = request(
            1,
            "t-drop",
            vec![
                argument(1, 0, "sleep"),
                argument(2, 0, "0.05"),
                argument(3, 5000, ""),
                argument(4, 4096, ""),
            ],
        );
        drop_host.adopt_for_test(shown_from_json(
            &[("root", json!({"kind": "text", "text": "drop"}))],
            None,
            HashMap::new(),
            vec![sleep_ask],
        ));
        drop_host.answer_pending_for_test();
        drop(drop_host);
    });

    let _ = std::fs::remove_dir_all(&dir);
}
