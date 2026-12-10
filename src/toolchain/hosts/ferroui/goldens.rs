//! A self-test's shots held to the goldens committed beside the application ([UI-MACHINE-SELF-TEST]), pixel for
//! pixel: FerroUI's headless platform draws on the CPU with the embedded Inter family, so the same frame is the
//! same bytes, and one differing pixel is a change. A shot fails when a pixel differs, when its size differs or
//! when it has no golden, and then leaves `<name>-diff.png` beside it, each differing pixel red and the rest faded.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

/// A decoded picture: its width, height and RGBA bytes.
#[derive(Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// What [`compare`] found.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Every pixel is the golden's.
    Same { total: usize },
    /// These pixels differ; the diff picture is written.
    Differs { differing: usize, total: usize },
    /// The two pictures are not the same size.
    Size { shot: (u32, u32), golden: (u32, u32) },
}

/// Reads the PNG at `path` as RGBA.
pub fn read(path: &Path) -> Result<Picture, String> {
    let file = File::open(path).map_err(|problem| format!("{}: {problem}", path.display()))?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|problem| format!("{}: {problem}", path.display()))?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| format!("{}: the picture is too large", path.display()))?;
    let mut bytes = vec![0; size];
    let info = reader
        .next_frame(&mut bytes)
        .map_err(|problem| format!("{}: {problem}", path.display()))?;
    bytes.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => bytes,
        png::ColorType::Rgb => bytes.as_chunks::<3>().0.iter().flat_map(|&[red, green, blue]| [red, green, blue, 255]).collect(),
        png::ColorType::GrayscaleAlpha => {
            bytes.as_chunks::<2>().0.iter().flat_map(|&[grey, alpha]| [grey, grey, grey, alpha]).collect()
        }
        png::ColorType::Grayscale => bytes.iter().flat_map(|&grey| [grey, grey, grey, 255]).collect(),
        png::ColorType::Indexed => return Err(format!("{}: an indexed picture was not expanded", path.display())),
    };
    Ok(Picture { width: info.width, height: info.height, rgba })
}

/// Writes `picture` to `path` as an RGBA PNG.
pub fn write(path: &Path, picture: &Picture) -> Result<(), String> {
    let file = File::create(path).map_err(|problem| format!("{}: {problem}", path.display()))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|problem| format!("{}: {problem}", path.display()))?;
    writer
        .write_image_data(&picture.rgba)
        .map_err(|problem| format!("{}: {problem}", path.display()))
}

/// Holds `shot` to `golden`; when a pixel differs, writes the diff picture to `diff`.
pub fn compare(shot: &Picture, golden: &Picture, diff: &Path) -> Result<Verdict, String> {
    if (shot.width, shot.height) != (golden.width, golden.height) {
        return Ok(Verdict::Size { shot: (shot.width, shot.height), golden: (golden.width, golden.height) });
    }
    let pixels = shot.rgba.as_chunks::<4>().0.iter().zip(golden.rgba.as_chunks::<4>().0);
    let marks: Vec<bool> = pixels.map(|(a, b)| a != b).collect();
    let differing = marks.iter().filter(|&&mark| mark).count();
    let total = marks.len();
    if differing == 0 {
        return Ok(Verdict::Same { total });
    }
    let rgba = shot
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .zip(&marks)
        .flat_map(|(pixel, &mark)| match mark {
            true => [255, 0, 0, 255],
            false => faded(pixel),
        })
        .collect();
    write(diff, &Picture { width: shot.width, height: shot.height, rgba })?;
    Ok(Verdict::Differs { differing, total })
}

/// An RGBA pixel's colour faded three quarters of the way to white, opaque.
const fn faded(&[red, green, blue, _]: &[u8; 4]) -> [u8; 4] {
    [255 - (255 - red) / 4, 255 - (255 - green) / 4, 255 - (255 - blue) / 4, 255]
}

/// Holds the shot `<shots>/<name>.png` to `<goldens>/<name>.png`, or with `update` copies it there. The words
/// say what happened; an error is a shot that fails.
pub fn check(shots: &Path, goldens: &Path, name: &str, update: bool) -> Result<String, String> {
    let shot_path = shots.join(format!("{name}.png"));
    let golden_path = goldens.join(format!("{name}.png"));
    if update {
        std::fs::create_dir_all(goldens).map_err(|problem| format!("{}: {problem}", goldens.display()))?;
        std::fs::copy(&shot_path, &golden_path).map_err(|problem| format!("{}: {problem}", golden_path.display()))?;
        return Ok(format!("{name}: golden updated"));
    }
    if !golden_path.is_file() {
        return Err(format!("{name}: no golden at {}", golden_path.display()));
    }
    let diff = shots.join(format!("{name}-diff.png"));
    match compare(&read(&shot_path)?, &read(&golden_path)?, &diff)? {
        Verdict::Same { total } => Ok(format!("{name}: all {total} pixels match")),
        Verdict::Differs { differing, total } => {
            Err(format!("{name}: {differing} of {total} pixels differ; see {}", diff.display()))
        }
        Verdict::Size { shot, golden } => Err(format!(
            "{name}: the shot is {}x{}, the golden {}x{}",
            shot.0, shot.1, golden.0, golden.1
        )),
    }
}
