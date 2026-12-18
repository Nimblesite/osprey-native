//! `osprey-native goldens` ([NATIVE-GOLDENS]): new screenshots held to saved ones, from any test or script.

use std::path::Path;

use osprey_goldens::{check, check_all, Allowance};

use crate::option;

/// The words of `flag` as a number, or `absent` when it is not given.
fn number<T: std::str::FromStr>(
    arguments: &[String],
    flag: &str,
    absent: T,
) -> Result<(T, Vec<String>), String> {
    let (given, rest) = option(arguments, flag)?;
    let Some(words) = given else {
        return Ok((absent, rest));
    };
    let number = words
        .trim_end_matches('%')
        .parse()
        .map_err(|_| format!("{flag} cannot be {words}"))?;
    Ok((number, rest))
}

/// Holds one shot to one golden, or every shot in a folder to the goldens in another.
pub(crate) fn hold(arguments: &[String]) -> Result<String, String> {
    let (percent, rest) = number(arguments, "--allow", Allowance::default().percent())?;
    let (shade, rest) = number(&rest, "--shade", Allowance::default().shade())?;
    let (inked, rest): (Vec<_>, Vec<_>) = rest.into_iter().partition(|word| word == "--of-ink");
    let (updates, paths): (Vec<_>, Vec<_>) = rest.iter().partition(|word| *word == "--update");
    let held = Allowance::new(percent, shade)?;
    let allowance = if inked.is_empty() {
        held
    } else {
        held.of_ink()
    };
    let [shot, golden] = paths.as_slice() else {
        return Err(crate::USAGE.to_owned());
    };
    let (shot, golden) = (Path::new(shot.as_str()), Path::new(golden.as_str()));
    let held = if shot.is_dir() { check_all } else { check };
    held(shot, golden, &allowance, !updates.is_empty())
}
