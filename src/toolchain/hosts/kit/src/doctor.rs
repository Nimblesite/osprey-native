//! `osprey-native doctor`: the compiler, and what each host of this release needs on this
//! machine ([NATIVE-KIT-DOCTOR]). A host whose store requires its own toolchain, such as Xcode
//! for iOS, says so here instead of failing in the middle of a build.

use crate::kit::{compiler_version, Kit};
use crate::store::{fits, folder, index};
use crate::{say, Context};
use std::io::Write;

/// Whether `program` is on the `PATH`.
fn on_path(program: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|folder| {
        folder.join(program).is_file() || folder.join(format!("{program}.exe")).is_file()
    })
}

fn host_line(context: &Context, host: &str, out: &mut dyn Write) -> Result<(), String> {
    let folder = folder(context, host);
    if !folder.join("kit.json").is_file() {
        return say(
            out,
            &format!("{host:<10} not installed (osprey-native hosts add {host})"),
        );
    }
    let kit = Kit::read(&folder)?;
    let missing: Vec<String> = kit
        .needs
        .iter()
        .filter(|(program, _)| !on_path(program))
        .map(|(program, why)| format!("{program}: {why}"))
        .collect();
    if missing.is_empty() {
        say(out, &format!("{host:<10} ready"))
    } else {
        say(out, &format!("{host:<10} needs {}", missing.join("; ")))
    }
}

/// Reports the compiler and every host this release has for this machine.
pub(crate) fn report(context: &Context, out: &mut dyn Write) -> Result<(), String> {
    match compiler_version(context) {
        Ok(version) => say(out, &format!("osprey     {version}"))?,
        Err(problem) => say(out, &format!("osprey     missing: {problem}"))?,
    }
    for entry in index(context)?
        .kits
        .iter()
        .filter(|kit| kit.host != "packages" && fits(&kit.platform))
    {
        host_line(context, &entry.host, out)?;
    }
    Ok(())
}
