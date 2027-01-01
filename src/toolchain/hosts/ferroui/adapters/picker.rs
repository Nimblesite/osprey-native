//! Native file/folder/save pickers and file-manager reveal for the FerroUI C ABI host
//! ([NATIVE-HOST-CAPABILITIES], [NATIVE-HOSTS-COVERAGE]). A cancelled panel returns an empty path.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{ffi, rows::Ask, store};

/// Platform dialog backend for file, folder, and save pickers.
pub trait PickerBackend: Send + Sync {
    fn can_open(&self) -> bool;
    fn can_pick_folder(&self) -> bool;
    fn can_save(&self) -> bool;
    fn open_file(&self, types: &[String]) -> Result<Option<PathBuf>, String>;
    fn open_folder(&self) -> Result<Option<PathBuf>, String>;
    fn save_file(&self, suggested: &str) -> Result<Option<PathBuf>, String>;
}

/// Native OS dialog backend using platform tools (`osascript`, `zenity`, PowerShell).
#[cfg(feature = "desktop")]
pub struct SystemPicker;

#[cfg(feature = "desktop")]
impl PickerBackend for SystemPicker {
    fn can_open(&self) -> bool {
        true
    }
    fn can_pick_folder(&self) -> bool {
        true
    }
    fn can_save(&self) -> bool {
        true
    }
    fn open_file(&self, types: &[String]) -> Result<Option<PathBuf>, String> {
        run_open_file(types)
    }

    fn open_folder(&self) -> Result<Option<PathBuf>, String> {
        run_open_folder()
    }

    fn save_file(&self, suggested: &str) -> Result<Option<PathBuf>, String> {
        run_save_file(suggested)
    }
}

pub fn choose_with(backend: &dyn PickerBackend, ask: &Ask) -> Result<String, String> {
    if !backend.can_open() {
        return Err("This window has no file picker.".into());
    }
    let types = ask.texts(1);
    let limit = super::number(ask, 2, "limit")?;
    let slice = super::text(ask, 3, "slice")?;
    let Some(path) = backend.open_file(&types)? else {
        return Ok(String::new());
    };
    let text = path.to_string_lossy().into_owned();
    if !text.is_empty() {
        selected(&text, &types, &slice, limit)?;
    }
    Ok(text)
}

pub fn choose_folder_with(backend: &dyn PickerBackend) -> Result<String, String> {
    if !backend.can_pick_folder() {
        return Err("This window has no folder picker.".into());
    }
    let Some(path) = backend.open_folder()? else {
        return Ok(String::new());
    };
    Ok(path.to_string_lossy().into_owned())
}

pub fn save_with(backend: &dyn PickerBackend, ask: &Ask) -> Result<String, String> {
    if !backend.can_save() {
        return Err("This window has no save picker.".into());
    }
    let suggested = super::text(ask, 1, "name")?;
    let slice = super::text(ask, 2, "slice")?;
    let staged = ffi::get_slice(&slice).ok_or("save-file slice is missing")?;
    let Some(path) = backend.save_file(&suggested)? else {
        return Ok(String::new());
    };
    write_atomic(&path, &staged)?;
    Ok(path.to_string_lossy().into_owned())
}

pub(crate) fn reveal(ask: &Ask) -> Result<String, String> {
    reveal_with(ask, platform_reveal)
}

pub fn reveal_with(
    ask: &Ask,
    runner: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<String, String> {
    let raw = super::text(ask, 1, "path")?;
    let path = Path::new(&raw);
    if !path.is_absolute() {
        return Err("Reveal needs an absolute path".to_owned());
    }
    if !path.exists() {
        return Err(format!("Reveal cannot find {raw}"));
    }
    runner(path)?;
    Ok("{}".to_owned())
}

fn platform_reveal(path: &Path) -> Result<(), String> {
    let status = reveal_command(path).status().map_err(|e| e.to_string())?;
    status.success().then_some(()).ok_or_else(|| format!("Reveal exited with status {status}"))
}

#[cfg(target_os = "macos")]
pub(crate) fn reveal_command(path: &Path) -> Command {
    let mut command = Command::new("open");
    command.arg("-R").arg(path);
    command
}

#[cfg(target_os = "windows")]
pub(crate) fn reveal_command(path: &Path) -> Command {
    let mut command = Command::new("explorer");
    command.arg(format!("/select,{}", path.display()));
    command
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub(crate) fn reveal_command(path: &Path) -> Command {
    let mut command = Command::new("xdg-open");
    command.arg(path.parent().unwrap_or(path));
    command
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let staged = store::temporary(path);
    std::fs::write(&staged, text).map_err(|e| e.to_string())?;
    std::fs::rename(&staged, path).map_err(|e| e.to_string())
}

fn selected(path: &str, types: &[String], slice: &str, limit: u64) -> Result<(), String> {
    let extension = Path::new(path).extension().and_then(|value| value.to_str());
    if !types.is_empty()
        && !types.iter().any(|kind| {
            extension.is_some_and(|ext| ext.eq_ignore_ascii_case(kind.trim_start_matches('.')))
        })
    {
        return Err(format!("{path} is not one of {}", types.join(", ")));
    }
    if !slice.is_empty() && limit > 0 {
        ffi::put_slice(slice, &super::files::read_text(path, limit)?)?;
    }
    Ok(())
}

#[cfg(feature = "desktop")]
fn trimmed_path(stdout: &[u8]) -> Option<PathBuf> {
    let path = String::from_utf8_lossy(stdout).trim().to_owned();
    (!path.is_empty()).then(|| PathBuf::from(path))
}

#[cfg(all(feature = "desktop", target_os = "macos"))]
fn run_osascript(script: &str) -> Result<Option<PathBuf>, String> {
    let output = Command::new("osascript")
        .args(["-e", script])
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return if stderr.contains("(-128)") { Ok(None) } else { Err(stderr.trim().to_owned()) };
    }
    Ok(trimmed_path(&output.stdout))
}

#[cfg(all(feature = "desktop", target_os = "macos"))]
fn run_open_file(types: &[String]) -> Result<Option<PathBuf>, String> {
    let filter = if types.is_empty() {
        String::new()
    } else {
        let quoted: Vec<String> = types
            .iter()
            .map(|t| format!("\"{}\"", t.trim_start_matches('.').replace('"', "")))
            .collect();
        format!(" of type {{{}}}", quoted.join(", "))
    };
    run_osascript(&format!("POSIX path of (choose file{filter})"))
}

#[cfg(all(feature = "desktop", target_os = "macos"))]
fn run_open_folder() -> Result<Option<PathBuf>, String> {
    run_osascript("POSIX path of (choose folder)")
}

#[cfg(all(feature = "desktop", target_os = "macos"))]
fn run_save_file(suggested: &str) -> Result<Option<PathBuf>, String> {
    let default = if suggested.is_empty() {
        String::new()
    } else {
        let safe = suggested.replace(['\\', '"'], "");
        format!(" default name \"{safe}\"")
    };
    run_osascript(&format!("POSIX path of (choose file name{default})"))
}

#[cfg(all(feature = "desktop", not(target_os = "macos")))]
fn run_open_file(_types: &[String]) -> Result<Option<PathBuf>, String> {
    run_dialog(&["--file-selection"])
}

#[cfg(all(feature = "desktop", not(target_os = "macos")))]
fn run_open_folder() -> Result<Option<PathBuf>, String> {
    run_dialog(&["--file-selection", "--directory"])
}

#[cfg(all(feature = "desktop", not(target_os = "macos")))]
fn run_save_file(suggested: &str) -> Result<Option<PathBuf>, String> {
    if suggested.is_empty() {
        run_dialog(&["--file-selection", "--save"])
    } else {
        run_dialog(&["--file-selection", "--save", &format!("--filename={suggested}")])
    }
}

#[cfg(all(feature = "desktop", not(target_os = "macos"), not(windows)))]
fn run_dialog(args: &[&str]) -> Result<Option<PathBuf>, String> {
    let output = Command::new("zenity")
        .args(args)
        .output()
        .map_err(|e| format!("no file dialog helper available: {e}"))?;
    Ok(output.status.success().then(|| trimmed_path(&output.stdout)).flatten())
}

#[cfg(all(feature = "desktop", windows))]
fn run_dialog(args: &[&str]) -> Result<Option<PathBuf>, String> {
    let is_folder = args.contains(&"--directory");
    let is_save = args.contains(&"--save");
    let script = if is_folder {
        "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.FolderBrowserDialog; if ($d.ShowDialog() -eq 'OK') { $d.SelectedPath }"
    } else if is_save {
        "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.SaveFileDialog; if ($d.ShowDialog() -eq 'OK') { $d.FileName }"
    } else {
        "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.OpenFileDialog; if ($d.ShowDialog() -eq 'OK') { $d.FileName }"
    };
    let output = Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", script])
        .output()
        .map_err(|e| e.to_string())?;
    Ok(output.status.success().then(|| trimmed_path(&output.stdout)).flatten())
}
