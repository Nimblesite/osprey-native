//! Host events as the typed call the application exports ([NATIVE-SHM-EVENT]): a kind, the control
//! it names, two texts, two numbers and two flags. Nothing is encoded; what a control means is the
//! application's, through the binding its number names.

/// One host event, as `osprey_app_event` takes it after the host clock.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Touch {
    pub kind: i64,
    pub ordinal: i64,
    pub words: String,
    pub detail: String,
    pub x: f64,
    pub y: f64,
    pub down: bool,
    pub shift: bool,
}

/// The event kinds `ui::Hosting` declares.
pub mod kind {
    pub const CONTROL: i64 = 0;
    pub const KEY: i64 = 1;
    pub const POINTER: i64 = 2;
    pub const VIEWED: i64 = 3;
    // 4 to 7 are a board's stroke and lasso, which this host does not draw.
    pub const COMPLETED: i64 = 8;
    pub const PHASE: i64 = 9;
    pub const FRAME: i64 = 10;
    pub const APPEARANCE: i64 = 11;
    pub const SECONDARY: i64 = 12;
    pub const WRITTEN: i64 = 13;
    pub const SCROLLED: i64 = 14;
}

/// One notch of a wheel that counts lines, in window points ([UI-SCENE-SCROLL]).
pub const WHEEL_LINE: f64 = 40.0;

impl Touch {
    fn of(kind: i64) -> Self {
        Self {
            kind,
            ..Self::default()
        }
    }

    fn with_words(kind: i64, ordinal: i64, words: &str) -> Self {
        Self {
            ordinal,
            words: words.to_owned(),
            ..Self::of(kind)
        }
    }

    fn with_point(kind: i64, ordinal: i64, x: f64, y: f64) -> Self {
        Self {
            ordinal,
            x,
            y,
            ..Self::of(kind)
        }
    }

    /// The control numbered `ordinal` delivering `words`: empty for a tap, `true`/`false` for a
    /// switch, a key for a picker, text for a field, a whole number for a splitter or caret.
    pub fn control(ordinal: i64, words: &str) -> Self {
        Self::with_words(kind::CONTROL, ordinal, words)
    }

    /// A key going down or up over the scene numbered `ordinal`.
    pub fn key(ordinal: i64, name: &str, down: bool) -> Self {
        Self {
            down,
            ..Self::with_words(kind::KEY, ordinal, name)
        }
    }

    /// The pointer over the scene numbered `ordinal`, in scene units.
    pub fn pointer(ordinal: i64, x: f64, y: f64, down: bool, shift: bool) -> Self {
        Self {
            down,
            shift,
            ..Self::with_point(kind::POINTER, ordinal, x, y)
        }
    }

    /// A secondary click, in scene units.
    pub fn secondary(ordinal: i64, x: f64, y: f64) -> Self {
        Self::with_point(kind::SECONDARY, ordinal, x, y)
    }

    /// `text` typed over the scene numbered `ordinal`, as the keyboard layout or an input method made it.
    pub fn written(ordinal: i64, text: &str) -> Self {
        Self::with_words(kind::WRITTEN, ordinal, text)
    }

    /// The wheel or a trackpad scrolled over the scene numbered `ordinal` with the pointer at (`x`, `y`): `across` and
    /// `down` are the distance in scene units, positive toward what lies right and below ([UI-SCENE-SCROLL]).
    pub fn scrolled(ordinal: i64, (x, y): (f64, f64), (across, down): (f64, f64), shift: bool) -> Self {
        Self {
            // Adding zero writes a negative zero as `0`.
            words: (across + 0.0).to_string(),
            detail: (down + 0.0).to_string(),
            shift,
            ..Self::with_point(kind::SCROLLED, ordinal, x, y)
        }
    }

    /// Page Down (`down`) or Page Up over the focused scrolling scene numbered `ordinal`, `viewed` scene units wide
    /// and tall: one scroll of a whole view from its centre, across instead when Shift is held ([UI-SCENE-SCROLL],
    /// WCAG 2.1.1). Shift chose the axis, so the scroll itself carries none.
    pub fn paged(ordinal: i64, (wide, tall): (f64, f64), down: bool, across: bool) -> Self {
        let toward = if down { 1.0 } else { -1.0 };
        let by = if across { (toward * wide, 0.0) } else { (0.0, toward * tall) };
        Self::scrolled(ordinal, (wide / 2.0, tall / 2.0), by, false)
    }

    /// The scene numbered `ordinal` measured in scene units.
    pub fn viewed(ordinal: i64, width: f64, height: f64) -> Self {
        Self::with_point(kind::VIEWED, ordinal, width, height)
    }

    /// The capability under `ticket` finished: its result text, or the reason it failed.
    pub fn completed(ticket: &str, outcome: Result<String, String>) -> Self {
        let (down, detail) = match outcome {
            Ok(text) => (true, text),
            Err(reason) => (false, reason),
        };
        Self {
            detail,
            down,
            ..Self::with_words(kind::COMPLETED, 0, ticket)
        }
    }

    /// A lifecycle phase, such as `active`, `closed` or `open:<path>`.
    pub fn phase(name: &str) -> Self {
        Self::with_words(kind::PHASE, 0, name)
    }

    /// One display frame, `elapsed` seconds after the last.
    pub fn frame(elapsed: f64) -> Self {
        Self {
            x: elapsed,
            ..Self::of(kind::FRAME)
        }
    }

    /// The system appearance changed.
    pub fn appearance(dark: bool) -> Self {
        Self {
            down: dark,
            ..Self::of(kind::APPEARANCE)
        }
    }
}

/// A URL's path with its percent escapes decoded, so `My%20Song.mp3` is the file's name.
pub fn unescaped(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let escaped = bytes
            .get(i + 1..i + 3)
            .and_then(|hex| std::str::from_utf8(hex).ok());
        match (
            bytes[i],
            escaped.and_then(|hex| u8::from_str_radix(hex, 16).ok()),
        ) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
#[path = "events_tests.rs"]
mod tests;
