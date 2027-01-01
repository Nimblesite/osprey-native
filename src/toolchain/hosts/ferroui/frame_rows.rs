//! The generated row layouts a frame's runs hold ([NATIVE-SHM-VIEW], [NATIVE-SHM-SCENE], [NATIVE-SHM-ASK]),
//! shared by the bridge's leased frame and the browser's copied one.

/// One scene row: the generated `SceneShape` layout ([NATIVE-SHM-SCENE]). `native.td` lists the
/// codes; text names bytes of the frame's text run.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Streamed {
    pub code: i64,
    pub index: i64,
    pub values: [f64; 5],
    pub colour: i64,
    pub depth: i64,
    pub text_offset: i64,
    pub text_length: i64,
}

/// One control: the generated `ViewRow` layout ([NATIVE-SHM-VIEW]).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ViewRow {
    pub kind: i64,
    pub parent: i64,
    pub action: i64,
    pub text_offset: i64,
    pub text_length: i64,
    pub colour: i64,
    pub background: i64,
    pub size: f64,
    pub padding: f64,
    pub spacing: f64,
    pub radius: f64,
    pub weight: i64,
    pub width: f64,
    pub height: f64,
    pub grow: f64,
    pub flags: i64,
    pub border: i64,
    pub hint_offset: i64,
    pub hint_length: i64,
}

/// One field of an ask: the generated `AskRow` layout ([NATIVE-SHM-ASK]).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AskRow {
    pub field: i64,
    pub number: i64,
    pub text_offset: i64,
    pub text_length: i64,
}

const _: () = assert!(size_of::<Streamed>() == 88 && align_of::<Streamed>() == 8);
const _: () = assert!(size_of::<ViewRow>() == 152 && align_of::<ViewRow>() == 8);
const _: () = assert!(size_of::<AskRow>() == 32 && align_of::<AskRow>() == 8);
