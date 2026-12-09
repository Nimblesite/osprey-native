//! A kit's manifest and the build and launch it describes ([NATIVE-KIT-MANIFEST]).
//!
//! `kit.json` holds the compiler release the host was built against, the tools its steps call,
//! the steps that turn a project into what the host loads, and the host's own command line.
//! Each step and the launch are argument lists, never shell text. `%kit%`, `%project%`,
//! `%build%`, `%name%`, `%osprey%` and `%derived%` (the project `osprey-pkg` derives) are filled in. A step whose first word starts with `@` is
//! one of this command's own: `@copy`, `@fill`, `@capi` ([FERROUI-CAPI-HOST]) and, as a launch, `@serve` ([NATIVE-KIT-WEB]).

use crate::store::{ensure, finish};
use crate::{capi, files, project, say, web, Context};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The manifest at the root of every kit.
#[derive(Deserialize)]
pub(crate) struct Kit {
    /// The host's name.
    pub(crate) host: String,
    /// The kit's version: the release it came from.
    pub(crate) version: String,
    /// The compiler release whose bridge layout the host was built against ([NATIVE-KIT-PIN]).
    pub(crate) osprey: String,
    /// Programs the steps or the launch call, each with the reason a developer needs it.
    #[serde(default)]
    pub(crate) needs: BTreeMap<String, String>,
    /// The commands that build a project for this host, in order.
    #[serde(default)]
    steps: Vec<Vec<String>>,
    /// The command that starts the host.
    launch: Vec<String>,
    /// Environment variables the host is started with.
    #[serde(default)]
    env: BTreeMap<String, String>,
    /// The kit's own folder.
    #[serde(skip)]
    folder: PathBuf,
}

impl Kit {
    /// Reads `kit.json` in `folder`.
    pub(crate) fn read(folder: &Path) -> Result<Self, String> {
        let file = folder.join("kit.json");
        let text = files::text(&file)?;
        let mut kit: Self = serde_json::from_str(&text)
            .map_err(|problem| format!("{} is malformed: {problem}", file.display()))?;
        kit.folder = folder.to_path_buf();
        Ok(kit)
    }
}

/// `word` with each placeholder replaced by its value, in one pass: a value that itself holds a
/// placeholder, such as a project folder named `%osprey%`, is never filled again.
fn fill(word: &str, values: &[(&str, std::borrow::Cow<'_, str>)]) -> String {
    let (mut text, mut rest) = (String::new(), word);
    while let Some((before, after)) = rest.split_once('%') {
        text.push_str(before);
        let found = values
            .iter()
            .find_map(|(token, value)| Some((value, after.strip_prefix(token.get(1..)?)?)));
        if let Some((value, left)) = found {
            text.push_str(value);
            rest = left;
        } else {
            text.push('%');
            rest = after;
        }
    }
    text + rest
}

/// A project being built for one kit: the values a manifest's `{names}` stand for.
struct Build<'run> {
    context: &'run Context,
    kit: &'run Kit,
    project: &'run Path,
    output: PathBuf,
}

impl Build<'_> {
    fn filled(&self, word: &str) -> String {
        let name = self
            .project
            .file_name()
            .map_or_default(|name| name.to_string_lossy().into_owned());
        let derived = self.project.join(".osprey").join("build");
        let values = [
            ("%kit%", self.kit.folder.to_string_lossy()),
            ("%project%", self.project.to_string_lossy()),
            ("%build%", self.output.to_string_lossy()),
            ("%name%", name.as_str().into()),
            ("%osprey%", self.context.osprey.as_str().into()),
            ("%derived%", derived.to_string_lossy()),
        ];
        fill(word, &values)
    }

    fn words(&self, words: &[String]) -> Vec<String> {
        words.iter().map(|word| self.filled(word)).collect()
    }

    /// The command for `words`, in the project folder with the kit's environment.
    fn command(&self, words: &[String]) -> Result<Command, String> {
        let (program, arguments) = words.split_first().ok_or("a kit step names no program")?;
        let mut command = Command::new(program);
        let _ = command.args(arguments).current_dir(self.project);
        for (name, value) in &self.kit.env {
            let _ = command.env(name, self.filled(value));
        }
        Ok(command)
    }

    fn step(&self, words: &[String]) -> Result<(), String> {
        let words = self.words(words);
        match words
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .as_slice()
        {
            ["@copy", from, to] => web::copy(Path::new(from), Path::new(to)),
            ["@capi", derived] => capi::lay(Path::new(derived)),
            ["@fill", from, to, token, value] => {
                web::fill(Path::new(from), Path::new(to), token, value)
            }
            [name, ..] if name.starts_with('@') => Err(format!(
                "this osprey-native does not know the kit step {name}"
            )),
            _ => finish(&mut self.command(&words)?, &words.join(" ")),
        }
    }
}

/// The host a project runs in: the one asked for, the first in its `native.toml` `[native] hosts`,
/// or this machine's default. A folder with no `osprey.toml` is no project.
fn chosen(project: &Path, asked: Option<&str>) -> Result<String, String> {
    if !project.join("osprey.toml").is_file() {
        return Err(format!(
            "{} is not an Osprey project: it has no osprey.toml",
            project.display()
        ));
    }
    if let Some(host) = asked {
        return Ok(host.to_owned());
    }
    let listed = std::fs::read_to_string(project.join("native.toml"))
        .ok()
        .and_then(|text| project::listed_host(&text));
    Ok(listed.unwrap_or_else(|| default_host().to_owned()))
}

/// The host that needs no platform toolchain on this machine ([NATIVE-KIT-DEFAULT]).
pub(crate) const fn default_host() -> &'static str {
    if cfg!(windows) {
        "winui"
    } else {
        "ferroui"
    }
}

/// The installed compiler's version, such as `0.35.0`.
pub(crate) fn compiler_version(context: &Context) -> Result<String, String> {
    let output = Command::new(&context.osprey)
        .arg("--version")
        .output()
        .map_err(|problem| format!("the osprey compiler ({}) did not start: {problem}; install it from https://www.ospreylang.dev/docs/installation/", context.osprey))?;
    let text = String::from_utf8_lossy(&output.stdout);
    let first = text.lines().next().unwrap_or_default();
    first
        .strip_prefix("osprey ")
        .map(|version| version.trim().to_owned())
        .ok_or_else(|| {
            format!(
                "`{} --version` answered {first:?}, not a version",
                context.osprey
            )
        })
}

/// A kit runs only applications built by the compiler release it was built against: the bridge
/// refuses any other layout, so the mismatch is named here, before anything is built.
fn pinned(context: &Context, kit: &Kit) -> Result<(), String> {
    built_for(context, &kit.host, &kit.version, &kit.osprey)
}

/// The same pin read from the release's `kits.json`, so a mismatch is named before the kit is fetched.
pub(crate) fn matches_compiler(context: &Context, host: &str, osprey: &str) -> Result<(), String> {
    built_for(context, host, crate::VERSION, osprey)
}

fn built_for(context: &Context, host: &str, version: &str, osprey: &str) -> Result<(), String> {
    let found = compiler_version(context)?;
    if found == osprey {
        Ok(())
    } else {
        Err(format!("the {host} host kit {version} is built for osprey {osprey}, but this is osprey {found}; install osprey {osprey} or the osprey-native release that matches {found}"))
    }
}

/// The project's build folder for `host`, refused when any part of it is a link.
fn output(project: &Path, host: &str) -> Result<PathBuf, String> {
    let built = project.join("build");
    let output = built.join("native").join(host);
    [&built, &built.join("native"), &output]
        .into_iter()
        .try_for_each(|part| files::unlinked(part))?;
    files::folder(&output)?;
    files::contained(&output)?;
    Ok(output)
}

/// Builds the project in `folder` for its host and answers what was built with.
pub(crate) fn build(
    context: &Context,
    folder: &Path,
    asked: Option<&str>,
    out: &mut dyn Write,
) -> Result<(Kit, PathBuf), String> {
    let host = chosen(folder, asked)?;
    // The folder's name reaches a bundle's property list and a device's shell as `%name%`.
    project::named(&folder.file_name().unwrap_or_default().to_string_lossy())?;
    let kit = ensure(context, &host, out)?;
    pinned(context, &kit)?;
    project::fetch(context, folder)?;
    let output = output(folder, &host)?;
    let run = Build {
        context,
        kit: &kit,
        project: folder,
        output: output.clone(),
    };
    kit.steps.iter().try_for_each(|step| run.step(step))?;
    say(out, &format!("Built for {host}: {}", output.display()))?;
    Ok((kit, output))
}

/// Builds the project, then starts its host with the application's own `arguments`.
pub(crate) fn launch(
    context: &Context,
    folder: &Path,
    asked: Option<&str>,
    arguments: &[String],
    out: &mut dyn Write,
) -> Result<(), String> {
    let (kit, output) = build(context, folder, asked, out)?;
    let run = Build {
        context,
        kit: &kit,
        project: folder,
        output,
    };
    let mut words = run.words(&kit.launch);
    words.extend(arguments.iter().cloned());
    match words
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["@serve", root, rest @ ..] => web::serve(Path::new(root), rest, out),
        _ => finish(&mut run.command(&words)?, &format!("the {} host", kit.host)),
    }
}
