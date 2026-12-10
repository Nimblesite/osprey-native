//! A new project and the `@osprey/native` sources it builds against ([NATIVE-KIT-TEMPLATE]).
//!
//! The starter application is the probe every host's suite already draws, so it cannot drift
//! from the hosts. `@osprey/native`, graphics and json come only from the package registry
//! through `osprey-pkg` ([NATIVE-DISTRIBUTION]): `new` locks them and each build fetches them.

use crate::kit::default_host;
use crate::store::{ensure, finish};
use crate::{files, say, Context};
use std::fmt::Write as _;
use std::io::Write;
use std::path::Path;
use std::process::Command;

const MANIFEST: &str = include_str!("../template/project.toml");
/// The hosts live beside `osprey.toml`, which osprey-pkg owns and refuses any other table in.
const HOSTS: &str = include_str!("../template/native.toml");
const IGNORE: &str = include_str!("../template/gitignore");
const BOUNDARY: &str = include_str!("../../gpui/probe/main.ospml");
const APPLICATION: &str = include_str!("../../gpui/probe/src/probe.ospml");
/// The host's side of the application: its entry and the slice reads it answers.
const ENTRY: &str = include_str!("../app/entry.ospml");
const SLICES: &str = include_str!("../app/slices.ospml");

/// A project's name, which is also its folder's: it starts with a letter and holds letters,
/// digits, `-` and `_`.
pub(crate) fn named(name: &str) -> Result<(), String> {
    let starts = name
        .chars()
        .next()
        .is_some_and(|letter| letter.is_ascii_alphabetic());
    if starts
        && name
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == '-' || letter == '_')
    {
        Ok(())
    } else {
        Err(format!("a project name starts with a letter and holds letters, digits, - and _; {name:?} does not"))
    }
}

/// `osprey-native new <name>`: writes the project, locks its packages and fetches the host.
/// With `--host none`, writes the starter project and host entry alone, without running
/// `osprey-pkg` or fetching a host kit ([NATIVE-KIT-TEMPLATE]).
pub(crate) fn create(
    context: &Context,
    here: &Path,
    name: &str,
    host: Option<&str>,
    out: &mut dyn Write,
) -> Result<(), String> {
    named(name)?;
    let folder = here.join(name);
    if folder.exists() {
        return Err(format!("{} already exists", folder.display()));
    }
    let host = host.unwrap_or_else(|| default_host());
    // A project whose packages or host could not be fetched is not left half made.
    written(context, &folder, name, host, out).inspect_err(|_| {
        let _ = std::fs::remove_dir_all(&folder);
    })?;
    say(
        out,
        &format!("Created {name}. Next:\n  cd {name}\n  osprey-native run"),
    )
}

fn written(
    context: &Context,
    folder: &Path,
    name: &str,
    host: &str,
    out: &mut dyn Write,
) -> Result<(), String> {
    write_template(folder, name, host)?;
    if host == "none" {
        return Ok(());
    }
    packages(context, folder, &["lock"])?;
    ensure(context, host, out).map(|_| ())
}

/// The project's manifest; the `FerroUI` C ABI host also depends on the registry packages it is compiled with.
fn manifest(name: &str, host: &str) -> String {
    let manifest = MANIFEST.replace("%name%", name);
    if host != "ferroui-capi" {
        return manifest;
    }
    let packages = crate::capi::PACKAGES
        .iter()
        .fold(String::new(), |mut lines, package| {
            let _ = writeln!(lines, "\"{package}\" = {{ epoch = 1, min_release = 1 }}");
            lines
        });
    manifest.replacen("[dependencies]\n", &format!("[dependencies]\n{packages}"), 1)
}

fn write_template(folder: &Path, name: &str, host: &str) -> Result<(), String> {
    let hosts = if host == "none" {
        HOSTS.replace("\"%host%\"", "")
    } else {
        HOSTS.replace("%host%", host)
    };
    files::write(
        &folder.join("osprey.toml"),
        manifest(name, host).as_bytes(),
    )?;
    files::write(&folder.join("native.toml"), hosts.as_bytes())?;
    files::write(&folder.join(".gitignore"), IGNORE.as_bytes())?;
    files::write(&folder.join("src").join("main.ospml"), BOUNDARY.as_bytes())?;
    files::write(
        &folder.join("src").join("probe.ospml"),
        APPLICATION.as_bytes(),
    )?;
    let entry = folder.join("host");
    files::write(&entry.join("entry.ospml"), ENTRY.as_bytes())?;
    files::write(&entry.join("slices.ospml"), SLICES.as_bytes())
}

/// The first host in `native.toml`'s `[native] hosts` list.
pub(crate) fn listed_host(manifest: &str) -> Option<String> {
    // The table may open the file.
    let table = format!("\n{manifest}");
    let table = table.split("\n[native]").nth(1)?;
    let table = table.split("\n[").next()?;
    // The key is `hosts` alone, and its list may span lines and quote either way.
    // A comment never names a host: no host's name holds `#`.
    let lines: Vec<&str> = table
        .lines()
        .map(|line| line.split('#').next().unwrap_or_default())
        .collect();
    let list = lines.iter().enumerate().find_map(|(at, line)| {
        let value = line.trim_start().strip_prefix("hosts")?.trim_start();
        value
            .starts_with('=')
            .then(|| lines.get(at..).unwrap_or_default().join("\n"))
    })?;
    let list = list.split(']').next()?;
    let first = list.split(['"', '\'']).nth(1)?;
    (!first.is_empty()).then(|| first.to_owned())
}

/// Runs `osprey-pkg <command> --project <project>` ([NATIVE-DISTRIBUTION]).
fn packages(context: &Context, project: &Path, command: &[&str]) -> Result<(), String> {
    let mut words: Vec<String> = command.iter().map(|&word| word.to_owned()).collect();
    words.extend([
        "--project".to_owned(),
        project.to_string_lossy().into_owned(),
    ]);
    let mut client = Command::new(&context.pkg);
    let _ = client.args(&words).current_dir(project);
    finish(&mut client, &format!("osprey-pkg {}", words.join(" ")))
}

/// Fetches the project's locked packages and derives the project the compiler builds.
pub(crate) fn fetch(context: &Context, project: &Path) -> Result<(), String> {
    files::unlinked(&project.join(".osprey"))?;
    packages(context, project, &["fetch"])?;
    packages(context, project, &["build", "--compiler", &context.osprey])
}
