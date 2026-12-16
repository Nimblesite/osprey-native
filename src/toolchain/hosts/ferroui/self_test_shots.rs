//! The FerroUI host's self-test ([UI-MACHINE-SELF-TEST]): `--self-test <script> <shots> --headless` opens the
//! application's real FerroUI window on FerroUI's headless platform (`FERROUI_HEADLESS=1`: Skia on the CPU and
//! the embedded Inter family, no display), plays the shared script ([`crate::self_test`]) through the host, and
//! makes each `shot` keep `<name>.png` beside `<name>.access.txt`. `--goldens <dir>` holds every picture to the
//! golden of its name ([`osprey_goldens`]); `--update-goldens` writes the goldens instead.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use osprey_goldens::Allowance;

use crate::cabi::{self, FerroHandle};
use crate::events::Touch;
use crate::host::Host;
use crate::rows::Shown;
use crate::self_test::{attempt, clean, failed_with, record, Attempt, Run, FRAMES, FRAME_SECONDS};

/// Where the goldens are, how much a shot may differ and whether the run writes them.
struct Goldens {
    folder: PathBuf,
    allowance: Allowance,
    update: bool,
}

/// A run between its steps.
struct Stepping {
    run: Run,
    goldens: Option<Goldens>,
    index: usize,
    frames: usize,
    running: usize,
    reported: Vec<String>,
    compared: Vec<Result<String, String>>,
}

/// One tick per frame the script sends, so the application's clock keeps real time with the processes it runs.
const TICK_MS: i64 = 16;
/// The frames a wait may last while processes run: five minutes, then it fails as any wait does.
const RUNNING_FRAMES: usize = 5 * 60 * 60;

thread_local! {
    static PENDING: RefCell<Option<Stepping>> = const { RefCell::new(None) };
    static VERDICT: RefCell<Option<Result<String, String>>> = const { RefCell::new(None) };
    static WINDOW: RefCell<Option<(Rc<Host>, FerroHandle)>> = const { RefCell::new(None) };
}

/// The goldens the command line names: `--goldens <dir>`, with `--update-goldens` to write them.
fn goldens(arguments: &[String]) -> Result<Option<Goldens>, String> {
    let update = arguments.iter().any(|argument| argument == "--update-goldens");
    let Some(index) = arguments.iter().position(|argument| argument == "--goldens") else {
        return match update {
            true => Err("--update-goldens needs --goldens <dir>".to_owned()),
            false => Ok(None),
        };
    };
    let folder = arguments.get(index + 1).ok_or("--goldens needs a folder")?;
    // FerroUI's headless platform draws on the CPU with the embedded Inter family: the same frame is the same pixels.
    let allowance = Allowance::new(0.0, 0)?;
    Ok(Some(Goldens { folder: PathBuf::from(folder), allowance, update }))
}

/// Reads the script and puts the next `ferro_app_run` on the headless platform.
pub fn prepare() -> Result<(), String> {
    let run = crate::self_test::load()?;
    let arguments: Vec<String> = std::env::args().collect();
    let goldens = goldens(&arguments)?;
    std::env::set_var("FERROUI_HEADLESS", "1");
    let stepping = Stepping { run, goldens, index: 0, frames: 0, running: 0, reported: Vec::new(), compared: Vec::new() };
    PENDING.with(|pending| *pending.borrow_mut() = Some(stepping));
    Ok(())
}

/// Starts the prepared run once the main window is shown; nothing without one.
pub fn begin(host: &Rc<Host>, window: FerroHandle) -> Result<(), String> {
    if PENDING.with(|pending| pending.borrow().is_none()) {
        return Ok(());
    }
    WINDOW.with(|slot| *slot.borrow_mut() = Some((host.clone(), window)));
    cabi::timer_start(TICK_MS, on_tick, 0).map(drop)
}

/// The run's exit status once `ferro_app_run` returned with `started`, its words printed.
pub fn verdict(started: i32) -> i32 {
    let verdict = VERDICT.with(|slot| slot.borrow_mut().take());
    match (started, verdict) {
        (0, Some(Ok(words))) => {
            println!("{words}");
            0
        }
        (_, Some(Err(problem))) => {
            eprintln!("self-test failed: {problem}");
            1
        }
        (_, _) => {
            eprintln!("self-test failed: the window closed before the script ended");
            1
        }
    }
}

extern "C" fn on_tick(_token: i64, _elapsed_us: i64) -> i64 {
    let Some((host, window)) = WINDOW.with(|slot| slot.borrow().clone()) else {
        return 1;
    };
    let Some(mut stepping) = PENDING.with(|pending| pending.borrow_mut().take()) else {
        return 1;
    };
    match advance(&host, window, &mut stepping) {
        Ok(false) => {
            PENDING.with(|pending| *pending.borrow_mut() = Some(stepping));
            0
        }
        Ok(true) => finish(window, ended(&host, stepping)),
        Err(problem) => finish(window, Err(problem)),
    }
}

/// Ends the run with `verdict` and closes the window, which ends `ferro_app_run`.
fn finish(window: FerroHandle, verdict: Result<String, String>) -> i64 {
    VERDICT.with(|slot| *slot.borrow_mut() = Some(verdict));
    WINDOW.with(|slot| slot.borrow_mut().take());
    crate::desktop::close_detached();
    if let Err(problem) = cabi::close(window) {
        eprintln!("self-test: the window did not close: {problem}");
    }
    1
}

/// The verdict of a run whose every step passed: any diagnostic or golden that failed fails it.
fn ended(host: &Host, mut stepping: Stepping) -> Result<String, String> {
    stepping.reported.extend(host.diagnostics());
    clean(stepping.reported)?;
    let (passed, failing): (Vec<_>, Vec<_>) = stepping.compared.into_iter().partition(Result::is_ok);
    let mut words: Vec<String> = passed.into_iter().flatten().collect();
    let failing: Vec<String> = failing.into_iter().filter_map(Result::err).collect();
    if !failing.is_empty() {
        return Err(format!("{} of the goldens differ:\n{}", failing.len(), failing.join("\n")));
    }
    words.push(format!("self-test ok ({} steps, headless FerroUI window)", stepping.run.steps.len()));
    Ok(words.join("\n"))
}

/// Plays steps until one waits for a frame (`false`) or the script ends (`true`).
fn advance(host: &Rc<Host>, window: FerroHandle, stepping: &mut Stepping) -> Result<bool, String> {
    while let Some((verb, words)) = stepping.run.steps.get(stepping.index).cloned() {
        let shown = host.shown();
        let index = stepping.index;
        let fail = |why: &str, extra: &[String]| {
            let mut combined = extra.to_vec();
            combined.extend(host.diagnostics());
            failed_with(index, &verb, &words, why, &shown, &combined)
        };
        match attempt(&shown, &verb, &words).map_err(|why| fail(&why, &stepping.reported))? {
            Attempt::Waiting(why) => {
                return if spent(host, stepping) { Err(fail(&why, &stepping.reported)) } else { Ok(false) }
            }
            Attempt::Sending(sends) => sends.into_iter().for_each(|send| host.send(send)),
            Attempt::Framing(count) => (0..count).for_each(|_| host.send(Touch::frame(FRAME_SECONDS))),
            Attempt::Recording(name, None) => shot(window, stepping, &name, &shown)?,
            Attempt::Recording(name, Some(title)) => {
                let target = crate::desktop::window_titled(&title).map_err(|why| fail(&why, &stepping.reported))?;
                shot(target, stepping, &name, &shown)?;
            }
        }
        stepping.reported.extend(host.diagnostics());
        stepping.index += 1;
        stepping.frames = 0;
        stepping.running = 0;
    }
    Ok(true)
}

/// Whether a wait has spent its frames; otherwise sends it one more. A wait spends its frames only while no
/// process runs: live playback takes as long as it plays, as in the windowless self-test, where a run finished
/// before the next frame, up to [`RUNNING_FRAMES`].
fn spent(host: &Rc<Host>, stepping: &mut Stepping) -> bool {
    if stepping.frames >= FRAMES || stepping.running >= RUNNING_FRAMES {
        return true;
    }
    host.send(Touch::frame(FRAME_SECONDS));
    match host.running() {
        true => stepping.running += 1,
        false => stepping.frames += 1,
    }
    false
}

/// Keeps the tree and the picture of `name`, and holds the picture to its golden.
fn shot(window: FerroHandle, stepping: &mut Stepping, name: &str, shown: &Shown) -> Result<(), String> {
    let shots = &stepping.run.shots;
    record(shots, name, shown)?;
    let picture = shots.join(format!("{name}.png"));
    cabi::capture_png(window, &picture.to_string_lossy()).map_err(|problem| format!("could not capture {name}: {problem}"))?;
    if let Some(goldens) = &stepping.goldens {
        let golden = goldens.folder.join(format!("{name}.png"));
        stepping.compared.push(osprey_goldens::check(&picture, &golden, &goldens.allowance, goldens.update));
    }
    Ok(())
}
