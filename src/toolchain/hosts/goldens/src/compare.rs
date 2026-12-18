//! One new picture against its saved one, both read row by row, and the picture of where they part.

use std::io::BufWriter;
use std::path::Path;
use std::sync::mpsc;

use crate::picture::{at, rgba, Rows};
use crate::Allowance;

/// What a comparison found.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The pictures are the same size and this is how far apart they are.
    Compared(Difference),
    /// The pictures are not the same size: the shot's, then the golden's.
    Resized((u32, u32), (u32, u32)),
}

/// How far apart two pictures of one size are.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Difference {
    /// The pixels in each picture.
    pub total: u32,
    /// The pixels with a channel further apart than allowed.
    pub differing: u32,
    /// The furthest apart any channel is, allowed or not.
    pub worst: u8,
    /// The left, top, right and bottom pixel of the area that differs, when any does.
    pub area: Option<[u32; 4]>,
    /// The pixels either picture draws on: a channel further than allowed from the golden's first pixel, its ground.
    pub inked: u32,
}

/// The furthest apart two pixels' channels are.
fn gap<const N: usize>(shot: &[u8; N], golden: &[u8; N]) -> u8 {
    shot.iter()
        .zip(golden)
        .fold(0, |most, (a, b)| most.max(a.abs_diff(*b)))
}

/// A position or count in a row, whose width a PNG holds in 31 bits.
fn narrow(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

impl Difference {
    /// Adds row `y`, `N` bytes a pixel, on a picture whose ground is `ground`.
    fn add<const N: usize>(
        &mut self,
        y: u32,
        shot: &[u8],
        golden: &[u8],
        shade: u8,
        ground: &[u8; N],
    ) {
        let (shot, golden) = (shot.as_chunks::<N>().0, golden.as_chunks::<N>().0);
        let apart = |(a, b): (&[u8; N], &[u8; N])| gap(a, b) > shade;
        let pairs = || shot.iter().zip(golden);
        let drawn =
            |(a, b): &(&[u8; N], &[u8; N])| gap(a, ground) > shade || gap(b, ground) > shade;
        self.inked += narrow(pairs().filter(drawn).count());
        let (worst, differing) = pairs().fold((self.worst, 0), |(worst, differing), (a, b)| {
            let gap = gap(a, b);
            (worst.max(gap), differing + u32::from(gap > shade))
        });
        self.worst = worst;
        self.differing += differing;
        if differing == 0 {
            return;
        }
        let (Some(first), Some(last)) = (pairs().position(apart), pairs().rposition(apart)) else {
            return;
        };
        let (first, last) = (narrow(first), narrow(last));
        let [left, top, right, _] = self.area.unwrap_or([first, y, last, y]);
        self.area = Some([left.min(first), top, right.max(last), y]);
    }
}

/// Holds the PNG `shot` to the PNG `golden`: each is the file's path and its bytes.
///
/// # Errors
///
/// Either file is not a picture that can be read.
pub fn compare(shot: (&Path, &[u8]), golden: (&Path, &[u8]), shade: u8) -> Result<Verdict, String> {
    let (mut shown, saved) = (Rows::open(shot.0, shot.1)?, Rows::open(golden.0, golden.1)?);
    if shown.size != saved.size {
        return Ok(Verdict::Resized(shown.size, saved.size));
    }
    let (width, height) = shown.size;
    let total = width
        .checked_mul(height)
        .ok_or_else(|| at(shot.0, "the picture is too large"))?;
    let mut found = Difference {
        total,
        ..Difference::default()
    };
    // The same file draws the same picture, if it draws one at all.
    if shot.1 == golden.1 {
        whole(golden.0, golden.1)?;
        return Ok(Verdict::Compared(found));
    }
    let (shown_as, saved_as) = (shown.color, saved.color);
    let line = saved.line();
    let mut ground: Option<[u8; 4]> = None;
    // Unpacking is most of the work and runs in order, so each picture is unpacked by its own thread.
    std::thread::scope(|scope| {
        let (send, bands) = mpsc::sync_channel(4);
        let _unpacking = scope.spawn(move || saved.send(&send));
        let mut rows = 0..height;
        for band in bands {
            for (held, y) in band?.chunks_exact(line).zip(&mut rows) {
                let (row, held) = (rgba(shown.next()?, shown_as), rgba(held, saved_as));
                let first = *ground
                    .get_or_insert_with(|| held.first_chunk::<4>().copied().unwrap_or_default());
                found.add::<4>(y, &row, &held, shade, &first);
            }
        }
        shown.finish()?;
        Ok(Verdict::Compared(found))
    })
}

/// Reads every row of a picture, so a damaged one is never saved as a golden.
pub(crate) fn whole(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut rows = Rows::open(path, bytes)?;
    (0..rows.size.1).try_for_each(|_| rows.next().map(drop))?;
    rows.finish()
}

/// Writes the shot to `diff` with each differing pixel red and the rest faded.
pub(crate) fn mark(
    shot: (&Path, &[u8]),
    golden: (&Path, &[u8]),
    allowance: &Allowance,
    diff: &Path,
) -> Result<(), String> {
    let (mut shown, mut saved) = (Rows::open(shot.0, shot.1)?, Rows::open(golden.0, golden.1)?);
    let file = std::fs::File::create(diff).map_err(|problem| at(diff, problem))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), shown.size.0, shown.size.1);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder
        .write_header()
        .map_err(|problem| at(diff, problem))?;
    let mut stream = writer
        .stream_writer()
        .map_err(|problem| at(diff, problem))?;
    let (shown_as, saved_as) = (shown.color, saved.color);
    for _ in 0..shown.size.1 {
        let (row, held) = (rgba(shown.next()?, shown_as), rgba(saved.next()?, saved_as));
        let pairs = row.as_chunks::<4>().0.iter().zip(held.as_chunks::<4>().0);
        let marked: Vec<u8> = pairs
            .flat_map(|(a, b)| painted(*a, gap(a, b) > allowance.shade()))
            .collect();
        std::io::Write::write_all(&mut stream, &marked).map_err(|problem| at(diff, problem))?;
    }
    stream.finish().map_err(|problem| at(diff, problem))
}

/// Red for a differing pixel, or its colour faded three quarters of the way to white.
const fn painted([red, green, blue, _]: [u8; 4], differs: bool) -> [u8; 3] {
    if differs {
        return [255, 0, 0];
    }
    [
        255 - (255 - red) / 4,
        255 - (255 - green) / 4,
        255 - (255 - blue) / 4,
    ]
}
