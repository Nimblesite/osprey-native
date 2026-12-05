//! One developer's whole journey with `osprey-native` ([NATIVE-KIT-CLI]), against kits built
//! here: listing, starting a project, building, running, serving a web build, fetching kits
//! over HTTP, and every refusal on the way. The compiler is a script that writes what it was
//! asked for, so the journey needs no Osprey toolchain.
#![cfg(unix)]

mod local;
mod refused;
mod support;

use support::{compiler, kits, package_client, Journey};

#[test]
fn a_developer_starts_builds_runs_and_serves_a_project_from_kits_alone() {
    let root = std::env::temp_dir().join(format!("osprey-native-journey-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (dist, home, work) = (root.join("dist"), root.join("home"), root.join("work"));
    let project = work.join("hello");
    std::fs::create_dir_all(&work).unwrap();
    kits(&dist);
    std::env::set_var("OSPREY_NATIVE_HOME", &home);
    std::env::set_var("OSPREY_NATIVE_KITS", &dist);
    std::env::set_var("OSPREY_BIN", compiler(&root, "1.2.3"));
    std::env::set_var("OSPREY_PKG", package_client(&root));
    std::env::set_current_dir(&work).unwrap();

    let journey = Journey {
        root,
        dist,
        home,
        work,
        project,
    };
    local::basics(&journey);
    local::starting(&journey);
    local::web(&journey);
    refused::binary(&journey);
    refused::remote(&journey);
    refused::refusals(&journey);
    refused::tampering(&journey);
    std::env::set_current_dir(std::env::temp_dir()).unwrap();
    std::fs::remove_dir_all(&journey.root).unwrap();
}
