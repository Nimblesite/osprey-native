//! A new project and the `@osprey/native` sources it builds against ([NATIVE-KIT-TEMPLATE]).
//!
//! The starter application is the probe every host's suite already draws, so it cannot drift
//! from the hosts. Until a registry serves `@osprey/native`, the package's sources arrive as the
//! `packages` kit of the same release and are laid into the project's `.osprey/native` folder,
//! which `osprey.toml` names as source roots ([NATIVE-KIT-PACKAGES]).

use crate::kit::default_host;
use crate::store::ensure;
use crate::{files, say, Context, VERSION};
use std::io::Write;
use std::path::Path;

const MANIFEST: &str = include_str!("../template/project.toml");
const IGNORE: &str = include_str!("../template/gitignore");
const BOUNDARY: &str = include_str!("../../gpui/probe/main.ospml");
const APPLICATION: &str = include_str!("../../gpui/probe/src/probe.ospml");
/// Where a project keeps the fetched package sources.
const PACKAGES: &str = ".osprey/native";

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

/// `osprey-native new <name>`: writes the project, lays the package sources and fetches the host.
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
    let manifest = MANIFEST.replace("%name%", name).replace("%host%", host);
    files::write(&folder.join("osprey.toml"), manifest.as_bytes())?;
    files::write(&folder.join(".gitignore"), IGNORE.as_bytes())?;
    files::write(&folder.join("main.ospml"), BOUNDARY.as_bytes())?;
    files::write(
        &folder.join("src").join("probe.ospml"),
        APPLICATION.as_bytes(),
    )?;
    provide_packages(context, folder, out)?;
    ensure(context, host, out).map(|_| ())
}

/// The first host in the manifest's `[native] hosts` list.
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

/// Lays this release's package sources into a project that builds against them and does not
/// hold this release's yet. A project that takes `@osprey/native` from a registry is left alone.
pub(crate) fn provide_packages(
    context: &Context,
    project: &Path,
    out: &mut dyn Write,
) -> Result<(), String> {
    let manifest = std::fs::read_to_string(project.join("osprey.toml"))
        .map_err(|problem| format!("{} is not an Osprey project: {problem}", project.display()))?;
    let target = project.join(PACKAGES);
    files::unlinked(&project.join(".osprey"))?;
    files::unlinked(&target)?;
    let stamp = target.join("version");
    if !manifest.contains(PACKAGES)
        || std::fs::read_to_string(&stamp).is_ok_and(|held| held == VERSION)
    {
        return Ok(());
    }
    let kit = ensure(context, "packages", out)?;
    if target.exists() {
        files::remove(&target)?;
    }
    files::copy_tree(&kit.folder().join("packages"), &target)?;
    files::write(&stamp, VERSION.as_bytes())
}
