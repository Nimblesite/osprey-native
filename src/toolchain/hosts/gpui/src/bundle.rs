//! `--bundle <out> <Name> <id> <icon.png> <machine.json> [plist fragment]`: a macOS application
//! bundle of a kit's host and the application library it loads ([NATIVE-KIT-BUNDLE]). The
//! launcher carries the host's prefixed environment; the machine file is copied into Resources and
//! every path the launcher names is relative to the bundle, so the bundle runs wherever it is
//! moved. The last line printed is the bundle's path.

use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

const LSREGISTER: &str = "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister";
macro_rules! plist_template {
    () => {
        concat!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
            "<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" ",
            "\"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n",
            "<plist version=\"1.0\">\n<dict>\n",
            "    <key>CFBundleName</key><string>{name}</string>\n",
            "    <key>CFBundleDisplayName</key><string>{name}</string>\n",
            "    <key>CFBundleIdentifier</key><string>{id}</string>\n",
            "    <key>CFBundleExecutable</key><string>{name}</string>\n",
            "    <key>CFBundleIconFile</key><string>{name}</string>\n",
            "    <key>CFBundlePackageType</key><string>APPL</string>\n",
            "    <key>CFBundleShortVersionString</key><string>1.0</string>\n",
            "    <key>LSMinimumSystemVersion</key><string>12.0</string>\n",
            "    <key>NSHighResolutionCapable</key><true/>\n",
            "{fragment}</dict>\n</plist>\n",
        )
    };
}

use crate::app::FILE as APP_FILE;

static NEXT_TEMPORARY: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
struct Config {
    out: PathBuf,
    name: String,
    id: String,
    icon: PathBuf,
    machine: PathBuf,
    fragment: Option<PathBuf>,
}

struct Temporary(PathBuf);

impl Temporary {
    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Runs `--bundle`, reporting every refusal as `bundle failed: ...` and returning exit status 1.
pub fn run(arguments: &[String], prefix: &str) -> i32 {
    match attempt(arguments, prefix) {
        Ok(()) => 0,
        Err(problem) => {
            eprintln!("bundle failed: {problem}");
            1
        }
    }
}

fn attempt(arguments: &[String], prefix: &str) -> Result<(), String> {
    if !cfg!(target_os = "macos") {
        return Err("bundling is only available on macOS".to_owned());
    }
    let config = Config::parse(arguments)?;
    let application = named_application(std::env::var_os("OSPREY_NATIVE_APP"))?;
    let executable = std::env::current_exe()
        .map_err(|problem| format!("the host cannot find itself: {problem}"))?;
    let app = build(&config, &executable, &application, prefix)?;
    writeln!(std::io::stdout().lock(), "{}", app.display())
        .map_err(|problem| format!("could not print the bundle path: {problem}"))
}

impl Config {
    fn parse(arguments: &[String]) -> Result<Self, String> {
        match arguments {
            [out, name, id, icon, machine] => Ok(Self::new(out, name, id, icon, machine, None)),
            [out, name, id, icon, machine, fragment] => {
                Ok(Self::new(out, name, id, icon, machine, Some(fragment)))
            }
            _ => Err(
                "expected <out-dir> <Name> <bundle-id> <icon.png> <machine.json> [plist-fragment]"
                    .to_owned(),
            ),
        }
        .and_then(Self::named)
    }

    /// The name becomes the bundle's folder and its launcher's file: one that could name another
    /// folder, or hide, is refused.
    fn named(self) -> Result<Self, String> {
        let plain = self.name.chars().next().is_some_and(char::is_alphanumeric)
            && self
                .name
                .chars()
                .all(|letter| letter.is_alphanumeric() || matches!(letter, ' ' | '-' | '_' | '.'));
        if plain {
            Ok(self)
        } else {
            Err(format!(
                "a bundle name starts with a letter or digit and holds letters, digits, spaces, -, _ and .; {:?} does not",
                self.name
            ))
        }
    }

    fn new(
        out: &str,
        name: &str,
        id: &str,
        icon: &str,
        machine: &str,
        fragment: Option<&String>,
    ) -> Self {
        Self {
            out: PathBuf::from(out),
            name: name.to_owned(),
            id: id.to_owned(),
            icon: PathBuf::from(icon),
            machine: PathBuf::from(machine),
            fragment: fragment.map(PathBuf::from),
        }
    }
}

fn named_application(named: Option<OsString>) -> Result<PathBuf, String> {
    let path = named
        .map(PathBuf::from)
        .ok_or_else(|| "OSPREY_NATIVE_APP is not set".to_owned())?;
    require_file(&path, "application library named by OSPREY_NATIVE_APP")?;
    Ok(path)
}

fn require_file(path: &Path, description: &str) -> Result<(), String> {
    if path.is_file() {
        Ok(())
    } else {
        Err(format!("{description} is missing: {}", path.display()))
    }
}

fn build(
    config: &Config,
    executable: &Path,
    application: &Path,
    prefix: &str,
) -> Result<PathBuf, String> {
    require_file(&config.icon, "icon")?;
    let app = absolute(&config.out)?.join(format!("{}.app", config.name));
    let macos = prepare(&app)?;
    let name = executable
        .file_name()
        .ok_or_else(|| "the host executable has no file name".to_owned())?;
    copy_into(executable, &macos, name, "host executable")?;
    // A FerroUI C ABI kit ships `libferroui_capi.dylib` in `../lib/` beside `bin/`; copy it into
    // `Contents/MacOS/` so the bundled app resolves `@executable_path/libferroui_capi.dylib` anywhere.
    if let Some(capi) = executable
        .parent()
        .and_then(Path::parent)
        .map(|kit| kit.join("lib").join("libferroui_capi.dylib"))
        .filter(|path| path.is_file())
    {
        copy_into(&capi, &macos, OsStr::new("libferroui_capi.dylib"), "FerroUI C ABI library")?;
    }
    let launcher = macos.join(name);
    write_code(config, &app, &macos, &launcher, application, prefix)?;
    render_icons(config, &app)?;
    write_info(config, &app)?;
    register(&app);
    Ok(app)
}

fn absolute(path: &Path) -> Result<PathBuf, String> {
    std::path::absolute(path)
        .map_err(|problem| format!("could not make {} absolute: {problem}", path.display()))
}

fn prepare(app: &Path) -> Result<PathBuf, String> {
    remove_old(app)?;
    let contents = app.join("Contents");
    let (macos, resources) = (contents.join("MacOS"), contents.join("Resources"));
    for folder in [&macos, &resources] {
        std::fs::create_dir_all(folder)
            .map_err(|problem| format!("could not create {}: {problem}", folder.display()))?;
    }
    Ok(macos)
}

fn remove_old(app: &Path) -> Result<(), String> {
    let metadata = match std::fs::symlink_metadata(app) {
        Ok(metadata) => metadata,
        Err(problem) if problem.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(problem) => return Err(format!("could not inspect {}: {problem}", app.display())),
    };
    let kind = metadata.file_type();
    let result = if kind.is_dir() && !kind.is_symlink() {
        std::fs::remove_dir_all(app)
    } else {
        std::fs::remove_file(app)
    };
    result.map_err(|problem| format!("could not delete {}: {problem}", app.display()))
}

/// Copies `from` into `folder` as `name`, naming `what` when it cannot be read or written.
fn copy_into(from: &Path, folder: &Path, name: &OsStr, what: &str) -> Result<(), String> {
    let copied = folder.join(name);
    std::fs::copy(from, &copied).map(drop).map_err(|problem| {
        format!(
            "could not copy the {what} to {}: {problem}",
            copied.display()
        )
    })
}

fn write_code(
    config: &Config,
    app: &Path,
    macos: &Path,
    copied: &Path,
    application: &Path,
    prefix: &str,
) -> Result<(), String> {
    copy_into(
        application,
        macos,
        OsStr::new(APP_FILE),
        "application library",
    )?;
    let machine = copy_machine(&config.machine, app)?;
    write_launcher(app, copied, &machine, &config.name, prefix)
}

/// The machine file goes into Resources under its own name, which the launcher names.
fn copy_machine(machine: &Path, app: &Path) -> Result<OsString, String> {
    require_file(machine, "machine file")?;
    let name = machine
        .file_name()
        .ok_or_else(|| "the machine file has no file name".to_owned())?
        .to_owned();
    copy_into(
        machine,
        &app.join("Contents/Resources"),
        &name,
        "machine file",
    )?;
    Ok(name)
}

fn write_launcher(
    app: &Path,
    executable: &Path,
    machine: &OsStr,
    name: &str,
    prefix: &str,
) -> Result<(), String> {
    let variables = selected_env(std::env::vars_os(), prefix)?;
    let script = render_launcher(executable, machine, &variables)?;
    let launcher = app.join("Contents/MacOS").join(name);
    std::fs::write(&launcher, script)
        .map_err(|problem| format!("could not write {}: {problem}", launcher.display()))?;
    make_executable(&launcher)
}

fn selected_env(
    variables: impl IntoIterator<Item = (OsString, OsString)>,
    prefix: &str,
) -> Result<Vec<(String, String)>, String> {
    let mut selected = Vec::new();
    for (key, value) in variables {
        if !key.to_string_lossy().starts_with(prefix) {
            continue;
        }
        selected.push(selected_variable(key, value)?);
    }
    selected.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(selected)
}

fn selected_variable(key: OsString, value: OsString) -> Result<(String, String), String> {
    let key = key
        .into_string()
        .map_err(|_| "a selected environment variable name is not UTF-8".to_owned())?;
    if !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(format!("{key} is not a shell identifier"));
    }
    let value = value
        .into_string()
        .map_err(|_| format!("{key} is not UTF-8"))?;
    Ok((key, value))
}

/// The launcher finds the host beside itself and the machine in Resources, wherever the bundle is.
fn render_launcher(
    executable: &Path,
    machine: &OsStr,
    variables: &[(String, String)],
) -> Result<String, String> {
    let executable = executable
        .file_name()
        .and_then(OsStr::to_str)
        .ok_or_else(|| "the host executable's name is not UTF-8".to_owned())?;
    let machine = machine
        .to_str()
        .ok_or_else(|| "the machine file's name is not UTF-8".to_owned())?;
    let mut script = String::from(
        "#!/usr/bin/env bash\nset -euo pipefail\nhere=$(cd \"$(dirname \"$0\")\" && pwd)\n",
    );
    for (key, value) in variables {
        script.push_str(&format!("export {key}=\"{}\"\n", shell_quote(value)));
    }
    script.push_str(&exec_line(executable, machine));
    Ok(script)
}

fn exec_line(executable: &str, machine: &str) -> String {
    format!(
        "exec \"$here/{}\" \"$@\" --machine \"$here/../Resources/{}\"\n",
        shell_quote(executable),
        shell_quote(machine)
    )
}

fn shell_quote(value: &str) -> String {
    let mut quoted = String::with_capacity(value.len());
    for character in value.chars() {
        if matches!(character, '\\' | '"' | '$' | '`') {
            quoted.push('\\');
        }
        quoted.push(character);
    }
    quoted
}

#[cfg(unix)]
fn make_executable(launcher: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let permissions = std::fs::Permissions::from_mode(0o755);
    std::fs::set_permissions(launcher, permissions).map_err(|problem| {
        format!(
            "could not make {} executable: {problem}",
            launcher.display()
        )
    })
}

#[cfg(not(unix))]
fn make_executable(_launcher: &Path) -> Result<(), String> {
    Ok(())
}

fn temporary() -> Result<Temporary, String> {
    loop {
        let serial = NEXT_TEMPORARY.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("osprey-bundle-{}-{serial}", std::process::id()));
        match std::fs::create_dir(&path) {
            Ok(()) => return Ok(Temporary(path)),
            Err(problem) if problem.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(problem) => return Err(format!("could not create {}: {problem}", path.display())),
        }
    }
}

fn render_icons(config: &Config, app: &Path) -> Result<(), String> {
    let folder = temporary()?;
    let iconset = folder.path().join(format!("{}.iconset", config.name));
    std::fs::create_dir(&iconset)
        .map_err(|problem| format!("could not create {}: {problem}", iconset.display()))?;
    render_sizes(&config.icon, &iconset)?;
    let output = app
        .join("Contents/Resources")
        .join(format!("{}.icns", config.name));
    let mut command = Command::new("iconutil");
    command
        .arg("-c")
        .arg("icns")
        .arg(&iconset)
        .arg("-o")
        .arg(&output);
    command_output(&mut command, "iconutil")
}

fn render_sizes(icon: &Path, iconset: &Path) -> Result<(), String> {
    for size in [16_u32, 32, 128, 256, 512] {
        render_icon(icon, iconset, size, 1)?;
        render_icon(icon, iconset, size, 2)?;
    }
    Ok(())
}

fn render_icon(icon: &Path, iconset: &Path, size: u32, density: u32) -> Result<(), String> {
    let suffix = if density == 2 { "@2x" } else { "" };
    let output = iconset.join(format!("icon_{size}x{size}{suffix}.png"));
    let pixels = (size * density).to_string();
    let mut command = Command::new("sips");
    command
        .arg("-z")
        .arg(&pixels)
        .arg(&pixels)
        .arg(icon)
        .arg("--out")
        .arg(&output);
    command_output(&mut command, &format!("sips for {}", output.display()))
}

fn command_output(command: &mut Command, action: &str) -> Result<(), String> {
    let output = command
        .output()
        .map_err(|problem| format!("could not run {action}: {problem}"))?;
    if output.status.success() {
        return Ok(());
    }
    let detail = String::from_utf8_lossy(&output.stderr);
    let detail = detail.trim();
    if detail.is_empty() {
        Err(format!("{action} failed with {}", output.status))
    } else {
        Err(format!("{action} failed with {}: {detail}", output.status))
    }
}

fn write_info(config: &Config, app: &Path) -> Result<(), String> {
    let fragment = config.fragment.as_deref().map(read_fragment).transpose()?;
    let info = app.join("Contents/Info.plist");
    std::fs::write(
        &info,
        info_plist(&config.name, &config.id, fragment.as_deref()),
    )
    .map_err(|problem| format!("could not write {}: {problem}", info.display()))
}

fn read_fragment(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|problem| {
        format!(
            "could not read plist fragment {}: {problem}",
            path.display()
        )
    })
}

fn info_plist(name: &str, id: &str, fragment: Option<&str>) -> String {
    format!(
        plist_template!(),
        name = xml_escape(name),
        id = xml_escape(id),
        fragment = plist_fragment(fragment),
    )
}

fn plist_fragment(fragment: Option<&str>) -> String {
    match fragment {
        Some(text) if !text.is_empty() && !text.ends_with('\n') => format!("{text}\n"),
        Some(text) => text.to_owned(),
        None => String::new(),
    }
}

fn xml_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        escaped.push_str(match character {
            '&' => "&amp;",
            '<' => "&lt;",
            '>' => "&gt;",
            '"' => "&quot;",
            '\'' => "&apos;",
            _ => {
                escaped.push(character);
                continue;
            }
        });
    }
    escaped
}

fn register(app: &Path) {
    let _ = Command::new(LSREGISTER)
        .arg("-f")
        .arg(app)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
