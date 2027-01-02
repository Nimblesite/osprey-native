//! `@capi <derived>` ([FERROUI-CAPI-HOST]): the `FerroUI` host on `FerroUI`'s C ABI is an Osprey program compiled
//! with the application, so this command carries its source, as it carries the bridge entry `new` writes. The
//! step lays it in `ferroui-capi` beside the project `osprey-pkg` derived, with that project's manifest: the
//! same source roots without the folder of the bridge entry and the project's own copies of the two packages laid
//! here, and the host as the entry. A kit then carries only `FerroUI`'s C library ([NATIVE-DISTRIBUTION]).

use crate::files;
use std::path::Path;

// `SOURCES`: the host entry (`host.ospml`) and every source of the `@osprey/ferroui-native` host package and the
// `@osprey/ferroui` raw C ABI wrapper, each by its file name, as `build.rs` found them in this workspace.
include!(concat!(env!("OUT_DIR"), "/capi_sources.rs"));

/// Where `osprey-pkg` keeps a project's own copies of the packages in `SOURCES`, as a derived manifest names them.
const LAID: [&str; 2] = [
    "\"../../.osprey/packages/@osprey/ferroui/",
    "\"../../.osprey/packages/@osprey/ferroui-native/",
];

/// Lays the host beside `derived`, with a manifest of its own, in place of whatever an earlier release laid there.
pub(crate) fn lay(derived: &Path) -> Result<(), String> {
    let folder = derived
        .parent()
        .ok_or_else(|| format!("{} has no parent folder", derived.display()))?
        .join("ferroui-capi");
    let manifest = files::text(&derived.join("osprey.toml"))?;
    let hosted = hosted(&manifest)
        .map_err(|problem| format!("{}: {problem}", derived.join("osprey.toml").display()))?;
    files::unlinked(&folder)?;
    if folder.exists() {
        files::remove(&folder)?;
    }
    SOURCES
        .iter()
        .try_for_each(|(name, text)| files::write(&folder.join(name), text.as_bytes()))?;
    files::write(&folder.join("osprey.toml"), hosted.as_bytes())
}

/// `manifest` with the source root holding its entry, the bridge entry, swapped for the host's own folder, and the
/// host as its entry. That root is the entry's folder or, as Perception Studio lists it, the entry file itself; both
/// sit at the host folder's depth, so every other source root still names its folder.
fn hosted(manifest: &str) -> Result<String, String> {
    let entry = manifest
        .lines()
        .find_map(|line| line.trim().strip_prefix("entry = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .ok_or("the derived project names no entry")?;
    let (bridge, _) = entry
        .rsplit_once('/')
        .ok_or_else(|| format!("the entry {entry} is in no folder of its own"))?;
    let line = manifest
        .lines()
        .find(|line| line.trim_start().starts_with("source_roots = ["));
    let (roots, quoted) = [entry, bridge]
        .iter()
        .map(|root| format!("\"{root}\""))
        .find_map(|quoted| {
            line.filter(|line| line.contains(&quoted))
                .map(|line| (line, quoted))
        })
        .ok_or_else(|| format!("no source root names the entry's folder {bridge}"))?;
    Ok(manifest
        .lines()
        .map(|line| {
            if line == roots {
                unlaid(&line.replacen(&quoted, "\".\"", 1))
            } else if line.trim_start().starts_with("entry = \"") {
                "entry = \"host.ospml\"".to_owned()
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n")
}

/// The `source_roots` line without the packages laid here: the copies of this launcher match its kit's C library, and
/// a second copy would declare every binding twice.
fn unlaid(roots: &str) -> String {
    let (key, list) = roots.split_once('[').unwrap_or((roots, ""));
    let kept: Vec<_> = list
        .trim_end_matches(']')
        .split(", ")
        .filter(|root| !LAID.iter().any(|package| root.starts_with(package)))
        .collect();
    format!("{key}[{}]", kept.join(", "))
}
