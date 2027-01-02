//! The journey's refusals: kits over HTTP, kits that lie, a wrong compiler and tampered archives.

use crate::support::*;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

enum Check {
    Exact(&'static str),
    Starts(&'static str),
    Ends(&'static str),
    Contains(&'static str),
}

pub(crate) fn remote(journey: &Journey) {
    let Journey {
        root,
        dist,
        home,
        work,
        project,
    } = journey;
    let _ = (root, dist, home, work, project);
    // Kits are fetched over HTTP the same way: the mirror host serves the release folder.
    let kinds = [
        ("a.json", "application/json"),
        ("a.wasm", "application/wasm"),
        ("a.png", "image/png"),
        ("a.svg", "image/svg+xml"),
        ("a.bin", "application/octet-stream"),
    ];
    for (name, _) in kinds {
        write(dist.join(name), "x");
    }
    write(dist.join("osprey.toml"), "[project]\nname = \"release\"\n");
    std::env::set_current_dir(dist).unwrap();
    let mirror = served("mirror");
    for (name, kind) in kinds {
        assert!(
            ask(&mirror, &format!("GET /{name} HTTP/1.1\r\n\r\n"))
                .contains(&format!("Content-Type: {kind}\r\n")),
            "{name}"
        );
    }
    std::env::set_current_dir(project).unwrap();
    std::env::set_var("OSPREY_NATIVE_KITS", format!("http://{mirror}/"));
    assert_eq!(
        run(&["hosts", "remove", "web"]).unwrap(),
        "Removed the web host kit\n"
    );
    assert!(run(&["hosts", "add", "web"])
        .unwrap()
        .contains("Fetching the web host kit"));
    assert!(home.join("web").join(VERSION).join("host.js").is_file());
    std::env::set_var("OSPREY_NATIVE_KITS", format!("http://{mirror}/nowhere"));
    assert!(run(&["hosts"])
        .unwrap_err()
        .starts_with("downloading http://"));
    std::env::set_var("OSPREY_NATIVE_KITS", dist);
}

pub(crate) fn refusals(journey: &Journey) {
    let Journey {
        root,
        dist,
        home,
        work,
        project,
    } = journey;
    let _ = (root, dist, home, work, project);
    // A kit this command cannot follow, or one that is not what it says, is refused by name.
    for (host, want) in [
        (
            "odd",
            Check::Exact("this osprey-native does not know the kit step @teleport"),
        ),
        ("empty", Check::Exact("a kit step names no program")),
        ("failing", Check::Starts("sh -c exit 3 failed")),
        ("badfill", Check::Ends("host.js has no __ABSENT__ to fill")),
        (
            "badspec",
            Check::Exact(
                "a @fill value is text:<words>, base64:<file> or fonts:<folder>, not hex:1",
            ),
        ),
        (
            "ghost",
            Check::Starts("no-such-program-anywhere: cannot start: "),
        ),
        ("liar", Check::Contains("holds the truthful kit")),
        (
            "capiless",
            Check::Ends("osprey.toml: the entry loose.ospml is in no folder of its own"),
        ),
        ("capiroot", Check::Exact("/ has no parent folder")),
        (
            "capinoentry",
            Check::Ends("osprey.toml: the derived project names no entry"),
        ),
        (
            "capinoroot",
            Check::Ends("osprey.toml: no source root names the entry's folder ../../host"),
        ),
    ] {
        let err = run(&["build", "--host", host]).unwrap_err();
        match want {
            Check::Exact(s) => assert_eq!(err, s, "{host}"),
            Check::Starts(s) => assert!(err.starts_with(s), "{host}: {err}"),
            Check::Ends(s) => assert!(err.ends_with(s), "{host}: {err}"),
            Check::Contains(s) => assert!(err.contains(s), "{host}: {err}"),
        }
    }

    // A kit is pinned to its compiler release: another compiler is named before anything is built.
    std::env::set_var("OSPREY_BIN", compiler(root, "2.0.0"));
    assert_eq!(run(&["build"]).unwrap_err(), format!("the tool host kit {VERSION} is built for osprey 1.2.3, but this is osprey 2.0.0; install osprey 1.2.3 or the osprey-native release that matches 2.0.0"));
    std::env::set_var("OSPREY_BIN", root.join("no-compiler"));
    assert!(run(&["build"]).unwrap_err().contains("did not start"));
    assert!(run(&["doctor"])
        .unwrap()
        .starts_with("osprey     missing: "));
    let silent = root.join("silent");
    write(&silent, "#!/bin/sh\necho hello\n");
    std::fs::set_permissions(&silent, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::env::set_var("OSPREY_BIN", &silent);
    assert!(run(&["build"])
        .unwrap_err()
        .contains("answered \"hello\", not a version"));
    std::env::set_var("OSPREY_BIN", compiler(root, "1.2.3"));

    // A folder that is no project, and a project whose manifest names no host, are both handled.
    std::env::set_current_dir(work).unwrap();
    assert!(run(&["build"])
        .unwrap_err()
        .contains("is not an Osprey project"));
    assert!(run(&["build", "--host", "tool"])
        .unwrap_err()
        .contains("is not an Osprey project"));
    write(
        work.join("plain/osprey.toml"),
        "[project]\nname = \"plain\"\n",
    );
    write(
        work.join("plain/native.toml"),
        "[native]\nhosts = []\n\n[other]\n",
    );
    std::env::set_current_dir(work.join("plain")).unwrap();
    let default = run(&["build"]).unwrap_err();
    assert!(
        default.starts_with("there is no ferroui host kit")
            || default.starts_with("there is no winui host kit"),
        "{default}"
    );
    assert!(
        !work.join("plain/.osprey").exists(),
        "a project refused before it is built fetches no packages"
    );
    bounds(journey);
}

/// Nothing a project holds can choose where the launcher writes or which kit it follows
/// ([NATIVE-KIT-BOUNDS]).
fn bounds(journey: &Journey) {
    let Journey {
        root, home, work, ..
    } = journey;
    // A host's name is never a path: not from --host, not from a project's manifest.
    let elsewhere = root.join("planted");
    write(elsewhere.join(VERSION).join("kit.json"), "{}");
    for host in [
        elsewhere.to_string_lossy().into_owned(),
        "../planted".to_owned(),
        "..".to_owned(),
        ".hidden".to_owned(),
        "a/b".to_owned(),
        String::new(),
        // A case-insensitive or Windows volume would read these as the `tool` kit's folder.
        "TOOL".to_owned(),
        "tool.".to_owned(),
        "tool ".to_owned(),
        "9tool".to_owned(),
    ] {
        assert_eq!(
            run(&["hosts", "add", &host]).unwrap_err(),
            format!("a host's name is a lowercase letter, then lowercase letters, digits, - and _; {host:?} is not")
        );
    }
    assert_eq!(
        run(&["hosts", "remove", "TOOL"]).unwrap_err(),
        "no TOOL host kit is installed"
    );
    write(
        work.join("planter/osprey.toml"),
        "[project]\nname = \"planter\"\n",
    );
    write(
        work.join("planter/native.toml"),
        &format!("[native]\nhosts = [\n  '{}',\n]\n", elsewhere.display()),
    );
    std::env::set_current_dir(work.join("planter")).unwrap();
    assert!(run(&["build"])
        .unwrap_err()
        .starts_with("a host's name is a lowercase letter"));
    // Removing an empty name never deletes the whole store.
    assert_eq!(
        run(&["hosts", "remove", ""]).unwrap_err(),
        "no  host kit is installed"
    );
    assert!(home.join("tool").join(VERSION).join("kit.json").is_file());

    // A project folder whose name could break a bundle or a shell line is refused.
    write(work.join("a&b/osprey.toml"), "[project]\nname = \"ab\"\n");
    write(
        work.join("a&b/native.toml"),
        "[native]\nhosts = [\"tool\"]\n",
    );
    std::env::set_current_dir(work.join("a&b")).unwrap();
    assert!(run(&["build"]).unwrap_err().contains("\"a&b\" does not"));

    links(journey);
}

/// The launcher writes through no link a project holds, and fills each placeholder once.
fn links(journey: &Journey) {
    let Journey {
        root,
        home,
        work,
        project,
        ..
    } = journey;
    // The launcher writes through no link the project holds.
    std::env::set_current_dir(project).unwrap();
    let target = root.join("victim");
    write(&target, "kept");
    let built = project.join("build");
    let _ = std::fs::remove_dir_all(&built);
    std::os::unix::fs::symlink(root, &built).unwrap();
    assert!(run(&["build"])
        .unwrap_err()
        .ends_with("/hello/build is a link; osprey-native writes only to real files and folders"));
    std::fs::remove_file(&built).unwrap();
    std::fs::create_dir_all(built.join("native/web/site")).unwrap();
    std::os::unix::fs::symlink(&target, built.join("native/web/site/index.html")).unwrap();
    assert!(run(&["build", "--host", "web"])
        .unwrap_err()
        .contains("/web/site/index.html is a link out of "));
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "kept");
    std::fs::remove_dir_all(&built).unwrap();
    // A link deeper in the host's build folder that leads out of it is refused before any step
    // runs; one that stays inside, as a toolchain's own alias does, is kept.
    let site = built.join("native/web/site");
    std::fs::create_dir_all(built.join("native/web/cache")).unwrap();
    std::os::unix::fs::symlink(
        built.join("native/web/cache"),
        built.join("native/web/alias"),
    )
    .unwrap();
    std::os::unix::fs::symlink(root, &site).unwrap();
    let out = run(&["build", "--host", "web"]).unwrap_err();
    assert!(
        out.ends_with("/web/site is a link out of ") || out.contains("/web/site is a link out of "),
        "{out}"
    );
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "kept");
    std::fs::remove_file(&site).unwrap();
    assert!(run(&["build", "--host", "web"])
        .unwrap()
        .starts_with("Built for web: "));
    assert!(built.join("native/web/alias").is_symlink());
    std::fs::remove_dir_all(&built).unwrap();

    // The folder the C ABI host is laid in is emptied first, so a link in its place is refused with its target kept,
    // and a link inside it is removed without following it.
    let laid = project.join(".osprey/ferroui-capi");
    let _ = std::fs::remove_dir_all(&laid);
    std::os::unix::fs::symlink(root, &laid).unwrap();
    assert!(run(&["build", "--host", "capi"])
        .unwrap_err()
        .ends_with("/ferroui-capi is a link; osprey-native writes only to real files and folders"));
    std::fs::remove_file(&laid).unwrap();
    std::fs::create_dir_all(&laid).unwrap();
    std::os::unix::fs::symlink(&target, laid.join("host.ospml")).unwrap();
    std::os::unix::fs::symlink(root, laid.join("older")).unwrap();
    assert!(run(&["build", "--host", "capi"])
        .unwrap()
        .contains("Built for capi: "));
    assert!(!laid.join("host.ospml").is_symlink() && !laid.join("older").is_symlink());
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "kept");
    std::fs::remove_dir_all(&built).unwrap();

    // A `hosts` list whose comment names another host still builds the one it lists.
    // The hosts live in native.toml: osprey-pkg refuses any table of osprey.toml it does not own.
    write(
        work.join("commented/osprey.toml"),
        "[project]\nname = \"commented\"\n",
    );
    write(
        work.join("commented/native.toml"),
        "[native] # the hosts\nhosts = [ # \"ghost\",\n  'tool', # then nothing\n]\n",
    );
    std::env::set_current_dir(work.join("commented")).unwrap();
    assert!(run(&["build"]).unwrap().starts_with("Built for tool: "));
    std::env::set_current_dir(project).unwrap();

    // Placeholders are filled once: a store whose folder is named after one is never filled again.
    let odd = root.join("odd-%name%-%osprey%");
    std::env::set_var("OSPREY_NATIVE_HOME", &odd);
    let built = run(&["build", "--host", "tool"]).unwrap();
    assert!(built.contains("\nBuilt for tool: "), "{built}");
    assert_eq!(
        std::fs::read_to_string(project.join("build/native/tool/env")).unwrap(),
        odd.join("tool").join(VERSION).to_string_lossy()
    );
    std::env::set_var("OSPREY_NATIVE_HOME", home);

    index_names(journey);
}

/// An index or a store this command cannot use is refused by name, and fetches nothing.
fn index_names(journey: &Journey) {
    let Journey {
        root, home, work, ..
    } = journey;
    let target = root.join("victim");
    // An index whose file name could name another folder fetches nothing; one that is not text
    // is refused by name.
    let (strange, fresh) = (root.join("strange"), root.join("fresh-home"));
    write(
        strange.join("kits.json"),
        &format!(
            r#"{{"version":"{VERSION}","kits":[{{"host":"tool","platform":"any","file":"../../victim","sha256":"00","osprey":"1.2.3"}}]}}"#
        ),
    );
    std::env::set_var("OSPREY_NATIVE_KITS", &strange);
    std::env::set_var("OSPREY_NATIVE_HOME", &fresh);
    assert_eq!(
        run(&["hosts", "add", "tool"]).unwrap_err(),
        "kits.json names the file \"../../victim\", which is not a plain file name; nothing was fetched"
    );
    // A store that cannot be made is named.
    std::env::set_var("OSPREY_NATIVE_HOME", &target);
    assert!(run(&["hosts"])
        .unwrap_err()
        .starts_with(&format!("cannot create {}", target.display())));
    std::env::set_var("OSPREY_NATIVE_HOME", &fresh);
    std::fs::write(strange.join("kits.json"), [0xff, 0xfe]).unwrap();
    assert!(run(&["hosts"])
        .unwrap_err()
        .contains("kits.json is not UTF-8"));
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "kept");
    assert_eq!(
        std::fs::read_dir(fresh.join("downloads")).unwrap().count(),
        0,
        "every run's download folder is gone when it ends"
    );
    std::env::set_var("OSPREY_NATIVE_KITS", &journey.dist);
    std::env::set_var("OSPREY_NATIVE_HOME", home);

    // A kit folder left without its manifest is fetched again whole, replacing what was there.
    let tool = home.join("tool").join(VERSION);
    write(tool.join("leftover"), "old");
    std::fs::remove_file(tool.join("kit.json")).unwrap();
    assert!(run(&["hosts", "add", "tool"])
        .unwrap()
        .contains("Fetching the tool host kit"));
    assert!(tool.join("kit.json").is_file() && !tool.join("leftover").exists());

    // A failed `new` leaves no half-made project behind.
    std::env::set_current_dir(work).unwrap();
    assert!(run(&["new", "halfway", "--host", "elsewhere"])
        .unwrap_err()
        .starts_with("there is no elsewhere host kit"));
    assert!(!work.join("halfway").exists());
}

pub(crate) fn tampering(journey: &Journey) {
    let Journey {
        root,
        dist,
        home,
        work,
        project,
    } = journey;
    let _ = (root, dist, home, work, project);
    // A tampered archive is never unpacked, and a release of another version is refused whole.
    std::env::set_current_dir(project).unwrap();
    assert_eq!(
        run(&["hosts", "remove", "tool"]).unwrap(),
        "Removed the tool host kit\n"
    );
    let archive = dist.join(format!(
        "osprey-host-tool-{}.tar.gz",
        osprey_native_platform()
    ));
    std::fs::write(&archive, "tampered").unwrap();
    let refused = run(&["build"]).unwrap_err();
    assert!(
        refused.contains("has SHA-256") && refused.ends_with("nothing was installed"),
        "{refused}"
    );
    assert!(
        !home.join("tool").join(VERSION).exists()
            && !home
                .join("downloads")
                .join(archive.file_name().unwrap())
                .exists()
    );
    // kits.json names the compiler each kit was built for ([NATIVE-KIT-PIN]): another compiler is
    // refused by name before the archive is fetched, and nothing reaches the store.
    index_built_for(
        dist,
        VERSION,
        &[("tool", &osprey_native_platform())],
        "9.9.9",
    );
    let refused = run(&["build"]).unwrap_err();
    assert_eq!(refused, format!("the tool host kit {VERSION} is built for osprey 9.9.9, but this is osprey 1.2.3; install osprey 9.9.9 or the osprey-native release that matches 1.2.3"));
    assert_eq!(run(&["hosts", "add", "tool"]).unwrap_err(), refused);
    assert!(!home.join("tool").join(VERSION).exists());
    assert_eq!(
        std::fs::read_dir(home.join("downloads")).map_or(0, Iterator::count),
        0,
        "nothing was downloaded"
    );
    index(dist, VERSION, &[("tool", &osprey_native_platform())]);
    assert!(run(&["hosts", "add", "tool"])
        .unwrap_err()
        .starts_with("unpacking "));
    // A kit that failed to unpack leaves nothing behind in the store.
    assert_eq!(
        std::fs::read_dir(home.join("tool")).map_or(0, Iterator::count),
        0,
        "no partial kit is left"
    );
    index(dist, "9.9.9", &[]);
    assert_eq!(
        run(&["hosts"]).unwrap_err(),
        format!(
            "the kits at {} are version 9.9.9, but this is osprey-native {VERSION}",
            dist.display()
        )
    );
    write(dist.join("kits.json"), "not json");
    assert!(run(&["doctor"])
        .unwrap_err()
        .starts_with("kits.json is malformed: "));
    std::fs::remove_file(dist.join("kits.json")).unwrap();
    assert!(run(&["hosts"]).unwrap_err().starts_with("cannot read "));
    write(home.join("web").join(VERSION).join("kit.json"), "{");
    assert!(run(&["build", "--host", "web"])
        .unwrap_err()
        .contains("kit.json is malformed"));
}

/// The command itself: its exit code, its defaults and a machine with no home folder.
pub(crate) fn binary(journey: &Journey) {
    let command = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_osprey-native"));
        let _ = command
            .env_remove("OSPREY_NATIVE_HOME")
            .env_remove("OSPREY_NATIVE_KITS")
            .env_remove("OSPREY_BIN");
        command
    };
    let version = command().arg("--version").output().unwrap();
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8(version.stdout).unwrap(),
        format!("osprey-native {VERSION}\n")
    );
    let unknown = command().arg("fly").output().unwrap();
    assert_eq!(unknown.status.code(), Some(1));
    assert!(String::from_utf8(unknown.stderr)
        .unwrap()
        .starts_with("osprey-native: usage:"));
    let homeless = command()
        .arg("--version")
        .env_remove("HOME")
        .env_remove("USERPROFILE")
        .output()
        .unwrap();
    assert!(String::from_utf8(homeless.stderr)
        .unwrap()
        .starts_with("osprey-native: neither HOME nor USERPROFILE is set"));
    let elsewhere = command()
        .arg("--version")
        .env_remove("HOME")
        .env("USERPROFILE", &journey.root)
        .output()
        .unwrap();
    assert!(elsewhere.status.success());
    // With no PATH nothing a kit needs can be found, and doctor says so for each tool.
    let pathless = command()
        .arg("doctor")
        .current_dir(&journey.project)
        .env_remove("PATH")
        .env("OSPREY_NATIVE_HOME", &journey.home)
        .env("OSPREY_NATIVE_KITS", &journey.dist)
        .env("OSPREY_BIN", journey.root.join("osprey-1.2.3"))
        .output()
        .unwrap();
    assert!(String::from_utf8(pathless.stdout)
        .unwrap()
        .contains("needs no-such-tool-anywhere"));
    // In-process default-environment and default-host paths.
    let saved_home = std::env::var_os("OSPREY_NATIVE_HOME");
    let saved_kits = std::env::var_os("OSPREY_NATIVE_KITS");
    let saved_bin = std::env::var_os("OSPREY_BIN");
    let saved_pkg = std::env::var_os("OSPREY_PKG");
    std::env::remove_var("OSPREY_NATIVE_HOME");
    std::env::remove_var("OSPREY_NATIVE_KITS");
    std::env::remove_var("OSPREY_BIN");
    std::env::remove_var("OSPREY_PKG");
    assert_eq!(
        run(&["--version"]).unwrap(),
        format!("osprey-native {VERSION}\n")
    );
    if let Some(value) = saved_home {
        std::env::set_var("OSPREY_NATIVE_HOME", value);
    }
    if let Some(value) = saved_kits {
        std::env::set_var("OSPREY_NATIVE_KITS", value);
    }
    if let Some(value) = saved_bin {
        std::env::set_var("OSPREY_BIN", value);
    }
    if let Some(value) = saved_pkg {
        std::env::set_var("OSPREY_PKG", value);
    }
    std::env::set_current_dir(&journey.work).unwrap();
    let default_host_err = run(&["new", "default-host-app"]).unwrap_err();
    assert!(default_host_err.contains("ferroui"));
    std::env::set_current_dir(&journey.project).unwrap();
}
