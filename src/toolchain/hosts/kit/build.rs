//! Lists the Osprey sources `src/capi.rs` carries ([FERROUI-CAPI-HOST]): ospreylang decides how many files
//! `@osprey/ferroui` is, so they are read from its folder rather than named here.

use std::error::Error;
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::{env, fs};

const HOST: &str = "../ferroui/capi/host.ospml";
const PACKAGES: [&str; 2] = [
    "../../../osprey/packages/ferroui_native/src",
    "../../../osprey/packages/ferroui/src",
];

fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let mut sources = vec![root.join(HOST)];
    for package in PACKAGES {
        let folder = root.join(package);
        println!("cargo::rerun-if-changed={}", folder.display());
        for entry in fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))? {
            sources.push(entry?.path());
        }
    }
    sources.sort();
    let mut code = format!("const SOURCES: [(&str, &str); {}] = [\n", sources.len());
    for source in &sources {
        let name = source
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("a source has no name")?;
        let path = source.to_str().ok_or("a source path is not UTF-8")?;
        writeln!(code, "    ({name:?}, include_str!({path:?})),")?;
    }
    code.push_str("];\n");
    fs::write(
        Path::new(&env::var("OUT_DIR")?).join("capi_sources.rs"),
        code,
    )?;
    Ok(())
}
