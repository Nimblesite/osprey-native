//! The windowless smoke run ([NATIVE-KIT-E2E]): the application's first frame through the host's
//! own boundary, its Add button tapped by the words it shows and the count read back. Nothing
//! here opens a window, so it runs where no display is.

use crate::events::Touch;
use crate::ffi::Library;
use crate::host::Host;

/// The launch flag that selects this run; the application never sees it.
pub const FLAG: &str = "--smoke";

/// Drives the probe through `Host` and returns the process exit status.
pub fn run(arguments: &[String]) -> i32 {
    match drive(arguments) {
        Ok(()) => {
            println!("smoke ok");
            0
        }
        Err(problem) => {
            eprintln!("smoke failed: {problem}");
            1
        }
    }
}

fn drive(arguments: &[String]) -> Result<(), String> {
    let given: Vec<String> = arguments
        .iter()
        .filter(|argument| *argument != FLAG)
        .cloned()
        .collect();
    Library::init()?;
    Library::arguments(&given)?;
    let host = Host::new();
    host.open(false);
    settled(&host)?;
    let add = told(&host, &|node| {
        crate::tree::control(node, "Add").map(|(number, _)| number)
    })?
    .ok_or("the first frame has no button labelled Add")?;
    host.send(Touch::control(add, ""));
    settled(&host)?;
    let counted = told(&host, &|node| {
        crate::tree::words_in(node, &|text| text == "Count 1").then_some(())
    })?;
    counted.ok_or_else(|| "the frame does not read \"Count 1\" after the tap".to_owned())
}

/// The first answer `read` gives over the latest frame's told regions, in key order.
fn told<T>(
    host: &Host,
    read: &dyn Fn(&crate::tree::Tree) -> Option<T>,
) -> Result<Option<T>, String> {
    let frame = crate::tree::frame(&host.shown())?.ok_or("the frame told no components")?;
    Ok(frame.regions.iter().find_map(|(_, node)| read(node)))
}

/// Refuses a frame the host reported a problem with.
fn settled(host: &Host) -> Result<(), String> {
    match host.diagnostics() {
        problems if problems.is_empty() => Ok(()),
        problems => Err(format!("the host reported {}", problems.join("; "))),
    }
}
