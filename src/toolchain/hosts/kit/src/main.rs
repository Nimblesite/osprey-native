//! The `osprey-native` command; everything it does is [`osprey_native::run`].

use std::process::ExitCode;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match osprey_native::run(&arguments, &mut std::io::stdout()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("osprey-native: {problem}");
            ExitCode::FAILURE
        }
    }
}
