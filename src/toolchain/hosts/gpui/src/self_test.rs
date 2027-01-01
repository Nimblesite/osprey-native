//! One script beside each application, run with or without a window ([UI-MACHINE-SELF-TEST]).
//! Its steps name only what a screen reader announces, so the same file drives the WinUI host, this
//! host's real window and this host's C boundary alone. Every failure prints the accessibility
//! tree, and every `shot` keeps it beside the run, so an agent reads what it may act on.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::events::Touch;
use crate::rows::Shown;
use crate::screen::Screen;
#[cfg(gpui_host)]
use crate::replay as smoke;

#[path = "self_test_find.rs"]
mod find;
use find::{clicked, contextual, dragged, scrolled, typed, valued};

/// How many display frames a windowless `wait` or `gone` runs before it fails.
pub(crate) const FRAMES: usize = 600;
pub(crate) const FRAME_SECONDS: f64 = 1. / 60.;

/// What a step needs next.
#[derive(Debug, PartialEq)]
pub enum Attempt {
    /// Not yet true; the words say what is missing.
    Waiting(String),
    /// These events in order, then the step is done.
    Sending(Vec<Touch>),
    /// These many display frames, then the step is done.
    Framing(usize),
    /// A record of the accessibility tree (and a picture, where the host draws one) of the main window, or of the
    /// open window with this title, then the step is done.
    Recording(String, Option<String>),
}

/// A run's script and where its records go, from `--self-test <script> <shots> [--headless] [--live-processes]`.
pub struct Run {
    pub(crate) steps: Vec<(String, Vec<String>)>,
    pub(crate) shots: PathBuf,
}

/// Whether this launch is a self-test, and whether it has no window.
pub fn requested() -> Option<bool> {
    let arguments: Vec<String> = std::env::args().collect();
    arguments
        .iter()
        .any(|argument| argument == "--self-test")
        .then(|| arguments.iter().any(|argument| argument == "--headless"))
}

/// Reads the script the command line names.
pub fn load() -> Result<Run, String> {
    let arguments: Vec<String> = std::env::args().collect();
    let index = arguments
        .iter()
        .position(|argument| argument == "--self-test")
        .ok_or("--self-test was not given")?;
    let (Some(script), Some(shots)) = (arguments.get(index + 1), arguments.get(index + 2)) else {
        return Err("--self-test needs a script and a folder for its records".to_owned());
    };
    let text = std::fs::read_to_string(script)
        .map_err(|problem| format!("could not read {script}: {problem}"))?;
    let shots = PathBuf::from(shots);
    std::fs::create_dir_all(&shots)
        .map_err(|problem| format!("could not make {}: {problem}", shots.display()))?;
    Ok(Run {
        steps: parse(&text)?,
        shots,
    })
}

/// Parses `{"steps": [{"verb": "word"}, {"verb": ["word", "word"]}]}`.
pub fn parse(text: &str) -> Result<Vec<(String, Vec<String>)>, String> {
    let script: Value =
        serde_json::from_str(text).map_err(|problem| format!("malformed script: {problem}"))?;
    let steps = script
        .get("steps")
        .and_then(Value::as_array)
        .ok_or("a script holds a list of steps")?;
    steps
        .iter()
        .map(|step| {
            let (verb, words) = step
                .as_object()
                .filter(|members| members.len() == 1)
                .and_then(|members| members.iter().next())
                .ok_or_else(|| format!("a step is one verb: {step}"))?;
            let words = match words {
                Value::Array(items) => items.iter().filter_map(Value::as_str).collect(),
                other => other.as_str().into_iter().collect::<Vec<_>>(),
            };
            Ok((verb.clone(), words.into_iter().map(str::to_owned).collect()))
        })
        .collect()
}

/// What one step needs of the frame as it stands.
pub fn attempt(shown: &Shown, verb: &str, words: &[String]) -> Result<Attempt, String> {
    let word = |index: usize| {
        words
            .get(index)
            .map(String::as_str)
            .ok_or_else(|| format!("{verb} needs {} words", index + 1))
    };
    let number = |index: usize| {
        word(index)?
            .parse::<f64>()
            .map_err(|_| format!("{verb} needs a number, not {}", words[index]))
    };
    let screen = Screen::new(shown);
    Ok(match verb {
        "wait" if screen.shows(word(0)?) => Attempt::Sending(Vec::new()),
        "wait" => Attempt::Waiting(format!("nothing shows \"{}\"", word(0)?)),
        "gone" if !screen.shows(word(0)?) => Attempt::Sending(Vec::new()),
        "gone" => Attempt::Waiting(format!("\"{}\" still shows", word(0)?)),
        "invoke" => match (screen.element(word(0)?), screen.control(word(0)?)) {
            (Some((action, access)), _) => clicked(access, action),
            (None, Some((action, _))) => Attempt::Sending(vec![Touch::control(action, "")]),
            (None, None) => Attempt::Waiting(format!("nothing offers \"{}\"", word(0)?)),
        },
        "context" => match screen.element(word(0)?) {
            Some((action, access)) => contextual(access, action),
            None => Attempt::Waiting(format!("no context target {}", word(0)?)),
        },
        "set" => match screen.element(word(0)?) {
            Some((action, access)) => valued(access, action, number(1)?)?,
            None => Attempt::Waiting(format!("no slider \"{}\"", word(0)?)),
        },
        "drag" => match screen.element(word(0)?) {
            Some((action, access)) => dragged(access, action, number(1)?, number(2)?),
            None => Attempt::Waiting(format!("nothing to drag called \"{}\"", word(0)?)),
        },
        "scroll" => match screen.element(word(0)?) {
            Some((action, access)) => scrolled(access, action, number(1)?, number(2)?),
            None => Attempt::Waiting(format!("nothing to scroll over called \"{}\"", word(0)?)),
        },
        "toggle" => match screen.control(word(0)?) {
            Some((action, chosen)) => {
                let words = match chosen {
                    true => "false",
                    false => "true",
                };
                Attempt::Sending(vec![Touch::control(action, words)])
            }
            None => Attempt::Waiting(format!("no switch \"{}\"", word(0)?)),
        },
        "type" => match (screen.control(word(0)?), screen.element(word(0)?)) {
            (Some((action, _)), _) => Attempt::Sending(vec![Touch::control(action, word(1)?)]),
            (None, Some((action, access))) => typed(access, action, word(1)?),
            (None, None) => Attempt::Waiting(format!("no field \"{}\"", word(0)?)),
        },
        "choose" => match screen.chooser(word(0)?) {
            Some(found) => Attempt::Sending(vec![found]),
            None => Attempt::Waiting(format!("no row \"{}\"", word(0)?)),
        },
        "key" => match screen.scene() {
            Some((action, _)) => Attempt::Sending(vec![
                Touch::key(action, word(0).unwrap_or_default(), true),
                Touch::key(action, word(0).unwrap_or_default(), false),
            ]),
            None => Attempt::Waiting("no scene is drawn to take a key".to_owned()),
        },
        "frames" => Attempt::Framing(number(0)? as usize),
        "sleep" => Attempt::Framing((number(0)? / FRAME_SECONDS) as usize),
        "shot" => Attempt::Recording(word(0)?.to_owned(), words.get(1).cloned()),
        other => return Err(format!("there is no step called {other}")),
    })
}

/// The accessibility tree as an agent reads it: one line per thing it can act on, in drawing order.
pub fn tree(shown: &Shown) -> String {
    Screen::new(shown).outline()
}

pub(crate) fn record(shots: &Path, name: &str, shown: &Shown) -> Result<(), String> {
    let path = shots.join(format!("{name}.access.txt"));
    std::fs::write(&path, tree(shown) + "\n")
        .map_err(|problem| format!("could not write {}: {problem}", path.display()))
}

/// A failure, with what the app offers, so an agent can see what it may act on instead.
#[cfg(gpui_host)]
pub(crate) fn failed(index: usize, verb: &str, words: &[String], why: &str, shown: &Shown) -> String {
    failed_with(index, verb, words, why, shown, &[])
}

/// A failure including additional host-level diagnostics (e.g. a refused scene or frame before adoption, #85).
pub(crate) fn failed_with(
    index: usize,
    verb: &str,
    words: &[String],
    why: &str,
    shown: &Shown,
    extra: &[String],
) -> String {
    let mut reported: Vec<&str> = shown.diagnostics().collect();
    for message in extra {
        if !reported.contains(&message.as_str()) {
            reported.push(message.as_str());
        }
    }
    format!(
        "step {} {verb} {}: {why}\nthe accessibility tree offers:\n{}\ndiagnostics: {reported:?}",
        index + 1,
        words.join(" = "),
        tree(shown)
    )
}

/// Runs the script against the C boundary alone and returns the exit status. The FerroUI host plays it in a
/// headless FerroUI window instead, which keeps pictures (`self_test_shots.rs`).
#[cfg(gpui_host)]
pub fn windowless() -> i32 {
    match load().and_then(|run| perform_windowless(&run)) {
        Ok(steps) => {
            println!("self-test ok ({steps} steps, no window)");
            0
        }
        Err(problem) => {
            eprintln!("self-test failed: {problem}");
            1
        }
    }
}

#[cfg(gpui_host)]
fn perform_windowless(run: &Run) -> Result<usize, String> {
    let mut shown = smoke::started()?;
    let mut reported: Vec<String> = shown.diagnostics().map(str::to_owned).collect();
    for (index, (verb, words)) in run.steps.iter().enumerate() {
        let mut frames = 0;
        loop {
            let fail = |why: &str, shown: &Shown| failed(index, verb, words, why, shown);
            match attempt(&shown, verb, words).map_err(|why| fail(&why, &shown))? {
                Attempt::Waiting(why) if frames >= FRAMES => return Err(fail(&why, &shown)),
                Attempt::Waiting(_) => {
                    frame(&mut shown)?;
                    reported.extend(shown.diagnostics().map(str::to_owned));
                    frames += 1;
                }
                Attempt::Sending(sends) => {
                    for send in &sends {
                        smoke::dispatched(&mut shown, send)?;
                        reported.extend(shown.diagnostics().map(str::to_owned));
                    }
                    break;
                }
                Attempt::Framing(count) => {
                    for _ in 0..count {
                        frame(&mut shown)?;
                        reported.extend(shown.diagnostics().map(str::to_owned));
                    }
                    break;
                }
                Attempt::Recording(name, window) => {
                    main_only(window.as_deref())?;
                    record(&run.shots, &name, &shown)?;
                    break;
                }
            }
        }
    }
    clean(reported)?;
    Ok(run.steps.len())
}

#[cfg(gpui_host)]
fn frame(shown: &mut Shown) -> Result<(), String> {
    smoke::dispatched(shown, &Touch::frame(FRAME_SECONDS))
}

/// Refuses a shot of a window other than the main one, which this host cannot take.
#[cfg(gpui_host)]
pub(crate) fn main_only(window: Option<&str>) -> Result<(), String> {
    window.map_or(Ok(()), |title| Err(format!("this host shoots only its main window, not {title}")))
}

pub(crate) fn clean(mut reported: Vec<String>) -> Result<(), String> {
    reported.dedup();
    match reported.is_empty() {
        true => Ok(()),
        false => Err(format!("the app reported: {}", reported.join(" | "))),
    }
}

#[cfg(all(test, gpui_host))]
#[path = "self_test_tests.rs"]
mod tests;

#[cfg(all(test, gpui_host, not(app_dll)))]
#[path = "self_test_windowless_tests.rs"]
mod windowless_tests;
