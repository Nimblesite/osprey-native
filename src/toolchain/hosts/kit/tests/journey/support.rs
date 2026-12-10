//! What the journey is built from: a scripted compiler, kits packed here and a raw HTTP client.

use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

pub(crate) const VERSION: &str = osprey_native::VERSION;

pub(crate) fn run(arguments: &[&str]) -> Result<String, String> {
    let arguments: Vec<String> = arguments.iter().map(|word| (*word).to_owned()).collect();
    let mut out = Vec::new();
    osprey_native::run(&arguments, &mut out)?;
    Ok(String::from_utf8(out).unwrap())
}

pub(crate) fn write(file: impl AsRef<Path>, text: &str) {
    let file = file.as_ref();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

/// A compiler that answers `--version` and writes `wasm` to the file after `-o`.
pub(crate) fn compiler(folder: &Path, version: &str) -> PathBuf {
    let file = folder.join(format!("osprey-{version}"));
    write(&file, &format!("#!/bin/sh\nif [ \"$1\" = --version ]; then echo 'osprey {version}'; echo 'commit 1'; exit 0; fi\nwhile [ \"$1\" != -o ]; do shift; done\nprintf wasm > \"$2\"\n"));
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    file
}

/// A package client ([NATIVE-DISTRIBUTION]) that records each call in `<folder>/osprey-pkg.log`
/// and the manifest it locks last in `<folder>/locked.toml`, derives `.osprey/build` on `build`, and fails with exit 4 when `OSPREY_PKG_FAIL` names its command.
pub(crate) fn package_client(folder: &Path) -> PathBuf {
    let file = folder.join("osprey-pkg");
    let log = folder.join("osprey-pkg.log");
    write(&file, &format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nif [ \"$1\" = \"${{OSPREY_PKG_FAIL:-}}\" ]; then echo \"$1.refused\" >&2; exit 4; fi\nif [ \"$1\" = lock ]; then cp \"$3/osprey.toml\" '{}'; fi\nif [ \"$1\" = build ]; then mkdir -p \"$5/.osprey/build\" && printf '[project]\\nname = \"x\"\\nsource_roots = [\"../../host\", \"../../src\"]\\nentry = \"../../host/entry.ospml\"\\n' > \"$5/.osprey/build/osprey.toml\"; fi\n", log.display(), folder.join("locked.toml").display()));
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    file
}

/// Packs `files` and a `kit.json` as `<dist>/osprey-host-<host>-<platform>.tar.gz`.
pub(crate) fn pack(
    dist: &Path,
    host: &str,
    platform: &str,
    manifest: &str,
    files: &[(&str, &str)],
) {
    let stage = dist.join(format!("stage-{host}"));
    write(stage.join("kit.json"), manifest);
    for (name, text) in files {
        write(stage.join(name), text);
    }
    let archive = dist.join(format!("osprey-host-{host}-{platform}.tar.gz"));
    assert!(Command::new("tar")
        .arg("-czf")
        .arg(&archive)
        .arg("-C")
        .arg(&stage)
        .arg(".")
        .status()
        .unwrap()
        .success());
    std::fs::remove_dir_all(stage).unwrap();
}

/// Writes `kits.json` for the archives in `dist`, as `index.py` does, each built for osprey 1.2.3.
pub(crate) fn index(dist: &Path, version: &str, kits: &[(&str, &str)]) {
    index_built_for(dist, version, kits, "1.2.3");
}

/// Writes `kits.json` for the archives in `dist`, each kit built for the osprey release `osprey`.
pub(crate) fn index_built_for(dist: &Path, version: &str, kits: &[(&str, &str)], osprey: &str) {
    let entries: Vec<String> = kits
        .iter()
        .map(|(host, platform)| {
            let file = format!("osprey-host-{host}-{platform}.tar.gz");
            let digest = Sha256::digest(std::fs::read(dist.join(&file)).unwrap());
            let hex = digest
                .iter()
                .fold(String::new(), |hex, byte| format!("{hex}{byte:02x}"));
            format!(
                r#"{{"host":"{host}","platform":"{platform}","file":"{file}","sha256":"{hex}","osprey":"{osprey}"}}"#
            )
        })
        .collect();
    write(
        dist.join("kits.json"),
        &format!(
            r#"{{"version":"{version}","kits":[{}]}}"#,
            entries.join(",")
        ),
    );
}

pub(crate) fn manifest(host: &str, body: &str) -> String {
    format!(r#"{{"host":"{host}","version":"{VERSION}","osprey":"1.2.3",{body}}}"#)
}

pub(crate) const WEB: &str = r#""needs":{"sh":"runs the steps","no-such-tool-anywhere":"proves doctor names what is missing"},
"steps":[["%osprey%","%project%","--compile","-o","%build%/app.wasm"],
["@fill","%kit%/host.js","%build%/site/host.js","__WASM__","base64:%build%/app.wasm"],
["@fill","%kit%/index.html","%build%/site/index.html","__TITLE__","text:%name% <&\">"],
["@copy","%kit%/host.css","%build%/site/sub/host.css"],
["@fill","%kit%/host.css","%build%/site/host.css","__FACES__","fonts:%project%/assets/fonts"]],
"launch":["@serve","%build%/site"]"#;

pub(crate) const TOOL: &str = r#""steps":[["sh","-c","printf '%s' \"$OSPREY_DEMO\" > \"$0/env\"","%build%"],["sh","-c","printf '%s' \"$1\" > \"$0/derived\"","%build%","%derived%"]],
"launch":["sh","-c","printf '%s|' \"$@\" > \"$0/ran\"","%build%","%name%"],
"env":{"OSPREY_DEMO":"%kit%"}"#;

/// A kit's files: each name and its text.
type Files = &'static [(&'static str, &'static str)];

const FILL: Files = &[("host.js", "app('__WASM__')")];
const PAGE: Files = &[
    ("host.js", "app('__WASM__')"),
    ("index.html", "<title>__TITLE__</title>"),
    ("host.css", "__FACES__body{}"),
];

/// Every kit of the journey's release: its host, the manifest's name for it, body and files.
const KITS: &[(&str, &str, &str, Files)] = &[
    ("web", "web", WEB, PAGE),
    ("odd", "odd", r#""steps":[["@teleport"]],"launch":[]"#, &[]),
    ("empty", "empty", r#""steps":[[]],"launch":[]"#, &[]),
    ("liar", "truthful", r#""launch":[]"#, &[]),
    (
        "failing",
        "failing",
        r#""steps":[["sh","-c","exit 3"]],"launch":[]"#,
        &[],
    ),
    (
        "badfill",
        "badfill",
        r#""steps":[["@fill","%kit%/host.js","%build%/x","__ABSENT__","text:x"]],"launch":[]"#,
        FILL,
    ),
    (
        "badspec",
        "badspec",
        r#""steps":[["@fill","%kit%/host.js","%build%/x","__WASM__","hex:1"]],"launch":[]"#,
        FILL,
    ),
    (
        "capi",
        "capi",
        r#""steps":[["sh","-c","printf '[project]\\nname = \"x\"\\nsource_roots = [\"../../host\", \"../../src\", \"../../.osprey/packages/@osprey/ferroui/1/src\", \"../../.osprey/packages/@osprey/ferroui-native/2/src\"]\\nentry = \"../../host/entry.ospml\"\\n' > \"$0/osprey.toml\"","%derived%"],["@capi","%derived%"]],"launch":[]"#,
        &[],
    ),
    (
        "capifile",
        "capifile",
        r#""steps":[["sh","-c","printf '[project]\\nsource_roots = [\"../../entry.ospml\", \"../../main.ospml\", \"../../src\", \"../../.osprey/packages/@osprey/ferroui/1/src\", \"../../.osprey/packages/@osprey/ferroui-native/2/src\"]\\nentry = \"../../entry.ospml\"\\n' > \"$0/osprey.toml\"","%derived%"],["@capi","%derived%"]],"launch":[]"#,
        &[],
    ),
    (
        "capiless",
        "capiless",
        r#""steps":[["sh","-c","echo 'entry = \"loose.ospml\"' > \"$0/osprey.toml\"","%derived%"],["@capi","%derived%"]],"launch":[]"#,
        &[],
    ),
    (
        "capiroot",
        "capiroot",
        r#""steps":[["@capi","/"]],"launch":[]"#,
        &[],
    ),
    (
        "capinoentry",
        "capinoentry",
        r#""steps":[["sh","-c","printf '[project]\\nname = \"x\"\\n' > \"$0/osprey.toml\"","%derived%"],["@capi","%derived%"]],"launch":[]"#,
        &[],
    ),
    (
        "capinoroot",
        "capinoroot",
        r#""steps":[["sh","-c","printf 'entry = \"../../host/entry.ospml\"\\nsource_roots = [\"../../src\"]\\n' > \"$0/osprey.toml\"","%derived%"],["@capi","%derived%"]],"launch":[]"#,
        &[],
    ),
    (
        "capinopkg",
        "capinopkg",
        r#""steps":[["@capi","%derived%"]],"launch":[]"#,
        &[],
    ),
    (
        "ghost",
        "ghost",
        r#""steps":[["no-such-program-anywhere"]],"launch":[]"#,
        &[],
    ),
];

/// Packs the release: kits for any platform, this platform, this system and another machine.
pub(crate) fn kits(dist: &Path) {
    let here = osprey_native_platform();
    let mut listed: Vec<(&str, &str)> = vec![
        ("tool", &here),
        ("mirror", std::env::consts::OS),
        ("elsewhere", "plan9-x64"),
    ];
    pack(dist, "tool", &here, &manifest("tool", TOOL), &[]);
    pack(
        dist,
        "mirror",
        std::env::consts::OS,
        &manifest("mirror", r#""launch":["@serve","%project%"]"#),
        &[],
    );
    pack(
        dist,
        "elsewhere",
        "plan9-x64",
        &manifest("elsewhere", r#""launch":[]"#),
        &[],
    );
    for (host, named, body, files) in KITS {
        pack(dist, host, "any", &manifest(named, body), files);
        listed.push((host, "any"));
    }
    index(dist, VERSION, &listed);
}

pub(crate) fn osprey_native_platform() -> String {
    let machine = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x64"
    };
    format!("{}-{machine}", std::env::consts::OS)
}

/// What the server answers to one raw request line, sent with its own address as `Host`.
pub(crate) fn ask(address: &str, request: &str) -> String {
    let line = request.trim_end_matches("\r\n");
    raw(address, &format!("{line}\r\nHost: {address}\r\n\r\n"))
}

/// What the server answers to exactly `request`.
pub(crate) fn raw(address: &str, request: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    let mut answer = String::new();
    let _ = stream.read_to_string(&mut answer).unwrap();
    answer
}

/// The folders one journey works in.
pub(crate) struct Journey {
    pub(crate) root: PathBuf,
    pub(crate) dist: PathBuf,
    pub(crate) home: PathBuf,
    pub(crate) work: PathBuf,
    pub(crate) project: PathBuf,
}

#[derive(Clone, Default)]
pub(crate) struct Shared(Arc<Mutex<Vec<u8>>>);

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
pub(crate) fn served(host: &str) -> String {
    let (out, host) = (Shared::default(), host.to_owned());
    let mut writer = out.clone();
    let _ = std::thread::spawn(move || {
        let stopped = osprey_native::run(
            &[
                "run".to_owned(),
                "--host".to_owned(),
                host,
                "--".to_owned(),
                "--port".to_owned(),
                "0".to_owned(),
            ],
            &mut writer,
        );
        writeln!(writer, "stopped: {stopped:?}").unwrap();
    });
    for _ in 0..500 {
        let text = String::from_utf8(out.0.lock().unwrap().clone()).unwrap();
        assert!(!text.contains("stopped: "), "{text}");
        if let Some(address) = text
            .split("http://")
            .nth(1)
            .and_then(|rest| rest.split('/').next())
        {
            return address.to_owned();
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("the server never said where it listens");
}
