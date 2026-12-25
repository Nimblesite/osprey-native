use super::{kind, unescaped, Touch};

fn touch(kind: i64, ordinal: i64, words: &str, detail: &str, pos: (f64, f64), flags: (bool, bool)) -> Touch {
    Touch {
        kind,
        ordinal,
        words: words.to_owned(),
        detail: detail.to_owned(),
        x: pos.0,
        y: pos.1,
        down: flags.0,
        shift: flags.1,
    }
}

/// Every constructor fills the complete ABI record, including fields left at zero.
#[test]
fn constructors_fill_every_field_of_the_typed_host_event() {
    let cases = [
        (Touch::of(kind::CONTROL), touch(kind::CONTROL, 0, "", "", (0., 0.), (false, false)), "private default control"),
        (Touch::control(41, "a value"), touch(kind::CONTROL, 41, "a value", "", (0., 0.), (false, false)), "control"),
        (Touch::key(-7, "shift-enter", true), touch(kind::KEY, -7, "shift-enter", "", (0., 0.), (true, false)), "key down"),
        (Touch::key(0, "escape", false), touch(kind::KEY, 0, "escape", "", (0., 0.), (false, false)), "key up"),
        (Touch::pointer(9, -1.25, 80.5, true, true), touch(kind::POINTER, 9, "", "", (-1.25, 80.5), (true, true)), "pointer"),
        (Touch::secondary(3, 4.5, -6.), touch(kind::SECONDARY, 3, "", "", (4.5, -6.), (false, false)), "secondary"),
        (Touch::written(4, "É!"), touch(kind::WRITTEN, 4, "É!", "", (0., 0.), (false, false)), "written"),
        (Touch::viewed(12, 1024., 768.25), touch(kind::VIEWED, 12, "", "", (1024., 768.25), (false, false)), "viewed"),
        (Touch::completed("ticket/1", Ok("payload".to_owned())), touch(kind::COMPLETED, 0, "ticket/1", "payload", (0., 0.), (true, false)), "successful completion"),
        (Touch::completed("ticket/2", Err("refused".to_owned())), touch(kind::COMPLETED, 0, "ticket/2", "refused", (0., 0.), (false, false)), "failed completion"),
        (Touch::phase("open:/tmp/a file"), touch(kind::PHASE, 0, "open:/tmp/a file", "", (0., 0.), (false, false)), "phase"),
        (Touch::frame(1. / 60.), touch(kind::FRAME, 0, "", "", (1. / 60., 0.), (false, false)), "frame"),
        (Touch::appearance(true), touch(kind::APPEARANCE, 0, "", "", (0., 0.), (true, false)), "dark appearance"),
        (Touch::appearance(false), touch(kind::APPEARANCE, 0, "", "", (0., 0.), (false, false)), "light appearance"),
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
    assert_eq!(kind::SCROLLED, 14);
}

/// A scroll carries the pointer's place, both distances as decimal text and the Shift key ([UI-SCENE-SCROLL]).
#[test]
fn a_scroll_names_its_place_its_distances_and_shift() {
    for (place, by, shift, words, detail) in [
        ((12.5, 3.0), (30.5, -4.0), false, "30.5", "-4"),
        ((0.0, 0.0), (0.0, 0.0), true, "0", "0"),
        ((0.0, 0.0), (-0.0, -0.0), false, "0", "0"),
        ((-2.0, 900.0), (-0.25, 100.0), true, "-0.25", "100"),
        ((1.0, 2.0), (1e-3, -1e6), false, "0.001", "-1000000"),
        ((0.0, 0.0), (f64::NAN, f64::INFINITY), false, "NaN", "inf"),
        ((0.0, 0.0), (f64::NEG_INFINITY, 0.0), false, "-inf", "0"),
    ] {
        let sent = Touch::scrolled(7, place, by, shift);
        assert_eq!((sent.kind, sent.ordinal), (kind::SCROLLED, 7));
        assert_eq!((sent.x, sent.y), place, "the pointer's place");
        assert_eq!((sent.words.as_str(), sent.detail.as_str()), (words, detail), "the distances of {by:?}");
        assert_eq!((sent.shift, sent.down), (shift, false), "Shift, and no press");
    }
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

/// [UI-SCENE-SCROLL] Page Down and Page Up scroll one whole view from its centre, across with Shift, and carry no Shift.
#[test]
fn a_page_key_scrolls_one_view_down_up_or_across() {
    for (viewed, down, across, by) in [
        ((200.0, 100.0), true, false, (0.0, 100.0)),
        ((200.0, 100.0), false, false, (0.0, -100.0)),
        ((200.0, 100.0), true, true, (200.0, 0.0)),
        ((200.0, 100.0), false, true, (-200.0, 0.0)),
        ((0.5, 3.25), true, false, (0.0, 3.25)),
    ] {
        let sent = Touch::paged(4, viewed, down, across);
        assert_eq!(sent, Touch::scrolled(4, (viewed.0 / 2.0, viewed.1 / 2.0), by, false), "{viewed:?} {down} {across}");
        assert!(!sent.shift && !sent.down);
    }
}
