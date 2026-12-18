//! Golden testing ([NATIVE-GOLDENS]): every new screenshot is held to the saved one, a share of its pixels may
//! differ, and above that share the test fails. One comparison for every host and every suite.
//!
//! A shot also fails when its size changed, when it has no golden, or when either file is damaged; a folder
//! fails when a golden has no shot. A failing shot leaves `<name>-diff.png` beside it.

mod compare;
mod picture;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;

pub use compare::{compare, Difference, Verdict};
use picture::at;

/// What ends the name of a picture of differences, which is never itself a shot.
const DIFF: &str = "-diff";

/// How much a new picture may differ from its golden.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Allowance {
    percent: f64,
    shade: u8,
    inked: bool,
}

impl Default for Allowance {
    /// A tenth of a percent of the pixels, each counted when a channel is more than 4 of 255 off.
    fn default() -> Self {
        Self {
            percent: 0.1,
            shade: 4,
            inked: false,
        }
    }
}

impl Allowance {
    /// Up to `percent` of the pixels may differ; a pixel differs when a channel is more than `shade` of 255 off.
    ///
    /// # Errors
    ///
    /// `percent` is not a number from 0 up to, but not including, 100, or `shade` is 255: no picture could fail.
    pub fn new(percent: f64, shade: u8) -> Result<Self, String> {
        if shade == u8::MAX {
            return Err("a shade of 255 allows any colour; use 0 to 254".to_owned());
        }
        if (0.0..100.0).contains(&percent) {
            return Ok(Self {
                percent,
                shade,
                inked: false,
            });
        }
        Err(format!("{percent} is not a percentage from 0 to below 100"))
    }

    /// The share of pixels that may differ.
    #[must_use]
    pub const fn percent(&self) -> f64 {
        self.percent
    }

    /// How far off a channel may be before its pixel counts as differing.
    #[must_use]
    pub const fn shade(&self) -> u8 {
        self.shade
    }

    /// This allowance counted over only the pixels either picture draws on, not its whole ground: a sparse picture
    /// that lost what it draws then fails, where a share of the whole frame would let it pass.
    #[must_use]
    pub const fn of_ink(self) -> Self {
        Self {
            inked: true,
            ..self
        }
    }

    /// The pixels a share is taken of.
    const fn counted(&self, found: &Difference) -> u32 {
        if self.inked {
            found.inked
        } else {
            found.total
        }
    }

    /// Whether this many differing pixels are allowed. One more pixel adds 100 to the left side, so the millionth
    /// only forgives a percentage such as 0.29 for having no exact binary form.
    fn allows(&self, found: &Difference) -> bool {
        f64::from(found.differing) * 100.0
            <= self.percent.mul_add(f64::from(self.counted(found)), 1e-6)
    }

    /// The share of pixels that differ, with digits enough to tell one pixel from none.
    fn share(&self, found: &Difference) -> String {
        let counted = self.counted(found);
        let share = f64::from(found.differing) * 100.0 / f64::from(counted.max(1));
        let of = if self.inked { "drawn pixels" } else { "pixels" };
        format!(
            "{share:.4}% of {of} differ ({} of {counted})",
            found.differing
        )
    }
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|problem| at(path, problem))
}

/// Deletes the picture of differences an earlier comparison left.
fn forget(diff: &Path) -> Result<(), String> {
    match std::fs::remove_file(diff) {
        Err(problem) if problem.kind() != std::io::ErrorKind::NotFound => Err(at(diff, problem)),
        _ => Ok(()),
    }
}

/// Holds the picture `shot` to `golden`, or with `update` saves it there. The words say what happened.
///
/// # Errors
///
/// The shot fails: too much differs, its size changed, it has no golden, or a file cannot be read.
pub fn check(
    shot: &Path,
    golden: &Path,
    allowance: &Allowance,
    update: bool,
) -> Result<String, String> {
    let name = shot.file_stem().unwrap_or_default().to_string_lossy();
    let shown = read(shot)?;
    let diff = shot.with_file_name(format!("{name}{DIFF}.png"));
    forget(&diff)?;
    if update {
        compare::whole(shot, &shown)?;
        golden
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .map_err(|problem| at(golden, problem))?;
        std::fs::write(golden, &shown).map_err(|problem| at(golden, problem))?;
        return Ok(format!("{name}: golden saved"));
    }
    if !golden.is_file() {
        return Err(format!("{name}: no golden at {}", golden.display()));
    }
    let saved = read(golden)?;
    let (shown, saved) = ((shot, shown.as_slice()), (golden, saved.as_slice()));
    match compare(shown, saved, allowance.shade)? {
        Verdict::Resized(new, old) => Err(format!(
            "{name}: the shot is {}x{}, the golden {}x{}",
            new.0, new.1, old.0, old.1
        )),
        Verdict::Compared(found) if allowance.allows(&found) => {
            Ok(format!("{name}: {}", allowance.share(&found)))
        }
        Verdict::Compared(found) => {
            compare::mark(shown, saved, allowance, &diff)?;
            let [left, top, right, bottom] = found.area.unwrap_or_default();
            Err(format!(
                "{name}: {}, more than the {}% allowed; worst channel {} of 255 off, inside {left},{top} to {right},{bottom}; see {}",
                allowance.share(&found), allowance.percent, found.worst, diff.display()
            ))
        }
    }
}

/// The names of the pictures in `folder`, in order.
fn names(folder: &Path) -> Result<Vec<String>, String> {
    let entries = std::fs::read_dir(folder).map_err(|problem| at(folder, problem))?;
    let paths: Vec<PathBuf> = entries
        .map(|entry| {
            entry
                .map(|entry| entry.path())
                .map_err(|problem| at(folder, problem))
        })
        .collect::<Result<_, _>>()?;
    let pictures = paths.iter().filter(|path| {
        path.extension()
            .is_some_and(|kind| kind.eq_ignore_ascii_case("png"))
    });
    if let Some(loud) = pictures
        .clone()
        .find(|path| path.extension().is_some_and(|kind| kind != "png"))
    {
        return Err(at(loud, "name it .png, in small letters"));
    }
    let mut names: Vec<String> = pictures
        .filter_map(|path| path.file_stem()?.to_str().map(str::to_owned))
        .collect();
    names.retain(|name| !name.ends_with(DIFF));
    names.sort_unstable();
    Ok(names)
}

/// Runs `work` for every name at once, on every core; the answers keep the names' order.
fn together<T: Send>(names: &[String], work: impl Fn(&str) -> T + Sync) -> Vec<T> {
    let cores = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(names.len());
    let next = AtomicUsize::new(0);
    let (next, work, (tell, answers)) = (&next, &work, mpsc::channel());
    std::thread::scope(|scope| {
        for tell in vec![tell; cores] {
            let _lane = scope.spawn(move || {
                let turns = std::iter::from_fn(|| Some(next.fetch_add(1, Ordering::Relaxed)));
                let mut taken =
                    turns.map_while(|turn| names.get(turn).map(|name| (turn, work(name))));
                taken.try_for_each(|answer| tell.send(answer))
            });
        }
    });
    let mut done: Vec<(usize, T)> = answers.into_iter().collect();
    done.sort_unstable_by_key(|(turn, _)| *turn);
    done.into_iter().map(|(_, answer)| answer).collect()
}

/// Holds every picture in the folder `shots` to the golden of its name in `goldens`, or with `update` saves them
/// there. The words hold one line a picture.
///
/// # Errors
///
/// Every picture that fails, one line each; a golden no shot drew fails too, and so does a folder with no shots.
pub fn check_all(
    shots: &Path,
    goldens: &Path,
    allowance: &Allowance,
    update: bool,
) -> Result<String, String> {
    let drawn = names(shots)?;
    if drawn.is_empty() {
        return Err(at(shots, "no shots to compare"));
    }
    let picture = |folder: &Path, name: &str| folder.join(format!("{name}.png"));
    let answers = together(&drawn, |name| {
        check(
            &picture(shots, name),
            &picture(goldens, name),
            allowance,
            update,
        )
    });
    let saved = if goldens.is_dir() {
        names(goldens)?
    } else {
        Vec::new()
    };
    let orphans = saved
        .iter()
        .filter(|name| drawn.binary_search(name).is_err());
    let orphans = orphans.map(|name| {
        Err(format!(
            "{name}: no shot drew this golden; delete it if its test is gone"
        ))
    });
    let (passed, failed): (Vec<_>, Vec<_>) =
        answers.into_iter().chain(orphans).partition(Result::is_ok);
    if failed.is_empty() {
        return Ok(passed.into_iter().flatten().collect::<Vec<_>>().join("\n"));
    }
    Err(failed
        .into_iter()
        .filter_map(Result::err)
        .collect::<Vec<_>>()
        .join("\n"))
}
