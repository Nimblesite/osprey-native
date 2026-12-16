//! Bounded process.stdin and policy-aware process.run host calls (#44).
use std::sync::atomic::AtomicBool;

use super::process_policy::{QosPolicy, StderrMode};
use super::{number, process, text};
use crate::ffi;
use crate::rows::{Ask, Field};

fn values_for<'a>(pairs: &'a [String], key: &str) -> Vec<&'a str> {
    pairs
        .as_chunks::<2>()
        .0
        .iter()
        .filter(|pair| pair[0] == key)
        .map(|pair| pair[1].as_str())
        .collect()
}

pub(super) fn one(pairs: &[String], key: &str) -> Result<String, String> {
    match values_for(pairs, key).as_slice() {
        [value] => Ok((*value).to_owned()),
        _ => Err(format!("Process call requires exactly one {key}")),
    }
}

pub(super) fn optional_one(pairs: &[String], key: &str) -> Result<Option<String>, String> {
    match values_for(pairs, key).as_slice() {
        [] => Ok(None),
        [value] => Ok(Some((*value).to_owned())),
        _ => Err(format!("Process call requires at most one {key}")),
    }
}

pub(super) fn argv(pairs: &[String]) -> Vec<String> {
    values_for(pairs, "argv")
        .into_iter()
        .map(str::to_owned)
        .collect()
}

fn field(code: i64, value: String) -> Field {
    Field {
        field: code,
        number: 0,
        text: value,
    }
}

/// Whether `pairs` is whole key/value pairs whose every key is among `keys`.
pub(super) fn paired(pairs: &[String], keys: &[&str]) -> bool {
    let (pairs, odd) = pairs.as_chunks::<2>();
    odd.is_empty() && pairs.iter().all(|[key, _]| keys.contains(&key.as_str()))
}

/// The key/value pairs of `ask`, refused as `what` unless every key is among `allowed`.
pub(super) fn checked_pairs(ask: &Ask, allowed: &[&str], what: &str) -> Result<Vec<String>, String> {
    let pairs = ask.texts(3);
    if !paired(&pairs, allowed) {
        return Err(format!("Invalid {what} argument pairs"));
    }
    Ok(pairs)
}

fn arguments(ask: &Ask) -> Result<Vec<String>, String> {
    if text(ask, 1, "namespace")? != "process" {
        return Err("Unsupported host call; expected process.input".to_owned());
    }
    let operation = text(ask, 2, "operation")?;
    if operation != "input" && operation != "run" {
        return Err("Unsupported host call; expected process.input".to_owned());
    }
    let allowed = ["executable", "argv", "stdinSlice", "qos", "stderrMode"];
    checked_pairs(ask, &allowed, &format!("process.{operation}"))
}

fn request(ask: &Ask, pairs: &[String]) -> Result<Ask, String> {
    let mut fields = vec![field(1, one(pairs, "executable")?)];
    fields.extend(argv(pairs).into_iter().map(|arg| field(2, arg)));
    for (source, destination, name) in [(4, 3, "timeout"), (5, 4, "limit")] {
        fields.push(Field {
            field: destination,
            number: number(ask, source, name)? as i64,
            text: String::new(),
        });
    }
    fields.push(field(6, text(ask, 6, "slice")?));
    if let Some(qos) = optional_one(pairs, "qos")? {
        let _ = QosPolicy::parse(&qos)?;
        fields.push(field(7, qos));
    }
    if let Some(stderr_mode) = optional_one(pairs, "stderrMode")? {
        let mode = StderrMode::parse(&stderr_mode)?;
        fields.push(Field {
            field: 8,
            number: mode.flag(),
            text: String::new(),
        });
    }
    Ok(Ask {
        code: 1,
        ticket: ask.ticket.clone(),
        fields,
    })
}

/// Whether `ask` is a `process.run` host call that supports cooperative cancellation.
#[cfg(not(gpui_host))]
pub(crate) fn is_cancellable_run(ask: &Ask) -> bool {
    ask.kind() == "host-call"
        && text(ask, 1, "namespace").as_deref() == Ok("process")
        && text(ask, 2, "operation").as_deref() == Ok("run")
}

/// Shares Run's process lifecycle, output limits, QoS and stderr tail policy.
pub fn answer(ask: &Ask) -> Result<String, String> {
    answer_cancellable(ask, &AtomicBool::new(false))
}

/// Answers a `process.*` host call with cooperative cancellation support.
pub(crate) fn answer_cancellable(ask: &Ask, cancelled: &AtomicBool) -> Result<String, String> {
    let namespace = text(ask, 1, "namespace")?;
    let operation = text(ask, 2, "operation")?;
    if namespace == "audio" {
        return super::audio::answer(ask);
    }
    if namespace != "process" {
        return Err("Unsupported host call; expected process.input".to_owned());
    }
    match operation.as_str() {
        "input" => {
            let pairs = arguments(ask)?;
            let input = ffi::get_slice(&one(&pairs, "stdinSlice")?)
                .ok_or("Process input slice is missing")?;
            process::with_input_cancellable(&request(ask, &pairs)?, input, cancelled)
        }
        "run" => {
            let pairs = arguments(ask)?;
            let run_ask = request(ask, &pairs)?;
            match optional_one(&pairs, "stdinSlice")? {
                Some(slice) => {
                    let input = ffi::get_slice(&slice).ok_or("Process input slice is missing")?;
                    process::with_input_cancellable(&run_ask, input, cancelled)
                }
                None => process::cancellable(&run_ask, cancelled),
            }
        }
        _ => super::process_sessions::answer(ask),
    }
}

#[cfg(test)]
#[path = "process_input_tests.rs"]
mod tests;
