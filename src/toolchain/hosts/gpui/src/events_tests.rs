use super::{kind, unescaped, Touch};

/// Every constructor fills the complete ABI record, including fields left at zero.
#[test]
fn constructors_fill_every_field_of_the_typed_host_event() {
    let cases = [
        (
            Touch::of(kind::CONTROL),
            Touch {
                kind: kind::CONTROL,
                ..Touch::default()
            },
            "private default control",
        ),
        (
            Touch::control(41, "a value"),
            Touch {
                kind: kind::CONTROL,
                ordinal: 41,
                words: "a value".to_owned(),
                ..Touch::default()
            },
            "control",
        ),
        (
            Touch::key(-7, "shift-enter", true),
            Touch {
                kind: kind::KEY,
                ordinal: -7,
                words: "shift-enter".to_owned(),
                down: true,
                ..Touch::default()
            },
            "key down",
        ),
        (
            Touch::key(0, "escape", false),
            Touch {
                kind: kind::KEY,
                words: "escape".to_owned(),
                ..Touch::default()
            },
            "key up",
        ),
        (
            Touch::pointer(9, -1.25, 80.5, true, true),
            Touch {
                kind: kind::POINTER,
                ordinal: 9,
                x: -1.25,
                y: 80.5,
                down: true,
                shift: true,
                ..Touch::default()
            },
            "pointer",
        ),
        (
            Touch::secondary(3, 4.5, -6.),
            Touch {
                kind: kind::SECONDARY,
                ordinal: 3,
                x: 4.5,
                y: -6.,
                ..Touch::default()
            },
            "secondary",
        ),
        (
            Touch::written(4, "É!"),
            Touch {
                kind: kind::WRITTEN,
                ordinal: 4,
                words: "É!".to_owned(),
                ..Touch::default()
            },
            "written",
        ),
        (
            Touch::viewed(12, 1024., 768.25),
            Touch {
                kind: kind::VIEWED,
                ordinal: 12,
                x: 1024.,
                y: 768.25,
                ..Touch::default()
            },
            "viewed",
        ),
        (
            Touch::completed("ticket/1", Ok("payload".to_owned())),
            Touch {
                kind: kind::COMPLETED,
                words: "ticket/1".to_owned(),
                detail: "payload".to_owned(),
                down: true,
                ..Touch::default()
            },
            "successful completion",
        ),
        (
            Touch::completed("ticket/2", Err("refused".to_owned())),
            Touch {
                kind: kind::COMPLETED,
                words: "ticket/2".to_owned(),
                detail: "refused".to_owned(),
                ..Touch::default()
            },
            "failed completion",
        ),
        (
            Touch::phase("open:/tmp/a file"),
            Touch {
                kind: kind::PHASE,
                words: "open:/tmp/a file".to_owned(),
                ..Touch::default()
            },
            "phase",
        ),
        (
            Touch::frame(1. / 60.),
            Touch {
                kind: kind::FRAME,
                x: 1. / 60.,
                ..Touch::default()
            },
            "frame",
        ),
        (
            Touch::appearance(true),
            Touch {
                kind: kind::APPEARANCE,
                down: true,
                ..Touch::default()
            },
            "dark appearance",
        ),
        (
            Touch::appearance(false),
            Touch {
                kind: kind::APPEARANCE,
                ..Touch::default()
            },
            "light appearance",
        ),
    ];
    for (actual, expected, name) in cases {
        assert_eq!(actual, expected, "{name}");
        assert_eq!(actual.clone(), expected, "clone preserves {name}");
    }
    assert_eq!(
        Touch::default(),
        Touch::of(0),
        "the default is a zero event"
    );
    assert_eq!(kind::COMPLETED, 8);
    assert_eq!(kind::PHASE, 9);
    assert_eq!(kind::FRAME, 10);
    assert_eq!(kind::APPEARANCE, 11);
    assert_eq!(kind::SECONDARY, 12);
    assert_eq!(kind::WRITTEN, 13);
}

/// URL escapes are decoded bytewise, malformed escapes stay literal, and invalid UTF-8 is lossy.
#[test]
fn url_unescaping_covers_valid_partial_invalid_and_non_utf8_sequences() {
    for (input, expected) in [
        ("", ""),
        ("plain/path.txt", "plain/path.txt"),
        ("My%20Song.mp3", "My Song.mp3"),
        ("%2f%2F%41%5a", "//AZ"),
        ("%C3%A9%20%E2%98%83", "é ☃"),
        ("100%25", "100%"),
        ("%", "%"),
        ("%0", "%0"),
        ("%0G", "%0G"),
        ("%GG", "%GG"),
        ("a%2", "a%2"),
        ("a%%20", "a% "),
        ("%00", "\0"),
        ("before%00after", "before\0after"),
        ("%FF", "\u{FFFD}"),
        ("x%C3y", "x\u{FFFD}y"),
        ("%F0%9F%A6%80", "🦀"),
    ] {
        assert_eq!(unescaped(input), expected, "unescaping {input:?}");
    }
}
