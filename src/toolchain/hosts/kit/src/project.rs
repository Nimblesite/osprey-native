//! A new project and the `@osprey/native` sources it builds against ([NATIVE-KIT-TEMPLATE]).
//!
//! The starter application is the probe every host's suite already draws, so it cannot drift
//! from the hosts. Until a registry serves `@osprey/native`, the package's sources arrive as the
//! `packages` kit of the same release and are laid into the project's `.osprey/native` folder,
//! which `osprey.toml` names as source roots ([NATIVE-KIT-PACKAGES]).

use crate::kit::default_host;
use crate::store::ensure;
use crate::{say, Context, VERSION};
use std::io::Write;
use std::path::Path;

const MANIFEST: &str = include_str!("../template/osprey.toml");
const IGNORE: &str = include_str!("../template/gitignore");
const BOUNDARY: &str = include_str!("../../gpui/probe/main.ospml");
const APPLICATION: &str = include_str!("../../gpui/probe/src/probe.ospml");
/// Where a project keeps the fetched package sources.
const PACKAGES: &str = ".osprey/native";

fn write(file: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent).map_err(|problem| format!("cannot create {}: {problem}", parent.display()))?;
    }
    std::fs::write(file, text).map_err(|problem| format!("cannot write {}: {problem}", file.display()))
}

fn named(name: &str) -> Result<(), String> {
    let starts = name.chars().next().is_some_and(|letter| letter.is_ascii_alphabetic());
    if starts && name.chars().all(|letter| letter.is_ascii_alphanumeric() || letter == '-' || letter == '_') {
        Ok(())
    } else {
        Err(format!("a project name starts with a letter and holds letters, digits, - and _; {name:?} does not"))
    }
}

/// `osprey-native new <name>`: writes the project, lays the package sources and fetches the host.
pub(crate) fn create(context: &Context, here: &Path, name: &str, host: Option<&str>, out: &mut dyn Write) -> Result<(), String> {
    named(name)?;
    let folder = here.join(name);
    if folder.exists() {
        return Err(format!("{} already exists", folder.display()));
    }
    let host = host.unwrap_or_else(|| default_host());
    write(&folder.join("osprey.toml"), &MANIFEST.replace("%name%", name).replace("%host%", host))?;
    write(&folder.join(".gitignore"), IGNORE)?;
    write(&folder.join("main.ospml"), BOUNDARY)?;
    write(&folder.join("src").join("probe.ospml"), APPLICATION)?;
    provide_packages(context, &folder, out)?;
    let _ = ensure(context, host, out)?;
    say(out, &format!("Created {name}. Next:\n  cd {name}\n  osprey-native run"))
}

/// The first host in the manifest's `[native] hosts` list.
pub(crate) fn listed_host(manifest: &str) -> Option<String> {
    let table = manifest.split("\n[native]").nth(1)?;
    let table = table.split("\n[").next()?;
    let line = table.lines().find(|line| line.trim_start().starts_with("hosts"))?;
    let first = line.split('"').nth(1)?;
    (!first.is_empty()).then(|| first.to_owned())
}

fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|problem| format!("cannot create {}: {problem}", to.display()))?;
    let entries = std::fs::read_dir(from).map_err(|problem| format!("cannot read {}: {problem}", from.display()))?;
    for entry in entries {
        let entry = entry.map_err(|problem| format!("cannot read {}: {problem}", from.display()))?;
        let (source, target) = (entry.path(), to.join(entry.file_name()));
        if source.is_dir() {
            copy_tree(&source, &target)?;
        } else {
            let _ = std::fs::copy(&source, &target).map_err(|problem| format!("cannot copy {}: {problem}", source.display()))?;
        }
    }
    Ok(())
}

/// Lays this release's package sources into a project that builds against them and does not
/// hold this release's yet. A project that takes `@osprey/native` from a registry is left alone.
pub(crate) fn provide_packages(context: &Context, project: &Path, out: &mut dyn Write) -> Result<(), String> {
    let manifest = std::fs::read_to_string(project.join("osprey.toml")).map_err(|problem| format!("{} is not an Osprey project: {problem}", project.display()))?;
    let target = project.join(PACKAGES);
    let stamp = target.join("version");
    if !manifest.contains(PACKAGES) || std::fs::read_to_string(&stamp).is_ok_and(|held| held == VERSION) {
        return Ok(());
    }
    let kit = ensure(context, "packages", out)?;
    let _ = std::fs::remove_dir_all(&target);
    copy_tree(&kit.folder().join("packages"), &target)?;
    write(&stamp, VERSION)
}
