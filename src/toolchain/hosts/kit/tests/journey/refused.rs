//! The journey's refusals: kits over HTTP, kits that lie, a wrong compiler and tampered archives.

use crate::support::*;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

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
    assert_eq!(
        run(&["build", "--host", "odd"]).unwrap_err(),
        "this osprey-native does not know the kit step @teleport"
    );
    assert_eq!(
        run(&["build", "--host", "empty"]).unwrap_err(),
        "a kit step names no program"
    );
    assert!(run(&["build", "--host", "failing"])
        .unwrap_err()
        .starts_with("sh -c exit 3 failed"));
    assert!(run(&["build", "--host", "badfill"])
        .unwrap_err()
        .ends_with("host.js has no __ABSENT__ to fill"));
    assert_eq!(
        run(&["build", "--host", "badspec"]).unwrap_err(),
        "a @fill value is text:<words> or base64:<file>, not hex:1"
    );
    assert!(run(&["build", "--host", "ghost"])
        .unwrap_err()
        .starts_with("no-such-program-anywhere: cannot start: "));
    assert!(run(&["build", "--host", "liar"])
        .unwrap_err()
        .contains("holds the truthful kit"));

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
        "[project]\nname = \"plain\"\n\n[native]\nhosts = []\n\n[other]\n",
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
        "a project that does not name the package folder gets none"
    );
    bounds(journey);
}

/// Nothing a project holds can choose where the launcher writes or which kit it follows
/// ([NATIVE-KIT-BOUNDS]).
fn bounds(journey: &Journey) {
    let Journey {
        root,
        home,
        work,
        project,
        ..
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
    ] {
        assert_eq!(
            run(&["hosts", "add", &host]).unwrap_err(),
            format!("a host's name holds letters, digits, - and _; {host:?} does not")
        );
    }
    write(
        work.join("planter/osprey.toml"),
        &format!("[native]\nhosts = [\n  '{}',\n]\n", elsewhere.display()),
    );
    std::env::set_current_dir(work.join("planter")).unwrap();
    assert!(run(&["build"])
        .unwrap_err()
        .starts_with("a host's name holds letters"));
    // Removing an empty name never deletes the whole store.
    assert_eq!(
        run(&["hosts", "remove", ""]).unwrap_err(),
        "no  host kit is installed"
    );
    assert!(home.join("tool").join(VERSION).join("kit.json").is_file());

    // A project folder whose name could break a bundle or a shell line is refused.
    write(
        work.join("a&b/osprey.toml"),
        "[native]\nhosts = [\"tool\"]\n",
    );
    std::env::set_current_dir(work.join("a&b")).unwrap();
    assert!(run(&["build"]).unwrap_err().contains("\"a&b\" does not"));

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
        .ends_with("index.html is a link; osprey-native writes only to real files and folders"));
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "kept");
    std::fs::remove_dir_all(&built).unwrap();

    // An index whose file name could name another folder fetches nothing; one that is not text
    // is refused by name.
    let (strange, fresh) = (root.join("strange"), root.join("fresh-home"));
    write(
        strange.join("kits.json"),
        &format!(
            r#"{{"version":"{VERSION}","kits":[{{"host":"tool","platform":"any","file":"../../victim","sha256":"00"}}]}}"#
        ),
    );
    std::env::set_var("OSPREY_NATIVE_KITS", &strange);
    std::env::set_var("OSPREY_NATIVE_HOME", &fresh);
    assert_eq!(
        run(&["hosts", "add", "tool"]).unwrap_err(),
        "kits.json names the file \"../../victim\", which is not a plain file name; nothing was fetched"
    );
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
    index(dist, VERSION, &[("tool", &osprey_native_platform())]);
    assert!(run(&["hosts", "add", "tool"])
        .unwrap_err()
        .starts_with("unpacking "));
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
}
