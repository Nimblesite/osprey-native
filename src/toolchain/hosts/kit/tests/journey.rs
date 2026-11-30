//! One developer's whole journey with `osprey-native` ([NATIVE-KIT-CLI]), against kits built
//! here: listing, starting a project, building, running, serving a web build, fetching kits
//! over HTTP, and every refusal on the way. The compiler is a script that writes what it was
//! asked for, so the journey needs no Osprey toolchain.
#![cfg(unix)]

use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

const VERSION: &str = osprey_native::VERSION;

fn run(arguments: &[&str]) -> Result<String, String> {
    let arguments: Vec<String> = arguments.iter().map(|word| (*word).to_owned()).collect();
    let mut out = Vec::new();
    osprey_native::run(&arguments, &mut out)?;
    Ok(String::from_utf8(out).unwrap())
}

fn write(file: &Path, text: &str) {
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

/// A compiler that answers `--version` and writes `wasm` to the file after `-o`.
fn compiler(folder: &Path, version: &str) -> PathBuf {
    let file = folder.join(format!("osprey-{version}"));
    write(&file, &format!("#!/bin/sh\nif [ \"$1\" = --version ]; then echo 'osprey {version}'; echo 'commit 1'; exit 0; fi\nwhile [ \"$1\" != -o ]; do shift; done\nprintf wasm > \"$2\"\n"));
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    file
}

/// Packs `files` and a `kit.json` as `<dist>/osprey-host-<host>-<platform>.tar.gz`.
fn pack(dist: &Path, host: &str, platform: &str, manifest: &str, files: &[(&str, &str)]) {
    let stage = dist.join(format!("stage-{host}"));
    write(&stage.join("kit.json"), manifest);
    for (name, text) in files {
        write(&stage.join(name), text);
    }
    let archive = dist.join(format!("osprey-host-{host}-{platform}.tar.gz"));
    assert!(Command::new("tar").arg("-czf").arg(&archive).arg("-C").arg(&stage).arg(".").status().unwrap().success());
    std::fs::remove_dir_all(stage).unwrap();
}

/// Writes `kits.json` for the archives in `dist`, as `index.py` does.
fn index(dist: &Path, version: &str, kits: &[(&str, &str)]) {
    let entries: Vec<String> = kits
        .iter()
        .map(|(host, platform)| {
            let file = format!("osprey-host-{host}-{platform}.tar.gz");
            let digest = Sha256::digest(std::fs::read(dist.join(&file)).unwrap());
            let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
            format!(r#"{{"host":"{host}","platform":"{platform}","file":"{file}","sha256":"{hex}"}}"#)
        })
        .collect();
    write(&dist.join("kits.json"), &format!(r#"{{"version":"{version}","kits":[{}]}}"#, entries.join(",")));
}

fn manifest(host: &str, body: &str) -> String {
    format!(r#"{{"host":"{host}","version":"{VERSION}","osprey":"1.2.3",{body}}}"#)
}

const WEB: &str = r#""needs":{"sh":"runs the steps","no-such-tool-anywhere":"proves doctor names what is missing"},
"steps":[["%osprey%","%project%","--compile","-o","%build%/app.wasm"],
["@fill","%kit%/host.js","%build%/site/host.js","__WASM__","base64:%build%/app.wasm"],
["@fill","%kit%/index.html","%build%/site/index.html","__TITLE__","text:%name% <&\">"],
["@copy","%kit%/host.css","%build%/site/sub/host.css"]],
"launch":["@serve","%build%/site"]"#;

const TOOL: &str = r#""steps":[["sh","-c","printf '%s' \"$OSPREY_DEMO\" > \"$0/env\"","%build%"]],
"launch":["sh","-c","printf '%s|' \"$@\" > \"$0/ran\"","%build%","%name%"],
"env":{"OSPREY_DEMO":"%kit%"}"#;

fn kits(dist: &Path) {
    pack(dist, "web", "any", &manifest("web", WEB), &[("host.js", "app('__WASM__')"), ("index.html", "<title>__TITLE__</title>"), ("host.css", "body{}")]);
    pack(dist, "tool", &osprey_native_platform(), &manifest("tool", TOOL), &[]);
    pack(dist, "mirror", std::env::consts::OS, &manifest("mirror", r#""launch":["@serve","%project%"]"#), &[]);
    pack(dist, "elsewhere", "plan9-x64", &manifest("elsewhere", r#""launch":[]"#), &[]);
    pack(dist, "odd", "any", &manifest("odd", r#""steps":[["@teleport"]],"launch":[]"#), &[]);
    pack(dist, "empty", "any", &manifest("empty", r#""steps":[[]],"launch":[]"#), &[]);
    pack(dist, "liar", "any", &manifest("truthful", r#""launch":[]"#), &[]);
    pack(dist, "failing", "any", &manifest("failing", r#""steps":[["sh","-c","exit 3"]],"launch":[]"#), &[]);
    pack(dist, "packages", "any", &manifest("packages", r#""launch":[]"#), &[("packages/native/src/ui.ospml", "namespace ui"), ("packages/json/src/doc.ospml", "namespace json")]);
    index(dist, VERSION, &[("web", "any"), ("tool", &osprey_native_platform()), ("mirror", std::env::consts::OS), ("elsewhere", "plan9-x64"), ("odd", "any"), ("empty", "any"), ("liar", "any"), ("failing", "any"), ("packages", "any")]);
}

fn osprey_native_platform() -> String {
    let machine = if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" };
    format!("{}-{machine}", std::env::consts::OS)
}

/// What the server answers to one raw request.
fn ask(address: &str, request: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut answer = String::new();
    let _ = stream.read_to_string(&mut answer).unwrap();
    answer
}

#[derive(Clone, Default)]
struct Shared(Arc<Mutex<Vec<u8>>>);

impl Write for Shared {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Starts `run --host <host> -- --port 0` on its own thread and answers the address it serves.
fn served(host: &str) -> String {
    let (out, host) = (Shared::default(), host.to_owned());
    let mut writer = out.clone();
    let _ = std::thread::spawn(move || {
        let stopped = osprey_native::run(&["run".to_owned(), "--host".to_owned(), host, "--".to_owned(), "--port".to_owned(), "0".to_owned()], &mut writer);
        writeln!(writer, "stopped: {stopped:?}").unwrap();
    });
    for _ in 0..500 {
        let text = String::from_utf8(out.0.lock().unwrap().clone()).unwrap();
        assert!(!text.contains("stopped: "), "{text}");
        if let Some(address) = text.split("http://").nth(1).and_then(|rest| rest.split('/').next()) {
            return address.to_owned();
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("the server never said where it listens");
}

#[test]
#[allow(clippy::too_many_lines)]
fn a_developer_starts_builds_runs_and_serves_a_project_from_kits_alone() {
    let root = std::env::temp_dir().join(format!("osprey-native-journey-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (dist, home, work) = (root.join("dist"), root.join("home"), root.join("work"));
    std::fs::create_dir_all(&work).unwrap();
    kits(&dist);
    std::env::set_var("OSPREY_NATIVE_HOME", &home);
    std::env::set_var("OSPREY_NATIVE_KITS", &dist);
    std::env::set_var("OSPREY_BIN", compiler(&root, "1.2.3"));
    std::env::set_current_dir(&work).unwrap();

    // The command says its version, and anything it does not know gets the usage.
    assert_eq!(run(&["--version"]).unwrap(), format!("osprey-native {VERSION}\n"));
    for unknown in [&[][..], &["fly"], &["new"], &["hosts", "add"], &["build", "extra"]] {
        assert!(run(unknown).unwrap_err().starts_with("usage:"), "{unknown:?}");
    }
    assert_eq!(run(&["run", "--host"]).unwrap_err(), "--host needs a value");

    // Only this machine's hosts are listed; the packages kit and another platform's are not.
    let listed = run(&["hosts"]).unwrap();
    assert_eq!(listed, run(&["hosts", "list"]).unwrap());
    for host in ["web", "tool", "mirror", "odd"] {
        assert!(listed.contains(&format!("{host:<10} not installed")), "{listed}");
    }
    assert!(!listed.contains("packages") && !listed.contains("elsewhere"), "{listed}");
    let missing = run(&["hosts", "add", "elsewhere"]).unwrap_err();
    assert!(missing.starts_with("there is no elsewhere host kit for ") && missing.contains("web"), "{missing}");
    assert_eq!(run(&["hosts", "remove", "web"]).unwrap_err(), "no web host kit is installed");
    assert_eq!(run(&["hosts", "remove", "../home"]).unwrap_err(), "no ../home host kit is installed");

    // A bad name or a taken folder writes nothing.
    for bad in ["9lives", "has space", "", "a/b"] {
        assert!(run(&["new", bad]).unwrap_err().contains("starts with a letter"), "{bad}");
    }
    std::fs::create_dir(work.join("taken")).unwrap();
    assert!(run(&["new", "taken"]).unwrap_err().ends_with("taken already exists"));

    // A new project holds the starter application, its package sources and its host's kit.
    let created = run(&["new", "hello", "--host", "tool"]).unwrap();
    assert!(created.contains("Fetching the packages host kit") && created.contains("Fetching the tool host kit"), "{created}");
    assert!(created.ends_with("Created hello. Next:\n  cd hello\n  osprey-native run\n"), "{created}");
    let project = work.join("hello");
    let toml = std::fs::read_to_string(project.join("osprey.toml")).unwrap();
    assert!(toml.contains("name = \"hello\"") && toml.contains("hosts = [\"tool\"]"), "{toml}");
    assert!(std::fs::read_to_string(project.join("main.ospml")).unwrap().contains("import probe::App"));
    assert!(std::fs::read_to_string(project.join("src/probe.ospml")).unwrap().contains("module App"));
    assert_eq!(std::fs::read_to_string(project.join(".osprey/native/native/src/ui.ospml")).unwrap(), "namespace ui");
    assert_eq!(std::fs::read_to_string(project.join(".osprey/native/version")).unwrap(), VERSION);
    assert!(std::fs::read_to_string(project.join(".gitignore")).unwrap().contains(".osprey/"));
    assert!(run(&["hosts"]).unwrap().contains("tool       installed"));

    // Building follows the kit's steps with its environment; the host comes from the manifest.
    std::env::set_current_dir(&project).unwrap();
    let built = run(&["build"]).unwrap();
    assert!(built.starts_with("Built for tool: ") && !built.contains("Fetching"), "{built}");
    let output = project.join("build/native/tool");
    let kit = home.join("tool").join(VERSION);
    assert_eq!(std::fs::read_to_string(output.join("env")).unwrap(), kit.to_string_lossy());

    // Running starts the host with the application's own arguments after the kit's.
    assert!(run(&["run", "--", "one", "--two"]).unwrap().starts_with("Built for tool: "));
    assert_eq!(std::fs::read_to_string(output.join("ran")).unwrap(), "hello|one|--two|");

    // Deleted package sources come back on the next build; a stale stamp is replaced.
    std::fs::remove_dir_all(project.join(".osprey")).unwrap();
    assert!(run(&["build"]).unwrap().starts_with("Built for tool: "));
    write(&project.join(".osprey/native/version"), "older");
    write(&project.join(".osprey/native/stale.ospml"), "gone");
    assert!(run(&["build"]).unwrap().starts_with("Built for tool: "));
    assert!(!project.join(".osprey/native/stale.ospml").exists());
    assert_eq!(std::fs::read_to_string(project.join(".osprey/native/version")).unwrap(), VERSION);

    // The web kit's own steps fill its tokens and copy its files.
    let web = run(&["build", "--host", "web"]).unwrap();
    assert!(web.contains("Fetching the web host kit"), "{web}");
    let site = project.join("build/native/web/site");
    assert_eq!(std::fs::read_to_string(site.join("host.js")).unwrap(), "app('d2FzbQ==')");
    assert_eq!(std::fs::read_to_string(site.join("index.html")).unwrap(), "<title>hello &lt;&amp;&quot;></title>");
    assert_eq!(std::fs::read_to_string(site.join("sub/host.css")).unwrap(), "body{}");

    // Doctor names the compiler and, for each installed host, what this machine lacks.
    let doctor = run(&["doctor"]).unwrap();
    assert!(doctor.starts_with("osprey     1.2.3\n"), "{doctor}");
    assert!(doctor.contains("tool       ready\n"), "{doctor}");
    assert!(doctor.contains("web        needs no-such-tool-anywhere: proves doctor names what is missing\n"), "{doctor}");
    assert!(doctor.contains("mirror     not installed (osprey-native hosts add mirror)\n"), "{doctor}");

    // The web host is served on this machine only: files, the index, and refusals.
    let address = served("web");
    let page = ask(&address, "GET / HTTP/1.1\r\n\r\n");
    assert!(page.starts_with("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\n") && page.ends_with("<title>hello &lt;&amp;&quot;></title>"), "{page}");
    let script = ask(&address, "GET /host.js?v=1 HTTP/1.1\r\n\r\n");
    assert!(script.contains("Content-Type: text/javascript; charset=utf-8") && script.ends_with("app('d2FzbQ==')"), "{script}");
    assert!(ask(&address, "GET /sub/host.css HTTP/1.1\r\n\r\n").contains("Content-Type: text/css; charset=utf-8"));
    for refused in ["/missing.png", "/../../kit.json", "/sub", "//etc/passwd"] {
        assert!(ask(&address, &format!("GET {refused} HTTP/1.1\r\n\r\n")).starts_with("HTTP/1.1 404 Not Found"), "{refused}");
    }
    assert!(ask(&address, "POST / HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 405 Method Not Allowed"));
    assert!(ask(&address, "\r\n").starts_with("HTTP/1.1 405"));
    assert_eq!(run(&["run", "--host", "web", "--", "--port", "high"]).unwrap_err(), "--port high: invalid digit found in string");
    assert_eq!(run(&["run", "--host", "web", "--", "--loud"]).unwrap_err(), "the web host takes only --port <port>");
    let taken = address.rsplit(':').next().unwrap();
    assert!(run(&["run", "--host", "web", "--", "--port", taken]).unwrap_err().starts_with(&format!("cannot listen on 127.0.0.1:{taken}: ")));

    // Kits are fetched over HTTP the same way: the mirror host serves the release folder.
    let kinds = [("a.json", "application/json"), ("a.wasm", "application/wasm"), ("a.png", "image/png"), ("a.svg", "image/svg+xml"), ("a.bin", "application/octet-stream")];
    for (name, _) in kinds {
        write(&dist.join(name), "x");
    }
    write(&dist.join("osprey.toml"), "[project]\nname = \"release\"\n");
    std::env::set_current_dir(&dist).unwrap();
    let mirror = served("mirror");
    for (name, kind) in kinds {
        assert!(ask(&mirror, &format!("GET /{name} HTTP/1.1\r\n\r\n")).contains(&format!("Content-Type: {kind}\r\n")), "{name}");
    }
    std::env::set_current_dir(&project).unwrap();
    std::env::set_var("OSPREY_NATIVE_KITS", format!("http://{mirror}/"));
    assert_eq!(run(&["hosts", "remove", "web"]).unwrap(), "Removed the web host kit\n");
    assert!(run(&["hosts", "add", "web"]).unwrap().contains("Fetching the web host kit"));
    assert!(home.join("web").join(VERSION).join("host.js").is_file());
    std::env::set_var("OSPREY_NATIVE_KITS", format!("http://{mirror}/nowhere"));
    assert!(run(&["hosts"]).unwrap_err().starts_with("downloading http://"));
    std::env::set_var("OSPREY_NATIVE_KITS", &dist);

    // A kit this command cannot follow, or one that is not what it says, is refused by name.
    assert_eq!(run(&["build", "--host", "odd"]).unwrap_err(), "this osprey-native does not know the kit step @teleport");
    assert_eq!(run(&["build", "--host", "empty"]).unwrap_err(), "a kit step names no program");
    assert!(run(&["build", "--host", "failing"]).unwrap_err().starts_with("sh -c exit 3 failed"));
    assert!(run(&["build", "--host", "liar"]).unwrap_err().contains("holds the truthful kit"));

    // A kit is pinned to its compiler release: another compiler is named before anything is built.
    std::env::set_var("OSPREY_BIN", compiler(&root, "2.0.0"));
    assert_eq!(run(&["build"]).unwrap_err(), format!("the tool host kit {VERSION} is built for osprey 1.2.3, but this is osprey 2.0.0; install osprey 1.2.3 or the osprey-native release that matches 2.0.0"));
    std::env::set_var("OSPREY_BIN", root.join("no-compiler"));
    assert!(run(&["build"]).unwrap_err().contains("did not start"));
    assert!(run(&["doctor"]).unwrap().starts_with("osprey     missing: "));
    let silent = root.join("silent");
    write(&silent, "#!/bin/sh\necho hello\n");
    std::fs::set_permissions(&silent, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::env::set_var("OSPREY_BIN", &silent);
    assert!(run(&["build"]).unwrap_err().contains("answered \"hello\", not a version"));
    std::env::set_var("OSPREY_BIN", compiler(&root, "1.2.3"));

    // A folder that is no project, and a project whose manifest names no host, are both handled.
    std::env::set_current_dir(&work).unwrap();
    assert!(run(&["build"]).unwrap_err().contains("is not an Osprey project"));
    assert!(run(&["build", "--host", "tool"]).unwrap_err().contains("is not an Osprey project"));
    write(&work.join("plain/osprey.toml"), "[project]\nname = \"plain\"\n\n[native]\nhosts = []\n\n[other]\n");
    std::env::set_current_dir(work.join("plain")).unwrap();
    let default = run(&["build"]).unwrap_err();
    assert!(default.starts_with("there is no ferroui host kit") || default.starts_with("there is no winui host kit"), "{default}");
    assert!(!work.join("plain/.osprey").exists(), "a project that does not name the package folder gets none");

    // A tampered archive is never unpacked, and a release of another version is refused whole.
    std::env::set_current_dir(&project).unwrap();
    assert_eq!(run(&["hosts", "remove", "tool"]).unwrap(), "Removed the tool host kit\n");
    let archive = dist.join(format!("osprey-host-tool-{}.tar.gz", osprey_native_platform()));
    std::fs::write(&archive, "tampered").unwrap();
    let refused = run(&["build"]).unwrap_err();
    assert!(refused.contains("has SHA-256") && refused.ends_with("nothing was installed"), "{refused}");
    assert!(!home.join("tool").join(VERSION).exists() && !home.join("downloads").join(archive.file_name().unwrap()).exists());
    index(&dist, VERSION, &[("tool", &osprey_native_platform())]);
    assert!(run(&["hosts", "add", "tool"]).unwrap_err().starts_with("unpacking "));
    index(&dist, "9.9.9", &[]);
    assert_eq!(run(&["hosts"]).unwrap_err(), format!("the kits at {} are version 9.9.9, but this is osprey-native {VERSION}", dist.display()));
    write(&dist.join("kits.json"), "not json");
    assert!(run(&["doctor"]).unwrap_err().starts_with("kits.json is malformed: "));
    std::fs::remove_file(dist.join("kits.json")).unwrap();
    assert!(run(&["hosts"]).unwrap_err().starts_with("cannot read "));
    write(&home.join("web").join(VERSION).join("kit.json"), "{");
    assert!(run(&["build", "--host", "web"]).unwrap_err().contains("kit.json is malformed"));

    std::env::set_current_dir(std::env::temp_dir()).unwrap();
    std::fs::remove_dir_all(&root).unwrap();
}
