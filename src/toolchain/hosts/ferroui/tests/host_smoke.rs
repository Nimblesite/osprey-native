//! End-to-end tests of `host`, `theme`, `adapters/picker`, `cabi`, and `lib` helpers.

use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use serde_json::json;

use crate::adapters::picker;
use crate::cabi;
use crate::events::Touch;
use crate::host::{Command, Host, Menu};
use crate::rows::{Ask, Field, DIAGNOSTIC, SLICE_WRITE};
use crate::theme::{hex, role_bold, role_size, role_tone, Look};
use crate::tree::{Theme, Token};

use super::capabilities::FakePicker;
use super::{collect_handles, handles_of, on_ui_thread, release_all, shown_from_json, texts_of, with_root};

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

fn count_clock(host: &Rc<Host>, hits: &Rc<Cell<usize>>) {
    let hits = hits.clone();
    host.on_clock(Box::new(move |_| hits.set(hits.get() + 1)));
}

#[test]
fn theme_and_lib_helpers_cover_light_dark_and_roles() {
    assert!(hex("#2563EB").is_some());
    assert_eq!(hex("#2563EB").unwrap().to_hex(), "#FF2563EB");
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
        ..Look::default()
    };
    let dark = Look {
        theme: Some(theme),
        dark: true,
        ..Look::default()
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
    assert!(cabi::check_abi_version().is_ok());
}

#[test]
fn a_host_draws_taps_and_reports_through_its_life() {
    let _serial = crate::ffi::test_support::serial();
    with_root(|root, host| {
        let clock_hits = Rc::new(Cell::new(0));
        count_clock(host, &clock_hits);

        let menu_hits = Rc::new(Cell::new(0));
        let mh = menu_hits.clone();
        host.on_menus(Box::new(move |_| mh.set(mh.get() + 1)));
        assert_eq!(menu_hits.get(), 1);

        assert_eq!(host.root_handle(), root);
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

        let handles = collect_handles(root);
        let texts = texts_of(&handles, "TextBlock", "Text");
        assert!(texts.iter().any(|t| t == "Count 0"), "texts: {texts:?}");

        let add = handles_of(&handles, "Button").into_iter().next().expect("Add button");
        cabi::raise(add, "Click").expect("raise Click on Add");
        release_all(handles);

        let tag = host.register_menu_tag(1);
        assert_eq!(host.dispatch_tag(tag, 0, 0), 1);
        assert_eq!(host.dispatch_tag(crate::host::MENU_TAG_BASE + 99, 0, 0), 0);
        assert_eq!(host.dispatch_tag(999_999, 0, 0), 0);
        assert_eq!(host.dispatch_tag(0, 0, 0), 0);
        host.clear_menu_tags();
        assert!(cabi::create("NoSuchFerroClass").is_err());
        assert!(cabi::frame_open("NoSuchFerroClass", 0).is_err());
        assert!(cabi::set_str(0, "Text", "x").is_err());
        cabi::clear_error();
        crate::adapters::reap();
        for (action, arg) in [
            (crate::host::Action::Tap { event: 1 }, 0),
            (crate::host::Action::Text { event: 1, current: "x".into() }, 0),
            (crate::host::Action::Submit { event: 1 }, 0),
            (crate::host::Action::Flag { event: 1, current: false }, 1),
            (crate::host::Action::Flag { event: 1, current: true }, 0),
            (crate::host::Action::Choice { event: 1, keys: vec![Some("a".into()), Some("b".into())], current: "a".into() }, 1),
            (crate::host::Action::Caret { event: 1, current: 0 }, 3),
            (crate::host::Action::AsideWidth { event: 1, current: 100.0 }, 0),
        ] {
            host.apply_action_for_test(action, root, arg);
        }

        assert!(!host.dark());
        host.set_dark(true);
        assert!(host.dark());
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
    });
}

#[test]
fn host_answers_all_ask_kinds_and_refuses_bad_frames() {
    let _serial = crate::ffi::test_support::serial();
    with_root(|_root, host| {
        let _ = crate::ffi::Library::init();
        let clock_hits = Rc::new(Cell::new(0));
        count_clock(host, &clock_hits);

        let asks = vec![
            request(SLICE_WRITE, "test_slice", vec![argument(1, 0, "hello")]),
            request(DIAGNOSTIC, "", vec![argument(1, 0, "frame diag")]),
            request(21, "t-anim-on", vec![argument(1, 1, "")]),
            request(21, "t-anim-off", vec![argument(1, 0, "")]),
            request(13, "t-pick-none", vec![]),
            request(6, "t-store-read", vec![]),
            request(7, "t-store-write", vec![]),
            request(8, "t-store", vec![]),
            request(9, "t-store-delete", vec![]),
            request(3, "t-unsupported", vec![]),
            request(2, "t-list", vec![argument(1, 0, "/nonexistent-ferroui-dir")]),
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
            request(99, "t-unknown", vec![]),
        ];
        let shown = shown_from_json(
            &[("root", json!({"kind": "text", "text": "ok"}))],
            None,
            HashMap::new(),
            asks,
        );
        host.adopt_for_test(shown);
        assert!(!host.running(), "nothing runs before the asks are answered");
        host.answer_pending_for_test();
        assert!(host.running(), "the cancelled process is still being stopped");
        assert!(host.diagnostics().iter().any(|d| d == "unsupported capability read-plists (t-unsupported)"), "{:?}", host.diagnostics());
        assert!(clock_hits.get() >= 1);

        host.set_animating_for_test(true);
        count_clock(host, &clock_hits);
        assert!(clock_hits.get() >= 2);

        host.set_calling_for_test(true);
        host.send(Touch::control(1, "reentrant"));
        host.set_calling_for_test(false);
        assert!(host
            .diagnostics()
            .iter()
            .any(|d| d.contains("dropped a re-entrant event")));

        std::thread::sleep(std::time::Duration::from_millis(15));
        cabi::run_jobs().expect("run jobs");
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

    let base = FakePicker::none();
    assert!(picker::choose_with(&base, &ask_with_filter("s", 100, "txt"))
        .unwrap_err()
        .contains("no file picker"));

    let cancel_ask = request(13, "p2", vec![argument(2, 100, ""), argument(3, 0, "s")]);
    let can_open = FakePicker { can_open: true, ..base };
    assert_eq!(picker::choose_with(&can_open, &cancel_ask).unwrap(), "");

    let io_err = FakePicker {
        file: Err("boom".to_owned()),
        ..can_open
    };
    assert!(picker::choose_with(&io_err, &ask_with_filter("s", 100, "txt")).is_err());

    let wrong_ext = FakePicker {
        file: Ok(Some(PathBuf::from(&txt_str))),
        ..io_err
    };
    assert!(
        picker::choose_with(&wrong_ext, &ask_with_filter("s", 100, ".png"))
            .unwrap_err()
            .contains("is not one of")
    );

    let chosen = picker::choose_with(&wrong_ext, &ask_with_filter("picker_slice", 1024, "txt"))
        .unwrap();
    assert_eq!(chosen, txt_str);

    for code in [2, 4, 11, 99] {
        let ask = request(code, "u", vec![]);
        let _ = crate::adapters::completion(&ask);
    }

    on_ui_thread(|| {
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

/// Before the application tells a component, a region is drawn as an empty border and a refused frame is reported.
#[test]
fn a_host_told_no_components_draws_an_empty_region_and_reports_a_refused_frame() {
    with_root(|root, host| {
        host.adopt_for_test(shown_from_json(&[("root", json!({"kind": "text", "text": "drawn"}))], None, HashMap::new(), vec![]));
        host.redraw();
        let drawn = collect_handles(root);
        assert!(texts_of(&drawn, "TextBlock", "Text").contains(&"drawn".to_owned()));
        release_all(drawn);

        host.settle(Err("the application refused".to_owned()));
        let unscrollable = json!({"kind": "framed", "style": {"viewportHeightInset": "tall"}, "body": {"kind": "empty"}});
        host.settle(Ok(shown_from_json(&[("root", unscrollable)], None, HashMap::new(), vec![])));
        let problems = host.diagnostics();
        assert_eq!(problems.first().map(String::as_str), Some("the application refused"));
        assert!(problems.iter().any(|problem| problem.contains("viewportHeightInset")), "{problems:?}");
        let kept = collect_handles(root);
        assert!(texts_of(&kept, "TextBlock", "Text").contains(&"drawn".to_owned()), "the last good frame stays");
        release_all(kept);
    });
}
