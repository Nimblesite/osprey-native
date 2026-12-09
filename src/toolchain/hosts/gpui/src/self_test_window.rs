//! The self-test in the GPUI host's own window ([UI-MACHINE-SELF-TEST]): each step of the shared
//! script ([`crate::self_test`]) looked at in the live window, its events sent through the view,
//! and each shot rendered to a PNG beside the accessibility tree the headless run records.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui_kit::*;

use crate::host::HostView;
use crate::self_test::{attempt, clean, failed, record, Attempt, Run, FRAME_SECONDS};

/// How long a windowed step waits for what it needs before it fails, and how often it looks.
const PATIENCE: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(50);

/// Saves what the window shows beside the run, and refuses a blank picture: the shot must
/// have size and at least two different pixels, or the step fails saying why.
fn capture(shots: &Path, name: &str, window: &mut Window) -> Result<(), String> {
    let path = shots.join(format!("{name}.png"));
    window
        .render_to_image()
        .map_err(|problem| format!("could not render {}: {problem:?}", path.display()))?
        .save(&path)
        .map_err(|problem| format!("could not save {}: {problem}", path.display()))?;
    let shot = image::open(&path)
        .map_err(|problem| format!("could not read back {}: {problem}", path.display()))?
        .to_rgba8();
    let (width, height) = shot.dimensions();
    if width == 0 || height == 0 {
        return Err(format!(
            "the shot {} is empty: {width} by {height}",
            path.display()
        ));
    }
    let first = shot.get_pixel(0, 0);
    if shot.pixels().all(|pixel| pixel == first) {
        return Err(format!(
            "the shot {} is blank: every one of its {} pixels is the same",
            path.display(),
            width * height
        ));
    }
    Ok(())
}

/// Drives the real window from the script, then ends the process with the verdict.
pub fn in_window(run: Run, window: &mut Window, cx: &mut Context<HostView>) {
    let main_window = window.window_handle();
    cx.spawn_in(window, async move |view, cx| {
        let verdict = drive(&run, main_window, &view, cx).await;
        if let Err(problem) = &verdict {
            eprintln!("self-test failed: {problem}");
        }
        if verdict.is_ok() {
            println!("self-test ok ({} steps, in a window)", run.steps.len());
        }
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        crate::adapters::reap_audio();
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        drop(crate::adapters::Cleanup);
        std::process::exit(i32::from(verdict.is_err()));
    })
    .detach();
}

fn gone(problem: impl std::fmt::Display) -> String {
    format!("the window closed: {problem}")
}

async fn drive(
    run: &Run,
    main_window: gpui_kit::AnyWindowHandle,
    view: &WeakEntity<HostView>,
    cx: &mut AsyncWindowContext,
) -> Result<(), String> {
    for (index, (verb, words)) in run.steps.iter().enumerate() {
        if verb == "shot" {
            rendered(cx).await?;
        }
        let began = Instant::now();
        loop {
            let done = main_window
                .update(cx, |_, window, app| {
                    view.update(app, |view, cx| {
                        step(run, view, (index, verb, words), began, window, cx)
                    })
                })
                .map_err(gone)?
                .map_err(gone)??;
            match done {
                Some(wait) if wait.is_zero() => break,
                Some(wait) => {
                    cx.background_executor().timer(wait).await;
                    break;
                }
                None => cx.background_executor().timer(POLL).await,
            }
        }
    }
    view.update(cx, |view, _| clean(view.messages.clone()))
        .map_err(gone)?
}

/// A state assertion may pass before its redraw. Capture only after a real frame,
/// bounded by the same deadline as every other windowed observation.
async fn rendered(cx: &mut AsyncWindowContext) -> Result<(), String> {
    let ready = Arc::new(AtomicBool::new(false));
    let completed = Arc::clone(&ready);
    cx.update(move |window, _| {
        window.refresh();
        window.on_next_frame(move |_, _| completed.store(true, Ordering::Release));
    })
    .map_err(gone)?;
    let began = Instant::now();
    while !ready.load(Ordering::Acquire) {
        if began.elapsed() > PATIENCE {
            return Err("the window did not render the requested screenshot frame".to_owned());
        }
        cx.background_executor().timer(POLL).await;
    }
    Ok(())
}

/// One look at a step: `None` to look again, or how long to let the display run once it is done.
fn step(
    run: &Run,
    view: &mut HostView,
    (index, verb, words): (usize, &String, &Vec<String>),
    began: Instant,
    window: &mut Window,
    cx: &mut Context<HostView>,
) -> Result<Option<Duration>, String> {
    let fail = |why: &str, view: &HostView| failed(index, verb, words, why, view.shown.as_ref());
    if verb == "close-child-window" {
        let child = view
            .detached_handle
            .take()
            .ok_or("no secondary window to close")?;
        child
            .update(cx, |_, child, _| child.remove_window())
            .map_err(gone)?;
        return Ok(Some(Duration::ZERO));
    }
    if verb == "windows" {
        let expected: usize = words
            .first()
            .and_then(|n| n.parse().ok())
            .ok_or("windows requires a count")?;
        return if cx.windows().len() == expected {
            Ok(Some(Duration::ZERO))
        } else if began.elapsed() > PATIENCE {
            Err(fail("native window count differed", view))
        } else {
            Ok(None)
        };
    }
    match attempt(view.shown.as_ref(), verb, words).map_err(|why| fail(&why, view))? {
        Attempt::Waiting(why) if began.elapsed() > PATIENCE => Err(fail(&why, view)),
        Attempt::Waiting(_) => Ok(None),
        Attempt::Sending(sends) => {
            for send in &sends {
                view.send(send.clone(), window, cx);
            }
            Ok(Some(Duration::ZERO))
        }
        Attempt::Framing(count) => Ok(Some(Duration::from_secs_f64(count as f64 * FRAME_SECONDS))),
        Attempt::Recording(name) => {
            record(&run.shots, &name, view.shown.as_ref())?;
            capture(&run.shots, &name, window)?;
            Ok(Some(Duration::ZERO))
        }
    }
}
