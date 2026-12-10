//! `@capi <derived>` ([FERROUI-CAPI-HOST]): the `FerroUI` host on `FerroUI`'s C ABI is an Osprey program compiled
//! with the application, so this command carries its entry, as it carries the bridge entry `new` writes. The
//! step lays it in `ferroui-capi` beside the project `osprey-pkg` derived, with that project's manifest: the
//! same source roots without the folder of the bridge entry, and the host as the entry. `@osprey/ferroui` and
//! `@osprey/ferroui-native` come from the package registry as the project's own dependencies, and a kit
//! carries only `FerroUI`'s C library ([NATIVE-DISTRIBUTION]).

use crate::files;
use std::path::Path;

/// The host entry, as this repository holds it.
const HOST: &str = include_str!("../../ferroui/capi/host.ospml");

/// The registry packages the host is compiled with, which the derived project must hold as source roots.
pub(crate) const PACKAGES: [&str; 2] = ["@osprey/ferroui", "@osprey/ferroui-native"];

/// Lays the host beside `derived`, with a manifest of its own.
pub(crate) fn lay(derived: &Path) -> Result<(), String> {
    let folder = derived
        .parent()
        .ok_or_else(|| format!("{} has no parent folder", derived.display()))?
        .join("ferroui-capi");
    let manifest = files::text(&derived.join("osprey.toml"))?;
    let hosted = hosted(&manifest)
        .map_err(|problem| format!("{}: {problem}", derived.join("osprey.toml").display()))?;
    files::unlinked(&folder)?;
    files::write(&folder.join("host.ospml"), HOST.as_bytes())?;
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
        .find_map(|quoted| line.filter(|line| line.contains(&quoted)).map(|line| (line, quoted)))
        .ok_or_else(|| format!("no source root names the entry's folder {bridge}"))?;
    if let Some(missing) = PACKAGES
        .iter()
        .find(|package| !roots.contains(&format!("/{package}/")))
    {
        return Err(format!(
            "the FerroUI host needs {missing}: add it to the project's [dependencies] (osprey-pkg add {missing})"
        ));
    }
    Ok(manifest
        .lines()
        .map(|line| {
            if line == roots {
                line.replacen(&quoted, "\".\"", 1)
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
