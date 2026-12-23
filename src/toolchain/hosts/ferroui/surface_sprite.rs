//! A scene's pictures: the files its atlas names, decoded once, drawn turned and at their tint's opacity ([UI-SCENE]).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::io::Read;

use crate::cabi::{self, image, FerroHandle};
use crate::surface_draw::{draw_box, draw_turned};

/// Where a sprite goes: its centre, its size and its angle in radians.
pub type Turned = (f32, f32, f32, f32, f32);

/// The largest picture file read, in bytes: the application names the file, so its size is not to be trusted.
const LARGEST: u64 = 64 << 20;
/// How many files' pictures are held before those the scene does not name are let go.
const KEPT: usize = 512;

/// Each file's picture by path, or why it has none, so a missing file is not read again every frame.
struct Pictures {
    held: HashMap<String, Result<FerroHandle, String>>,
    /// When to let go next: a scene naming more than [`KEPT`] files keeps them all.
    limit: usize,
}

impl Pictures {
    /// Lets go of every picture `atlas` does not name.
    fn keep(&mut self, atlas: &[String]) {
        let named: HashSet<&str> = atlas.iter().map(String::as_str).collect();
        let (kept, gone): (HashMap<_, _>, HashMap<_, _>) =
            self.held.drain().partition(|(path, _)| named.contains(path.as_str()));
        self.held = kept;
        self.limit = KEPT.max(self.held.len().saturating_mul(2));
        gone.into_values().filter_map(Result::ok).for_each(cabi::release);
    }
}

thread_local! {
    static PICTURES: RefCell<Pictures> = RefCell::new(Pictures { held: HashMap::new(), limit: KEPT });
}

fn read(path: &str) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let file = std::fs::File::open(path).map_err(|problem| problem.to_string())?;
    let length = file.take(LARGEST + 1).read_to_end(&mut bytes).map_err(|problem| problem.to_string())?;
    if u64::try_from(length).is_ok_and(|length| length <= LARGEST) {
        Ok(bytes)
    } else {
        Err(format!("it is larger than {LARGEST} bytes"))
    }
}

fn load(path: &str) -> Result<FerroHandle, String> {
    read(path)
        .and_then(|bytes| image::decode(&bytes))
        .map_err(|problem| format!("sprite {path} could not be loaded: {problem}"))
}

fn picture(path: &str, atlas: &[String]) -> Result<FerroHandle, String> {
    PICTURES.with(|pictures| {
        let mut pictures = pictures.borrow_mut();
        if pictures.held.len() >= pictures.limit && !pictures.held.contains_key(path) {
            pictures.keep(atlas);
        }
        pictures.held.entry(path.to_owned()).or_insert_with(|| load(path)).clone()
    })
}

/// Draws picture `index` of `atlas`. A sprite with no picture is a plain quad, and a file that does not load is an error.
pub fn draw(ctx: i64, atlas: &[String], index: usize, at: Turned, tint: u32) -> Result<(), String> {
    let found = atlas.get(index).map(|path| picture(path, atlas)).transpose();
    if let Ok(Some(bitmap)) = found {
        draw_picture(ctx, bitmap, at, tint);
        return Ok(());
    }
    draw_box(ctx, at, placeholder(tint, index));
    found.map(drop)
}

fn draw_picture(ctx: i64, bitmap: FerroHandle, (x, y, w, h, angle): Turned, tint: u32) {
    let (w, h) = (f64::from(w), f64::from(h));
    let [.., alpha] = tint.to_be_bytes();
    draw_turned(ctx, (x, y, angle), |ctx| {
        image::push_opacity(ctx, f64::from(alpha) / 255.0);
        image::draw(ctx, bitmap, (-w / 2.0, -h / 2.0, w, h));
        cabi::draw_pop(ctx);
    });
}

/// Tells sprites with no picture and no tint apart by their index.
fn placeholder(tint: u32, index: usize) -> u32 {
    match (tint, index) {
        (0xFFFF_FFFF, 0) => 0x87CE_EBFF,
        (0xFFFF_FFFF, 1) => 0xFFA5_00FF,
        (0xFFFF_FFFF, 2) => 0x55AA_55FF,
        (0xFFFF_FFFF, _) => 0x8888_88FF,
        (tint, _) => tint,
    }
}
