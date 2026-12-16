//! A call's frame in the browser ([NATIVE-SHM-WASM]): the application is a WebAssembly module of its own, so the
//! page copies the sealed runs out of its memory and this host reads that copy. `rows.rs` checks every row.

#[path = "../../gpui/src/frame_rows.rs"]
mod rows;
pub use rows::{AskRow, Streamed, ViewRow};

/// One call's runs, as the page copied them.
#[derive(Debug)]
pub struct Frame {
    shapes: Vec<Streamed>,
    views: Vec<ViewRow>,
    text: Vec<u8>,
}

impl Frame {
    /// The frame those bytes hold, or why they hold none. The page's own session reads the asks.
    pub fn of(shapes: &[u8], views: &[u8], text: Vec<u8>) -> Result<Self, String> {
        Ok(Self { shapes: whole(shapes, "scene")?, views: whole(views, "view")?, text })
    }

    /// The call's scene rows in the order the application drew them.
    pub fn shapes(&self) -> &[Streamed] {
        &self.shapes
    }

    /// The call's controls in drawing order.
    pub fn views(&self) -> &[ViewRow] {
        &self.views
    }

    /// The UTF-8 bytes every row's text names.
    pub fn text(&self) -> &[u8] {
        &self.text
    }

    /// No asks: the page's session answers them ([NATIVE-SHM-ASK]).
    pub const fn asks(&self) -> &[AskRow] {
        &[]
    }
}

/// A row of plain numbers, every bit pattern of which is a value.
trait Row: Copy {}
impl Row for Streamed {}
impl Row for ViewRow {}

/// `bytes` as whole rows; a run cut short is refused.
fn whole<T: Row>(bytes: &[u8], name: &str) -> Result<Vec<T>, String> {
    let rows = bytes.chunks_exact(size_of::<T>());
    if !rows.remainder().is_empty() {
        return Err(format!("the {name} run is not a whole number of rows"));
    }
    // SAFETY: each chunk is `size_of::<T>()` initialised bytes, read unaligned, and `Row` admits any bits.
    Ok(rows.map(|row| unsafe { row.as_ptr().cast::<T>().read_unaligned() }).collect())
}
