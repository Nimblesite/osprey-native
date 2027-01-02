//! The journey on one machine: starting, building, running and serving a project.

use crate::support::*;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// The text of `file` under `folder` holds `text`.
fn holds(folder: &Path, file: &str, text: &str) {
    let read = std::fs::read_to_string(folder.join(file)).unwrap();
    assert!(read.contains(text), "{file} does not hold {text:?}: {read}");
}

pub(crate) fn basics(journey: &Journey) {
    let Journey {
        root,
        dist,
        home,
        work,
        project,
    } = journey;
    let _ = (root, dist, home, work, project);
    // The command says its version, and anything it does not know gets the usage.
    assert_eq!(
        run(&["--version"]).unwrap(),
        format!("osprey-native {VERSION}\n")
    );
    for unknown in [
        &[][..],
        &["fly"],
        &["new"],
        &["hosts", "add"],
        &["build", "extra"],
    ] {
        assert!(
            run(unknown).unwrap_err().starts_with("usage:"),
            "{unknown:?}"
        );
    }
    assert_eq!(run(&["run", "--host"]).unwrap_err(), "--host needs a value");

    // Only this machine's hosts are listed; another platform's are not.
    let listed = run(&["hosts"]).unwrap();
    assert_eq!(listed, run(&["hosts", "list"]).unwrap());
    for host in ["web", "tool", "mirror", "odd"] {
        assert!(
            listed.contains(&format!("{host:<10} not installed")),
            "{listed}"
        );
    }
    assert!(!listed.contains("elsewhere"), "{listed}");
    let missing = run(&["hosts", "add", "elsewhere"]).unwrap_err();
    assert!(
        missing.starts_with("there is no elsewhere host kit for ") && missing.contains("web"),
        "{missing}"
    );
    assert_eq!(
        run(&["hosts", "remove", "web"]).unwrap_err(),
        "no web host kit is installed"
    );
    assert_eq!(
        run(&["hosts", "remove", "../home"]).unwrap_err(),
        "no ../home host kit is installed"
    );

    // A bad name or a taken folder writes nothing.
    for bad in ["9lives", "has space", "", "a/b"] {
        assert!(
            run(&["new", bad])
                .unwrap_err()
                .contains("starts with a letter"),
            "{bad}"
        );
    }
    std::fs::create_dir(work.join("taken")).unwrap();
    assert!(run(&["new", "taken"])
        .unwrap_err()
        .ends_with("taken already exists"));

    // `--host none` scaffolds the project and its host entry with neither osprey-pkg nor a kit
    // nor a compiler check ([NATIVE-KIT-TEMPLATE]).
    let saved_pkg = std::env::var_os("OSPREY_PKG");
    let saved_bin = std::env::var_os("OSPREY_BIN");
    let saved_kits = std::env::var_os("OSPREY_NATIVE_KITS");
    std::env::set_var("OSPREY_PKG", root.join("missing-osprey-pkg"));
    std::env::set_var("OSPREY_BIN", root.join("missing-osprey"));
    std::env::set_var("OSPREY_NATIVE_KITS", root.join("missing-kits"));
    let scaffolded = run(&["new", "scaffold", "--host", "none"]);
    for (key, value) in [
        ("OSPREY_PKG", saved_pkg),
        ("OSPREY_BIN", saved_bin),
        ("OSPREY_NATIVE_KITS", saved_kits),
    ] {
        match value {
            Some(v) => std::env::set_var(key, v),
            None => std::env::remove_var(key),
        }
    }
    let scaffolded = scaffolded.unwrap();
    assert!(
        !scaffolded.contains("Fetching") && scaffolded.contains("Created scaffold."),
        "{scaffolded}"
    );
    let scaffold = work.join("scaffold");
    assert_eq!(
        std::fs::read_to_string(scaffold.join("native.toml")).unwrap(),
        "# The hosts this application ships to; the first is the one `osprey-native run` opens.\n[native]\nhosts = []\n"
    );
    assert!(std::fs::read_to_string(scaffold.join("osprey.toml"))
        .unwrap()
        .contains("name = \"scaffold\""));
    holds(&scaffold, "host/entry.ospml", "Surfaces::idle");
    holds(&scaffold, "host/slices.ospml", "extern native_slice");
    assert!(scaffold.join("src/main.ospml").is_file());
    assert!(scaffold.join("src/probe.ospml").is_file());
    assert!(scaffold.join(".gitignore").is_file());
    assert!(!home.join("none").exists());
    std::fs::remove_dir_all(&scaffold).unwrap();
}

pub(crate) fn starting(journey: &Journey) {
    let Journey {
        root,
        dist,
        home,
        work,
        project,
    } = journey;
    let _ = (root, dist, home, work, project);
    let log = refused_lock(root, project);
    // A new project holds the starter application, the host's entry and its host's kit, and
    // locks the packages the registry serves; no packages arrive in a kit.
    let created = run(&["new", "hello", "--host", "tool"]).unwrap();
    assert!(
        !created.contains("packages") && created.contains("Fetching the tool host kit"),
        "{created}"
    );
    // The command names the project by the folder it was run in, links resolved.
    let real = project.canonicalize().unwrap();
    let shown = real.display();
    assert_eq!(
        std::fs::read_to_string(&log).unwrap(),
        format!("lock --project {shown}\n")
    );
    assert!(
        created.ends_with("Created hello. Next:\n  cd hello\n  osprey-native run\n"),
        "{created}"
    );
    let toml = std::fs::read_to_string(project.join("osprey.toml")).unwrap();
    assert!(
        toml.contains("name = \"hello\"")
            && !toml.contains("[native]")
            && toml.contains("source_roots = [\"host\", \"src\"]")
            && toml.contains("entry = \"host/entry.ospml\"")
            && !toml.contains(".osprey"),
        "{toml}"
    );
    assert_eq!(
        std::fs::read_to_string(project.join("native.toml")).unwrap(),
        "# The hosts this application ships to; the first is the one `osprey-native run` opens.\n[native]\nhosts = [\"tool\"]\n"
    );
    // The oldest registry release of each that the released compiler still builds.
    for (package, epoch, oldest) in [("native", 2, 1), ("graphics", 1, 4), ("json", 1, 1)] {
        assert!(
            toml.contains(&format!(
                "\"@osprey/{package}\" = {{ epoch = {epoch}, min_release = {oldest} }}"
            )),
            "{toml}"
        );
    }
    holds(project, "host/entry.ospml", "Surfaces::idle");
    holds(project, "host/slices.ospml", "extern native_slice");
    holds(project, "src/main.ospml", "import probe::App");
    holds(project, "src/probe.ospml", "module App");
    holds(project, ".gitignore", ".osprey/");
    assert!(run(&["hosts"]).unwrap().contains("tool       installed"));

    // Building follows the kit's steps with its environment; the host comes from the manifest.
    std::env::set_current_dir(project).unwrap();
    let built = run(&["build"]).unwrap();
    assert!(
        built.starts_with("Built for tool: ") && !built.contains("Fetching"),
        "{built}"
    );
    let output = project.join("build/native/tool");
    let kit = home.join("tool").join(VERSION);
    assert_eq!(
        std::fs::read_to_string(output.join("env")).unwrap(),
        kit.to_string_lossy()
    );
    // Each build fetches the locked packages, then compiles the project osprey-pkg derives.
    let osprey = std::env::var("OSPREY_BIN").unwrap();
    let derived = real.join(".osprey/build");
    assert_eq!(
        std::fs::read_to_string(output.join("derived")).unwrap(),
        derived.to_string_lossy()
    );
    assert_eq!(
        std::fs::read_to_string(&log).unwrap(),
        format!("lock --project {shown}\nfetch --project {shown}\nbuild --compiler {osprey} --project {shown} -- --check --quiet\n")
    );

    // Running starts the host with the application's own arguments after the kit's.
    assert!(run(&["run", "--", "one", "--two"])
        .unwrap()
        .starts_with("Built for tool: "));
    assert_eq!(
        std::fs::read_to_string(output.join("ran")).unwrap(),
        "hello|one|--two|"
    );

    failing_client(&output);
}

/// `new` refuses a project whose packages cannot be locked and leaves no folder; answers the log.
fn refused_lock(root: &Path, project: &Path) -> PathBuf {
    // A project whose packages cannot be locked is not left half made ([NATIVE-DISTRIBUTION]).
    let log = root.join("osprey-pkg.log");
    std::env::set_var("OSPREY_PKG_FAIL", "lock");
    let refused = run(&["new", "hello", "--host", "tool"]).unwrap_err();
    assert!(
        refused.starts_with("osprey-pkg lock --project "),
        "{refused}"
    );
    assert!(!project.exists());
    std::env::remove_var("OSPREY_PKG_FAIL");
    std::fs::remove_file(&log).unwrap();

    log
}

/// A package client that fails stops the build before any kit step runs, and the next build works.
fn failing_client(output: &Path) {
    std::fs::remove_file(output.join("derived")).unwrap();
    for (command, starts) in [
        ("fetch", "osprey-pkg fetch --project "),
        ("build", "osprey-pkg build --compiler "),
    ] {
        std::env::set_var("OSPREY_PKG_FAIL", command);
        let failed = run(&["build"]).unwrap_err();
        assert!(
            failed.starts_with(starts) && failed.ends_with(" failed (exit status: 4)"),
            "{failed}"
        );
        assert!(!output.join("derived").exists(), "{command}");
    }
    std::env::remove_var("OSPREY_PKG_FAIL");
    assert!(run(&["build"]).unwrap().starts_with("Built for tool: "));
    assert!(output.join("derived").is_file());
}

pub(crate) fn web(journey: &Journey) {
    let Journey {
        root,
        dist,
        home,
        work,
        project,
    } = journey;
    let _ = (root, dist, home, work, project);
    // The web kit's own steps fill its tokens and copy its files.
    let web = run(&["build", "--host", "web"]).unwrap();
    assert!(web.contains("Fetching the web host kit"), "{web}");
    let site = project.join("build/native/web/site");
    assert_eq!(
        std::fs::read_to_string(site.join("host.js")).unwrap(),
        "app('d2FzbQ==')"
    );
    assert_eq!(
        std::fs::read_to_string(site.join("index.html")).unwrap(),
        "<title>hello &lt;&amp;&quot;></title>"
    );
    assert_eq!(
        std::fs::read_to_string(site.join("sub/host.css")).unwrap(),
        "__FACES__body{}"
    );

    fonts(project, &site);
    capi(project);

    // Doctor names the compiler and, for each installed host, what this machine lacks.
    let doctor = run(&["doctor"]).unwrap();
    assert!(doctor.starts_with("osprey     1.2.3\n"), "{doctor}");
    assert!(doctor.contains("tool       ready\n"), "{doctor}");
    assert!(
        doctor.contains(
            "web        needs no-such-tool-anywhere: proves doctor names what is missing\n"
        ),
        "{doctor}"
    );
    assert!(
        doctor.contains("mirror     not installed (osprey-native hosts add mirror)\n"),
        "{doctor}"
    );

    // The web host is served on this machine only: files, the index, and refusals.
    let address = served("web");
    let page = ask(&address, "GET / HTTP/1.1\r\n\r\n");
    assert!(
        page.starts_with("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\n")
            && page.ends_with("<title>hello &lt;&amp;&quot;></title>"),
        "{page}"
    );
    let script = ask(&address, "GET /host.js?v=1 HTTP/1.1\r\n\r\n");
    assert!(
        script.contains("Content-Type: text/javascript; charset=utf-8")
            && script.ends_with("app('d2FzbQ==')"),
        "{script}"
    );
    assert!(ask(&address, "GET /sub/host.css HTTP/1.1\r\n\r\n")
        .contains("Content-Type: text/css; charset=utf-8"));
    for refused in ["/missing.png", "/../../kit.json", "/sub", "//etc/passwd"] {
        assert!(
            ask(&address, &format!("GET {refused} HTTP/1.1\r\n\r\n"))
                .starts_with("HTTP/1.1 404 Not Found"),
            "{refused}"
        );
    }
    assert!(ask(&address, "POST / HTTP/1.1\r\n\r\n").starts_with("HTTP/1.1 405 Method Not Allowed"));
    assert!(ask(&address, "\r\n").starts_with("HTTP/1.1 405"));
    // A request for another site's name, or with none, is refused: a page elsewhere whose name
    // was pointed at this machine cannot read the build.
    let port = address.rsplit(':').next().unwrap();
    for host in [
        String::new(),
        "Host: evil.example\r\n".to_owned(),
        format!("Host: evil.example:{port}\r\n"),
        "Host: 127.0.0.1:1\r\n".to_owned(),
    ] {
        assert!(
            raw(&address, &format!("GET / HTTP/1.1\r\n{host}\r\n"))
                .starts_with("HTTP/1.1 403 Forbidden"),
            "{host}"
        );
    }
    assert!(raw(
        &address,
        &format!("GET / HTTP/1.1\r\nAccept: */*\r\nhost:  localhost:{port}\r\n\r\n")
    )
    .starts_with("HTTP/1.1 200 OK"));
    // A connection that says nothing, or dribbles, does not hold up the next one, and is
    // dropped once its five seconds for the whole request are up.
    let started = std::time::Instant::now();
    let mut slow = std::net::TcpStream::connect(&address).unwrap();
    slow.write_all(b"GET / HT").unwrap();
    let silent = std::net::TcpStream::connect(&address).unwrap();
    assert!(ask(&address, "GET / HTTP/1.1").starts_with("HTTP/1.1 200 OK"));
    for _ in 0..3 {
        std::thread::sleep(std::time::Duration::from_secs(2));
        let _ = slow.write_all(b"T");
    }
    let mut dropped = String::new();
    let _ = slow.read_to_string(&mut dropped);
    assert!(dropped.is_empty(), "{dropped}");
    assert!(started.elapsed() < std::time::Duration::from_secs(9));
    drop(silent);
    // A request longer than any page sends is not read whole.
    let flood = format!(
        "GET /{} HTTP/1.1\r\nHost: {address}\r\n\r\n",
        "a".repeat(20_000)
    );
    let mut long = std::net::TcpStream::connect(&address).unwrap();
    let _ = long.write_all(flood.as_bytes());
    let mut answer = String::new();
    let _ = long.read_to_string(&mut answer);
    assert!(!answer.starts_with("HTTP/1.1 200"), "{answer}");
    // A link inside the served folder that leads out of it is not followed.
    std::os::unix::fs::symlink(root.join("dist"), site.join("out")).unwrap();
    std::os::unix::fs::symlink(project.join("osprey.toml"), site.join("manifest.toml")).unwrap();
    for leak in ["/out/kits.json", "/manifest.toml"] {
        assert!(
            ask(&address, &format!("GET {leak} HTTP/1.1")).starts_with("HTTP/1.1 404"),
            "{leak}"
        );
    }
    std::fs::remove_file(site.join("out")).unwrap();
    std::fs::remove_file(site.join("manifest.toml")).unwrap();
    assert_eq!(
        run(&["run", "--host", "web", "--", "--port", "high"]).unwrap_err(),
        "--port high: invalid digit found in string"
    );
    assert_eq!(
        run(&["run", "--host", "web", "--", "--loud"]).unwrap_err(),
        "the web host takes only --port <port>"
    );
    let taken = address.rsplit(':').next().unwrap();
    assert!(run(&["run", "--host", "web", "--", "--port", taken])
        .unwrap_err()
        .starts_with(&format!("cannot listen on 127.0.0.1:{taken}: ")));
}

/// The C ABI kit's `@capi` step lays the `FerroUI` host entry, `@osprey/ferroui-native` and `@osprey/ferroui`
/// beside the derived project, and writes the derived manifest with the host in place of the bridge entry.
fn capi(project: &std::path::Path) {
    let built = run(&["build", "--host", "capi"]).unwrap();
    assert!(built.contains("Built for capi: "), "{built}");
    let laid = project.join(".osprey/ferroui-capi");
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let packages = manifest_dir.join("../../../osprey/packages");
    let mut expected = vec![manifest_dir.join("../ferroui/capi/host.ospml")];
    for package in ["ferroui", "ferroui_native"] {
        let sources = std::fs::read_dir(packages.join(package).join("src")).unwrap();
        expected.extend(sources.map(|source| source.unwrap().path()));
    }
    // The host's own two files, and at least the C ABI, its objects, views, core and runtime.
    assert!(expected.len() >= 8, "{expected:?}");
    let laid_whole = || {
        for source in &expected {
            assert_eq!(
                std::fs::read_to_string(laid.join(source.file_name().unwrap())).unwrap(),
                std::fs::read_to_string(source).unwrap(),
                "{}",
                source.display()
            );
        }
        // Nothing else is laid, and no two sources share a name: the manifest is the one more.
        assert_eq!(
            std::fs::read_dir(&laid).unwrap().count(),
            expected.len() + 1
        );
    };
    laid_whole();
    assert_eq!(
        std::fs::read_to_string(laid.join("osprey.toml")).unwrap(),
        "[project]\nname = \"x\"\nsource_roots = [\".\", \"../../src\"]\nentry = \"host.ospml\"\n"
    );
    // Laid again over its own files and one only an older release laid, which would declare the C ABI twice, the host
    // is the same.
    std::fs::write(laid.join("older_release.osp"), "namespace ferroui\n").unwrap();
    let _ = run(&["build", "--host", "capi"]).unwrap();
    laid_whole();
    // An entry file listed as a source root itself (Perception Studio's) gives way to the host folder.
    // The project's own copies of the two packages the launcher lays are left out, or every binding would be declared
    // twice (#169); any other package stays.
    assert!(run(&["build", "--host", "capifile"])
        .unwrap()
        .contains("Built for capifile: "));
    assert_eq!(
        std::fs::read_to_string(laid.join("osprey.toml")).unwrap(),
        "[project]\nsource_roots = [\".\", \"../../main.ospml\", \"../../src\", \"../../.osprey/packages/@osprey/native/dc33/src\", \"../../.osprey/packages/@osprey/ferroui-charts/2c3d/src\"]\nentry = \"host.ospml\"\n"
    );
}

/// The web kit's stylesheet carries the typefaces the project bundles.
fn fonts(project: &std::path::Path, site: &std::path::Path) {
    // With no fonts folder the stylesheet names no typeface.
    assert_eq!(
        std::fs::read_to_string(site.join("host.css")).unwrap(),
        "body{}"
    );
    // The typefaces the project bundles travel inside the stylesheet, each named by its file, in
    // name order; a name the web host's own build would not take is left out.
    let fonts = project.join("assets/fonts");
    for (name, bytes) in [
        ("Serif.otf", "otf"),
        ("Inter.ttf", "ttf"),
        ("lower.ttf", "x"),
        ("Wide.woff", "x"),
        ("Two.dots.ttf", "x"),
        (".Hidden.ttf", "x"),
    ] {
        write(fonts.join(name), bytes);
    }
    std::fs::create_dir(fonts.join("Folder.ttf")).unwrap();
    assert!(run(&["build", "--host", "web"])
        .unwrap()
        .starts_with("Built for web: "));
    assert_eq!(
        std::fs::read_to_string(site.join("host.css")).unwrap(),
        concat!(
            r#"@font-face{font-family:"Inter";src:url(data:font/ttf;base64,dHRm) format("truetype");font-weight:100 900;font-display:block}"#,
            r#"@font-face{font-family:"Serif";src:url(data:font/otf;base64,b3Rm) format("opentype");font-weight:100 900;font-display:block}"#,
            "body{}"
        )
    );
    // A fonts folder that cannot be read fails the build by name.
    std::fs::set_permissions(&fonts, std::os::unix::fs::PermissionsExt::from_mode(0o000)).unwrap();
    let unread = run(&["build", "--host", "web"]).unwrap_err();
    std::fs::set_permissions(&fonts, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    assert!(
        unread.starts_with("cannot read ") && unread.contains("hello/assets/fonts: "),
        "{unread}"
    );
    std::fs::remove_dir_all(project.join("assets")).unwrap();
}
