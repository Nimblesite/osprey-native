//! Native file/folder/save pickers and file-manager reveal for the FerroUI host
//! ([GPUI-HOST-CAPABILITIES], [NATIVE-HOSTS-COVERAGE]). A cancelled panel returns an empty path.
use std::path::Path;
use std::process::Command;
use std::rc::Rc;

use ferroui_base::platform::storage::{
    FilePickerFileType, FilePickerOpenOptions, FilePickerSaveOptions, FolderPickerOpenOptions,
    IStorageItem, IStorageProvider,
};

use crate::{ffi, rows::Ask, store};

pub(crate) async fn choose(
    provider: Rc<dyn IStorageProvider>,
    ask: &Ask,
) -> Result<String, String> {
    if !provider.can_open() {
        return Err("This window has no file picker.".into());
    }
    let types = ask.texts(1);
    let limit = super::number(ask, 2, "limit")?;
    let slice = super::text(ask, 3, "slice")?;
    let options = options(&types);
    let files = provider
        .open_file_picker_async(options)
        .await
        .map_err(|e| e.to_string())?;
    let items: Vec<&dyn IStorageItem> = files.iter().map(|file| -> &dyn IStorageItem { file.as_ref() }).collect();
    let path = local_path(items, "file")?;
    // A cancelled picker answers the empty path and reads nothing.
    if !path.is_empty() {
        selected(&path, &types, &slice, limit)?;
    }
    Ok(path)
}

pub(crate) async fn choose_folder(provider: Rc<dyn IStorageProvider>) -> Result<String, String> {
    if !provider.can_pick_folder() {
        return Err("This window has no folder picker.".into());
    }
    let folders = provider
        .open_folder_picker_async(FolderPickerOpenOptions::new())
        .await
        .map_err(|e| e.to_string())?;
    let items: Vec<&dyn IStorageItem> = folders.iter().map(|folder| -> &dyn IStorageItem { folder.as_ref() }).collect();
    local_path(items, "folder")
}

pub(crate) async fn save(
    provider: Rc<dyn IStorageProvider>,
    ask: &Ask,
) -> Result<String, String> {
    if !provider.can_save() {
        return Err("This window has no save picker.".into());
    }
    let suggested = super::text(ask, 1, "name")?;
    let slice = super::text(ask, 2, "slice")?;
    let staged = ffi::get_slice(&slice).ok_or("save-file slice is missing")?;
    let mut save_options = FilePickerSaveOptions::new();
    if !suggested.is_empty() {
        save_options.set_suggested_file_name(Some(suggested));
    }
    let result = provider
        .save_file_picker_with_result_async(save_options)
        .await
        .map_err(|e| e.to_string())?;
    let Some(file) = result.file else {
        return Ok(String::new());
    };
    let items: Vec<&dyn IStorageItem> = vec![file.as_ref()];
    let path = local_path(items, "destination")?;
    write_atomic(Path::new(&path), &staged)?;
    Ok(path)
}

/// The local path of the first of a picker's `items`, `what` the person selected: an empty path
/// when it picked nothing, a refusal when the first has none. Every item is released exactly once.
fn local_path(items: Vec<&dyn IStorageItem>, what: &str) -> Result<String, String> {
    let Some(first) = items.first() else {
        return Ok(String::new());
    };
    let path = first.try_get_local_path();
    for item in items {
        item.dispose();
    }
    path.ok_or_else(|| format!("The selected {what} has no local path."))
}

pub(crate) fn reveal(ask: &Ask) -> Result<String, String> {
    reveal_with(ask, platform_reveal)
}

pub(crate) fn reveal_with(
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
    let mut command = reveal_command(path);
    let status = command.status().map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("Reveal exited with status {status}"))
    }
}

#[cfg(target_os = "macos")]
fn reveal_command(path: &Path) -> Command {
    let mut command = Command::new("open");
    command.arg("-R").arg(path);
    command
}

#[cfg(target_os = "windows")]
fn reveal_command(path: &Path) -> Command {
    let mut command = Command::new("explorer");
    command.arg(format!("/select,{}", path.display()));
    command
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn reveal_command(path: &Path) -> Command {
    let mut command = Command::new("xdg-open");
    command.arg(path.parent().unwrap_or(path));
    command
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let staged = store::temporary(path);
    std::fs::write(&staged, text).map_err(|e| e.to_string())?;
    std::fs::rename(&staged, path).map_err(|e| e.to_string())
}

fn options(types: &[String]) -> FilePickerOpenOptions {
    let options = FilePickerOpenOptions::new();
    if types.is_empty() {
        return options;
    }
    let filter = FilePickerFileType::new(Some(&types.join(", ")));
    filter.set_patterns(Some(
        types
            .iter()
            .map(|kind| format!("*.{}", kind.trim_start_matches('.')))
            .collect(),
    ));
    options.with_file_type_filter(vec![filter])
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
