//! `@capi <derived>` ([FERROUI-CAPI-HOST]): the `FerroUI` host on `FerroUI`'s C ABI is an Osprey program compiled
//! with the application, so this command carries its source, as it carries the bridge entry `new` writes. The
//! step lays it in `ferroui-capi` beside the project `osprey-pkg` derived, with that project's manifest: the
//! same source roots without the folder of the bridge entry, and the host as the entry. A kit then carries
//! only `FerroUI`'s C library ([NATIVE-DISTRIBUTION]).

use crate::files;
use std::path::Path;

/// The host entry (`host.ospml`), the `@osprey/ferroui-native` host package, and the complete
/// `@osprey/ferroui` raw C ABI wrapper package, as this repository holds them.
const SOURCES: [(&str, &str); 9] = [
    ("host.ospml", include_str!("../../ferroui/capi/host.ospml")),
    (
        "nodes.ospml",
        include_str!("../../../../osprey/packages/ferroui_native/src/nodes.ospml"),
    ),
    (
        "ferro.ospml",
        include_str!("../../../../osprey/packages/ferroui_native/src/ferro.ospml"),
    ),
    (
        "abi.osp",
        include_str!("../../../../osprey/packages/ferroui/src/abi.osp"),
    ),
    (
        "capi.osp",
        include_str!("../../../../osprey/packages/ferroui/src/capi.osp"),
    ),
    (
        "core.osp",
        include_str!("../../../../osprey/packages/ferroui/src/core.osp"),
    ),
    (
        "objects.osp",
        include_str!("../../../../osprey/packages/ferroui/src/objects.osp"),
    ),
    (
        "runtime.osp",
        include_str!("../../../../osprey/packages/ferroui/src/runtime.osp"),
    ),
    (
        "views.osp",
        include_str!("../../../../osprey/packages/ferroui/src/views.osp"),
    ),
];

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
    SOURCES
        .iter()
        .try_for_each(|(name, text)| files::write(&folder.join(name), text.as_bytes()))?;
    files::write(&folder.join("osprey.toml"), hosted.as_bytes())
}

/// `manifest` with the folder of its entry, the bridge entry, swapped for the host's own folder, and the host
/// as its entry. Both folders sit at the same depth, so every other source root still names its folder.
fn hosted(manifest: &str) -> Result<String, String> {
    let entry = manifest
        .lines()
        .find_map(|line| line.trim().strip_prefix("entry = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .ok_or("the derived project names no entry")?;
    let (bridge, _) = entry
        .rsplit_once('/')
        .ok_or_else(|| format!("the entry {entry} is in no folder of its own"))?;
    let quoted = format!("\"{bridge}\"");
    let roots = manifest
        .lines()
        .find(|line| line.trim_start().starts_with("source_roots = ["))
        .filter(|line| line.contains(&quoted))
        .ok_or_else(|| format!("no source root names the entry's folder {bridge}"))?;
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
