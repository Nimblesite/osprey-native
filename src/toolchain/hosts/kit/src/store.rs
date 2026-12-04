//! The kits on this machine ([NATIVE-KIT-STORE]): fetched from one release's `kits.json`, held
//! to the digest it names ([NATIVE-KIT-VERIFY]) and kept under `<home>/<host>/<version>/`.

use crate::kit::Kit;
use crate::{files, say, Context, VERSION};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

/// One release's kits: `kits.json` beside the archives.
#[derive(Deserialize)]
pub(crate) struct Index {
    /// The release the kits belong to; it must be this command's version.
    pub(crate) version: String,
    /// Every kit of the release.
    pub(crate) kits: Vec<Entry>,
}

/// One archive of the release.
#[derive(Deserialize)]
pub(crate) struct Entry {
    /// The host's name, such as `ferroui`.
    pub(crate) host: String,
    /// The platform the archive runs on, or `any`.
    pub(crate) platform: String,
    /// The archive's file name in the release.
    pub(crate) file: String,
    /// The archive's SHA-256, in lowercase hex.
    pub(crate) sha256: String,
    /// The osprey release the kit was built against ([NATIVE-KIT-PIN]).
    pub(crate) osprey: String,
}

/// This machine's platform, as kits name it.
pub(crate) fn platform() -> String {
    let system = std::env::consts::OS;
    let machine = match std::env::consts::ARCH {
        "aarch64" => "arm64",
        "x86_64" => "x64",
        other => other,
    };
    format!("{system}-{machine}")
}

/// Whether a kit named for `named` runs here: this platform, its system alone (`macos`), or `any`.
pub(crate) fn fits(named: &str) -> bool {
    let here = platform();
    named == "any"
        || named == here
        || here
            .strip_prefix(named)
            .is_some_and(|rest| rest.starts_with('-'))
}

fn remote(source: &str) -> bool {
    source.starts_with("https://") || source.starts_with("http://")
}

/// Runs `program`, turning a start failure or a nonzero exit into the reason.
pub(crate) fn finish(command: &mut Command, what: &str) -> Result<(), String> {
    let status = command
        .status()
        .map_err(|problem| format!("{what}: cannot start: {problem}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{what} failed ({status})"))
    }
}

/// Copies `name` from the release folder to `target`.
fn fetch(context: &Context, name: &str, target: &Path) -> Result<(), String> {
    if remote(&context.source) {
        let url = format!("{}/{name}", context.source.trim_end_matches('/'));
        let mut curl = Command::new("curl");
        let _ = curl.args([
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--proto",
            "=https,http",
        ]);
        let _ = curl.arg("--output").arg(target).arg(&url);
        return finish(&mut curl, &format!("downloading {url}"));
    }
    let from = Path::new(&context.source).join(name);
    std::fs::copy(&from, target)
        .map(|_| ())
        .map_err(|problem| format!("cannot read {}: {problem}", from.display()))
}

/// This run's own download folder, deleted when it is done with, so two runs never read each
/// other's half-written files.
struct Scratch(PathBuf);

impl Scratch {
    fn new(context: &Context) -> Result<Self, String> {
        let folder = context
            .home
            .join("downloads")
            .join(std::process::id().to_string());
        files::folder(&folder)?;
        Ok(Self(folder))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The release's index, refused unless it is this command's own version.
pub(crate) fn index(context: &Context) -> Result<Index, String> {
    let scratch = Scratch::new(context)?;
    let file = scratch.0.join("kits.json");
    fetch(context, "kits.json", &file)?;
    let text = files::text(&file)?;
    let index: Index = serde_json::from_str(&text)
        .map_err(|problem| format!("kits.json is malformed: {problem}"))?;
    if index.version == VERSION {
        Ok(index)
    } else {
        Err(format!(
            "the kits at {} are version {}, but this is osprey-native {VERSION}",
            context.source, index.version
        ))
    }
}

fn digest(file: &Path) -> Result<String, String> {
    let bytes = files::read(file)?;
    Ok(Sha256::digest(&bytes)
        .iter()
        .fold(String::new(), |hex, byte| format!("{hex}{byte:02x}")))
}

/// Where `host`'s kit of this version is kept.
pub(crate) fn folder(context: &Context, host: &str) -> PathBuf {
    context.home.join(host).join(VERSION)
}

fn entry<'index>(index: &'index Index, host: &str) -> Result<&'index Entry, String> {
    index
        .kits
        .iter()
        .find(|entry| entry.host == host && fits(&entry.platform))
        .ok_or_else(|| {
            let known: Vec<&str> = index
                .kits
                .iter()
                .filter(|kit| fits(&kit.platform))
                .map(|kit| kit.host.as_str())
                .collect();
            format!(
                "there is no {host} host kit for {}; this release has: {}",
                platform(),
                known.join(", ")
            )
        })
}

/// Downloads, checks and unpacks `host`'s kit; a kit whose digest differs is never unpacked.
fn install(context: &Context, host: &str, out: &mut dyn Write) -> Result<(), String> {
    // The index is read and its scratch folder gone before this run's own is made.
    let index = index(context)?;
    let entry = entry(&index, host)?;
    crate::kit::matches_compiler(context, host, &entry.osprey)?;
    if !files::plain(&entry.file) {
        return Err(format!(
            "kits.json names the file {:?}, which is not a plain file name; nothing was fetched",
            entry.file
        ));
    }
    let scratch = Scratch::new(context)?;
    let archive = scratch.0.join(&entry.file);
    say(
        out,
        &format!("Fetching the {host} host kit {VERSION} ({})", entry.file),
    )?;
    fetch(context, &entry.file, &archive)?;
    let found = digest(&archive)?;
    if found != entry.sha256 {
        return Err(format!(
            "{} has SHA-256 {found}, but the release names {}; nothing was installed",
            entry.file, entry.sha256
        ));
    }
    unpack(&archive, &folder(context, host))
}

/// A kit being unpacked, deleted when this run is done with it unless it was moved into place.
struct Staging(PathBuf);

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Unpacks into this run's own fresh folder, then moves it into place, so a kit is whole or absent.
fn unpack(archive: &Path, target: &Path) -> Result<(), String> {
    let staging =
        Staging(target.with_file_name(format!("{VERSION}.{}.partial", std::process::id())));
    let staging = &staging.0;
    let _ = std::fs::remove_dir_all(staging);
    files::folder(staging)?;
    let mut tar = Command::new("tar");
    let _ = tar.arg("-xzf").arg(archive).arg("-C").arg(staging);
    finish(&mut tar, &format!("unpacking {}", archive.display()))?;
    if target.exists() {
        files::remove(target)?;
    }
    std::fs::rename(staging, target)
        .map_err(|problem| format!("cannot install into {}: {problem}", target.display()))
}

/// `host`'s kit, fetched first when this machine does not have it.
pub(crate) fn ensure(context: &Context, host: &str, out: &mut dyn Write) -> Result<Kit, String> {
    // A host's name becomes a folder under the store: one that could name another folder is
    // refused, wherever it came from (`--host`, a project's `osprey.toml`).
    if !files::host_name(host) {
        return Err(format!(
            "a host's name is a lowercase letter, then lowercase letters, digits, - and _; {host:?} is not"
        ));
    }
    let folder = folder(context, host);
    if !folder.join("kit.json").is_file() {
        install(context, host, out)?;
    }
    let kit = Kit::read(&folder)?;
    if kit.host == host && kit.version == VERSION {
        Ok(kit)
    } else {
        Err(format!(
            "{} holds the {} kit {}, not {host} {VERSION}; remove it and fetch again",
            folder.display(),
            kit.host,
            kit.version
        ))
    }
}

/// Names the hosts this release has for this machine, marking the installed ones.
pub(crate) fn list(context: &Context, out: &mut dyn Write) -> Result<(), String> {
    for entry in index(context)?
        .kits
        .iter()
        .filter(|kit| kit.host != "packages" && fits(&kit.platform))
    {
        let installed = folder(context, &entry.host).join("kit.json").is_file();
        say(
            out,
            &format!(
                "{:<10} {}",
                entry.host,
                if installed {
                    "installed"
                } else {
                    "not installed"
                }
            ),
        )?;
    }
    Ok(())
}

/// Deletes every installed version of `host`'s kit.
pub(crate) fn remove(context: &Context, host: &str, out: &mut dyn Write) -> Result<(), String> {
    let folder = context.home.join(host);
    if !files::host_name(host) || !folder.is_dir() {
        return Err(format!("no {host} host kit is installed"));
    }
    files::remove(&folder)?;
    say(out, &format!("Removed the {host} host kit"))
}
