//! PNG pictures read one row at a time, so a picture of any height is held in a few kilobytes.

use std::borrow::Cow;
use std::fmt::Display;
use std::io::Cursor;
use std::path::Path;
use std::sync::mpsc::SyncSender;

/// The rows sent from one thread to another at a time.
const BAND: u32 = 32;

/// `problem` met at `path`, ready to show.
pub(crate) fn at(path: &Path, problem: impl Display) -> String {
    format!("{}: {problem}", path.display())
}

/// A picture being read, its rows in order.
pub(crate) struct Rows<'a> {
    path: &'a Path,
    reader: png::Reader<Cursor<&'a [u8]>>,
    /// Width and height in pixels.
    pub(crate) size: (u32, u32),
    /// What one pixel of a row holds.
    pub(crate) color: png::ColorType,
}

impl<'a> Rows<'a> {
    /// Opens the PNG `bytes` read from `path`.
    pub(crate) fn open(path: &'a Path, bytes: &'a [u8]) -> Result<Self, String> {
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let reader = decoder.read_info().map_err(|problem| at(path, problem))?;
        if reader.info().interlaced {
            return Err(at(path, "an interlaced picture is not a screenshot"));
        }
        let size = reader.info().size();
        let color = reader.output_color_type().0;
        Ok(Self {
            path,
            reader,
            size,
            color,
        })
    }

    /// The next row; a picture that ends before its last one is damaged.
    pub(crate) fn next(&mut self) -> Result<&[u8], String> {
        match self.reader.next_row() {
            Ok(Some(row)) => Ok(row.data()),
            Ok(None) => Err(at(self.path, "the picture ends early")),
            Err(problem) => Err(at(self.path, problem)),
        }
    }

    /// How many bytes a row holds.
    pub(crate) fn line(&self) -> usize {
        self.reader
            .output_line_size(self.size.0)
            .unwrap_or(usize::MAX)
    }

    /// Sends every row in bands, then why the file is damaged when it is; stops when nobody listens.
    pub(crate) fn send(mut self, to: &SyncSender<Result<Vec<u8>, String>>) -> Option<()> {
        let mut left = self.size.1;
        while left > 0 {
            let rows = left.min(BAND);
            left -= rows;
            let mut band = Vec::new();
            let read =
                (0..rows).try_for_each(|_| self.next().map(|row| band.extend_from_slice(row)));
            let failed = read.is_err();
            to.send(read.map(|()| band)).ok()?;
            if failed {
                return None;
            }
        }
        self.finish().or_else(|why| to.send(Err(why))).ok()
    }

    /// Reads past the last row to the end of the file, where a damaged one gives itself away.
    pub(crate) fn finish(mut self) -> Result<(), String> {
        self.reader
            .finish()
            .map_err(|problem| at(self.path, problem))
    }
}

/// A row as RGBA.
pub(crate) fn rgba(row: &[u8], color: png::ColorType) -> Cow<'_, [u8]> {
    match color {
        png::ColorType::Rgba => Cow::Borrowed(row),
        png::ColorType::Rgb => widened(row, |&[red, green, blue]| [red, green, blue, 255]),
        png::ColorType::GrayscaleAlpha => widened(row, |&[grey, alpha]| [grey, grey, grey, alpha]),
        // `normalize_to_color8` expands an indexed picture, so grey is all that is left.
        png::ColorType::Grayscale | png::ColorType::Indexed => {
            widened(row, |&[grey]| [grey, grey, grey, 255])
        }
    }
}

/// Every `N` bytes of `row` as four.
fn widened<const N: usize>(row: &[u8], pixel: impl Fn(&[u8; N]) -> [u8; 4]) -> Cow<'_, [u8]> {
    Cow::Owned(row.as_chunks::<N>().0.iter().flat_map(pixel).collect())
}
