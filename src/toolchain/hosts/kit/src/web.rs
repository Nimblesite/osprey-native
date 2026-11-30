//! This command's own kit steps ([NATIVE-KIT-WEB]): copying a kit file into the build, filling
//! a kit file's token with text or a file's base64, and serving the built page on this machine.

use crate::say;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};

fn read(file: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(file).map_err(|problem| format!("cannot read {}: {problem}", file.display()))
}

fn write(file: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent).map_err(|problem| format!("cannot create {}: {problem}", parent.display()))?;
    }
    std::fs::write(file, bytes).map_err(|problem| format!("cannot write {}: {problem}", file.display()))
}

/// `@copy <from> <to>`.
pub(crate) fn copy(from: &Path, to: &Path) -> Result<(), String> {
    write(to, &read(from)?)
}

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn sextet(group: u32, shift: u32) -> char {
    let index = usize::try_from((group >> shift) & 63).unwrap_or_default();
    ALPHABET.get(index).copied().map_or('=', char::from)
}

/// Standard base64 with padding.
pub(crate) fn base64(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let byte = |at: usize| u32::from(chunk.get(at).copied().unwrap_or_default());
        let group = (byte(0) << 16) | (byte(1) << 8) | byte(2);
        text.push(sextet(group, 18));
        text.push(sextet(group, 12));
        text.push(if chunk.len() > 1 { sextet(group, 6) } else { '=' });
        text.push(if chunk.len() > 2 { sextet(group, 0) } else { '=' });
    }
    text
}

/// What a `@fill` value stands for: `text:<words>` or `base64:<file>`.
fn value(spec: &str) -> Result<String, String> {
    if let Some(words) = spec.strip_prefix("text:") {
        return Ok(words.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;"));
    }
    let file = spec.strip_prefix("base64:").ok_or_else(|| format!("a @fill value is text:<words> or base64:<file>, not {spec}"))?;
    Ok(base64(&read(Path::new(file))?))
}

/// `@fill <from> <to> <token> <value>`: `from` with its one `token` replaced. A file without
/// the token is refused, so a kit and this command can never silently disagree.
pub(crate) fn fill(from: &Path, to: &Path, token: &str, spec: &str) -> Result<(), String> {
    let text = String::from_utf8(read(from)?).map_err(|problem| format!("{} is not UTF-8: {problem}", from.display()))?;
    if !text.contains(token) {
        return Err(format!("{} has no {token} to fill", from.display()));
    }
    write(to, text.replace(token, &value(spec)?).as_bytes())
}

fn kind(file: &Path) -> &'static str {
    match file.extension().and_then(|extension| extension.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("wasm") => "application/wasm",
        Some("png") => "image/png",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    }
}

/// The file a request path names under `root`; a path that would leave it names nothing.
fn target(root: &Path, path: &str) -> Option<PathBuf> {
    let path = path.split(['?', '#']).next().unwrap_or_default().trim_start_matches('/');
    let relative = Path::new(if path.is_empty() { "index.html" } else { path });
    relative.components().all(|part| matches!(part, Component::Normal(_))).then(|| root.join(relative))
}

fn respond(stream: &mut TcpStream, status: &str, kind: &str, body: &[u8]) -> std::io::Result<()> {
    write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", body.len())?;
    stream.write_all(body)
}

/// Answers one request: a `GET` of a file under `root`, or a refusal.
fn answer(root: &Path, mut stream: TcpStream) -> std::io::Result<()> {
    let mut line = String::new();
    let _ = BufReader::new(&stream).read_line(&mut line)?;
    let mut words = line.split_whitespace();
    let (method, path) = (words.next().unwrap_or_default(), words.next().unwrap_or_default());
    if method != "GET" {
        return respond(&mut stream, "405 Method Not Allowed", "text/plain", b"GET only");
    }
    match target(root, path).filter(|file| file.is_file()).map(|file| (kind(&file), std::fs::read(&file))) {
        Some((kind, Ok(body))) => respond(&mut stream, "200 OK", kind, &body),
        _ => respond(&mut stream, "404 Not Found", "text/plain", b"not found"),
    }
}

/// Listens on this machine only: `--port <port>` or 8080.
fn listener(arguments: &[&str]) -> Result<TcpListener, String> {
    let port = match arguments {
        [] => 8080,
        ["--port", port] => port.parse::<u16>().map_err(|problem| format!("--port {port}: {problem}"))?,
        _ => return Err("the web host takes only --port <port>".to_owned()),
    };
    TcpListener::bind(("127.0.0.1", port)).map_err(|problem| format!("cannot listen on 127.0.0.1:{port}: {problem}"))
}

/// `@serve <root> [--port <port>]`: serves the built page until the command is stopped.
pub(crate) fn serve(root: &Path, arguments: &[&str], out: &mut dyn Write) -> Result<(), String> {
    let listener = listener(arguments)?;
    let address = listener.local_addr().map_err(|problem| format!("no listening address: {problem}"))?;
    say(out, &format!("Serving {} at http://{address}/ (Ctrl+C stops it)", root.display()))?;
    for stream in listener.incoming().flatten() {
        // One browser's dropped connection must not stop the server.
        let _ = answer(root, stream);
    }
    Ok(())
}
