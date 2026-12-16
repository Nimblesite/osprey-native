//! `osprey-native`: starts an Osprey Native project, fetches host kits and runs an application
//! in a host ([NATIVE-KIT-CLI]). A developer needs this command and the `osprey` compiler;
//! nobody clones a repository or builds a host.
//!
//! A host kit is a prebuilt host with a `kit.json` that says how an application is built for it
//! and how the host is started ([NATIVE-KIT-MANIFEST]). This command knows no host: it fetches
//! the kit, checks its digest and follows its manifest.

mod capi;
mod doctor;
mod files;
mod goldens;
mod kit;
mod project;
mod store;
mod web;

use std::io::Write;
use std::path::PathBuf;

/// This command's version; a kit is fetched from the release of the same version
/// ([NATIVE-KIT-PIN]).
///
/// A release build is given its tag's version through `OSPREY_NATIVE_VERSION`, so no tracked
/// file is rewritten to stamp it.
pub const VERSION: &str = match option_env!("OSPREY_NATIVE_VERSION") {
    Some(version) => version,
    None => env!("CARGO_PKG_VERSION"),
};

const USAGE: &str = "usage:
  osprey-native new <name> [--host <host>|none]  start a project (and fetch its host)
  osprey-native run [--host <host>] [-- args]    build the application and open it in the host
  osprey-native build [--host <host>]            build the application for the host
  osprey-native hosts [list|add <host>|remove <host>]
  osprey-native goldens <shots> <goldens> [--allow 0.1%] [--shade 4] [--update]
                                                 hold new screenshots to saved ones
  osprey-native doctor                           say what each host needs on this machine
  osprey-native --version";

/// Where kits come from, where they are kept and which compiler builds applications.
pub(crate) struct Context {
    /// The folder kits are installed under: `OSPREY_NATIVE_HOME`, or `~/.osprey/hosts`.
    pub(crate) home: PathBuf,
    /// The release folder kits are fetched from: `OSPREY_NATIVE_KITS` (a URL or a local folder),
    /// or this version's GitHub release.
    pub(crate) source: String,
    /// The compiler: `OSPREY_BIN`, or `osprey` on the `PATH`.
    pub(crate) osprey: String,
    /// The package client ([NATIVE-DISTRIBUTION]): `OSPREY_PKG`, or `osprey-pkg` on the `PATH`.
    pub(crate) pkg: String,
}

impl Context {
    fn from_environment() -> Result<Self, String> {
        let home = match std::env::var_os("OSPREY_NATIVE_HOME") {
            Some(named) => PathBuf::from(named),
            None => PathBuf::from(user_home()?).join(".osprey").join("hosts"),
        };
        let source = std::env::var("OSPREY_NATIVE_KITS").unwrap_or_else(|_| {
            format!("https://github.com/Nimblesite/osprey-native/releases/download/v{VERSION}")
        });
        let osprey = std::env::var("OSPREY_BIN").unwrap_or_else(|_| "osprey".to_owned());
        let pkg = std::env::var("OSPREY_PKG").unwrap_or_else(|_| "osprey-pkg".to_owned());
        Ok(Self {
            home,
            source,
            osprey,
            pkg,
        })
    }
}

fn user_home() -> Result<String, String> {
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .map_err(|problem| format!("neither HOME nor USERPROFILE is set: {problem}"))
}

/// The value after `flag`, and the arguments without the pair.
fn option(arguments: &[String], flag: &str) -> Result<(Option<String>, Vec<String>), String> {
    let Some(at) = arguments.iter().position(|argument| argument == flag) else {
        return Ok((None, arguments.to_vec()));
    };
    let value = arguments
        .get(at + 1)
        .ok_or_else(|| format!("{flag} needs a value"))?;
    let rest = arguments
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != at && *index != at + 1);
    Ok((
        Some(value.clone()),
        rest.map(|(_, argument)| argument.clone()).collect(),
    ))
}

/// The arguments before `--` and the application's own after it.
fn split(arguments: &[String]) -> (Vec<String>, Vec<String>) {
    let mut parts = arguments.splitn(2, |argument| argument == "--");
    let ours = parts.next().unwrap_or_default().to_vec();
    (ours, parts.next().unwrap_or_default().to_vec())
}

/// Runs one command line, writing what it reports to `out`.
///
/// # Errors
///
/// The reason the command could not be carried out, ready to show.
pub fn run(arguments: &[String], out: &mut dyn Write) -> Result<(), String> {
    let (ours, passed) = split(arguments);
    let (host, ours) = option(&ours, "--host")?;
    let words: Vec<&str> = ours.iter().map(String::as_str).collect();
    let context = Context::from_environment()?;
    let here =
        std::env::current_dir().map_err(|problem| format!("no current folder: {problem}"))?;
    match words.as_slice() {
        ["--version"] => say(out, &format!("osprey-native {VERSION}")),
        ["new", name] => project::create(&context, &here, name, host.as_deref(), out),
        ["build"] => kit::build(&context, &here, host.as_deref(), out).map(|_| ()),
        ["run"] => kit::launch(&context, &here, host.as_deref(), &passed, out),
        ["hosts"] | ["hosts", "list"] => store::list(&context, out),
        ["hosts", "add", name] => store::ensure(&context, name, out).map(|_| ()),
        ["hosts", "remove", name] => store::remove(&context, name, out),
        ["goldens", ..] => say(out, &goldens::hold(ours.get(1..).unwrap_or_default())?),
        ["doctor"] => doctor::report(&context, out),
        _ => Err(USAGE.to_owned()),
    }
}

/// Writes one line to `out`.
pub(crate) fn say(out: &mut dyn Write, line: &str) -> Result<(), String> {
    writeln!(out, "{line}").map_err(|problem| format!("cannot write output: {problem}"))
}
