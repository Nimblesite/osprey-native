//! This command's own kit steps ([NATIVE-KIT-WEB]): copying a kit file into the build, filling
//! a kit file's token with text or a file's base64, and serving the built page on this machine.

use crate::{files, say};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// `@copy <from> <to>`.
pub(crate) fn copy(from: &Path, to: &Path) -> Result<(), String> {
    files::write(to, &files::read(from)?)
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
        text.push(if chunk.len() > 1 {
            sextet(group, 6)
        } else {
            '='
        });
        text.push(if chunk.len() > 2 {
            sextet(group, 0)
        } else {
            '='
        });
    }
    text
}

/// A typeface's family and kind from its file name, as the web host's own build takes them: a
/// capital, then up to 63 letters, digits or `-`, then `.ttf` or `.otf`.
fn typeface(name: &str) -> Option<(&str, &str)> {
    let (family, kind) = name.split_once('.')?;
    let mut letters = family.chars();
    (letters
        .next()
        .is_some_and(|first| first.is_ascii_uppercase())
        && family.len() <= 64
        && letters.all(|letter| letter.is_ascii_alphanumeric() || letter == '-')
        && matches!(kind, "ttf" | "otf"))
    .then_some((family, kind))
}

/// `fonts:<folder>`: an `@font-face` rule for each typeface the project bundles
/// ([UI-COMPONENTS-FRAMED]), in name order, so a frame's `frameFont = "Inter"` draws `Inter.ttf`.
/// A project without the folder bundles none.
fn faces(folder: &Path) -> Result<String, String> {
    if !folder.is_dir() {
        return Ok(String::new());
    }
    files::names(folder)?.iter().try_fold(String::new(), |rules, name| {
        let Some((family, kind)) = typeface(name) else {
            return Ok(rules);
        };
        let format = if kind == "otf" { "opentype" } else { "truetype" };
        let data = base64(&files::read(&folder.join(name))?);
        Ok(rules + &format!("@font-face{{font-family:\"{family}\";src:url(data:font/{kind};base64,{data}) format(\"{format}\");font-weight:100 900;font-display:block}}"))
    })
}

/// What a `@fill` value stands for: `text:<words>`, `base64:<file>` or `fonts:<folder>`.
fn value(spec: &str) -> Result<String, String> {
    if let Some(words) = spec.strip_prefix("text:") {
        return Ok(words
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('"', "&quot;"));
    }
    if let Some(folder) = spec.strip_prefix("fonts:") {
        return faces(Path::new(folder));
    }
    let file = spec.strip_prefix("base64:").ok_or_else(|| {
        format!("a @fill value is text:<words>, base64:<file> or fonts:<folder>, not {spec}")
    })?;
    Ok(base64(&files::read(Path::new(file))?))
}

/// `@fill <from> <to> <token> <value>`: `from` with its one `token` replaced. A file without
/// the token is refused, so a kit and this command can never silently disagree.
pub(crate) fn fill(from: &Path, to: &Path, token: &str, spec: &str) -> Result<(), String> {
    let text = files::text(from)?;
    if !text.contains(token) {
        return Err(format!("{} has no {token} to fill", from.display()));
    }
    files::write(to, text.replace(token, &value(spec)?).as_bytes())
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
    let path = path
        .split(['?', '#'])
        .next()
        .unwrap_or_default()
        .trim_start_matches('/');
    let relative = Path::new(if path.is_empty() { "index.html" } else { path });
    relative
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
        .then(|| root.join(relative))
        .filter(|file| file.is_file() && inside(root, file))
}

/// Whether `file`, with every link followed, is still under `root`.
fn inside(root: &Path, file: &Path) -> bool {
    root.canonicalize()
        .and_then(|root| Ok(file.canonicalize()?.starts_with(root)))
        .unwrap_or(false)
}

/// Whether a request's `Host` names this server itself. A page on another site whose name was
/// pointed at this machine sends its own name, and is refused.
fn ours(headers: &[String], port: u16) -> bool {
    headers.iter().any(|header| {
        header.split_once(':').is_some_and(|(name, value)| {
            let value = value.trim();
            name.eq_ignore_ascii_case("host")
                && [format!("127.0.0.1:{port}"), format!("localhost:{port}")]
                    .iter()
                    // A browser leaves out port 80, the default.
                    .any(|own| own == value || own.strip_suffix(":80") == Some(value))
        })
    })
}

fn respond(stream: &mut TcpStream, status: &str, kind: &str, body: &[u8]) -> std::io::Result<()> {
    write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", body.len())?;
    stream.write_all(body)
}

/// The longest request this server reads: a page's own requests are a few hundred bytes.
const REQUEST: u64 = 16 * 1024;
/// How long a connection has to send its whole request, and to take the answer.
const PATIENCE: Duration = Duration::from_secs(5);
/// The connections answered at once; another waits for one to finish.
const CONNECTIONS: usize = 32;

/// A connection read against one deadline for the whole request, not one per read.
struct Deadline<'stream> {
    stream: &'stream TcpStream,
    until: Instant,
}

impl Read for Deadline<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        // Once the deadline has passed the time left is zero, which no socket accepts as a
        // timeout: the read fails.
        let left = self.until.saturating_duration_since(Instant::now());
        self.stream.set_read_timeout(Some(left))?;
        (&mut &*self.stream).read(buffer)
    }
}

/// A request's method, path and headers; only a `GET`'s headers are read.
fn asked(stream: &TcpStream) -> std::io::Result<(String, String, Vec<String>)> {
    let deadline = Deadline {
        stream,
        until: Instant::now() + PATIENCE,
    };
    let mut lines = BufReader::new(deadline.take(REQUEST)).lines();
    let line = lines.next().transpose()?.unwrap_or_default();
    let mut words = line.split_whitespace().map(str::to_owned);
    let (method, path) = (
        words.next().unwrap_or_default(),
        words.next().unwrap_or_default(),
    );
    let headers = if method == "GET" {
        lines
            .map_while(Result::ok)
            .take_while(|header| !header.is_empty())
            .take(100)
            .collect()
    } else {
        Vec::new()
    };
    Ok((method, path, headers))
}

/// Answers one request: a `GET` of a file under `root`, or a refusal. A connection that has not
/// sent its whole request within five seconds, or does not take the answer, is dropped.
fn answer(root: &Path, port: u16, mut stream: TcpStream) -> std::io::Result<()> {
    stream.set_write_timeout(Some(PATIENCE))?;
    let (method, path, headers) = asked(&stream)?;
    let (status, kind, body) = if method != "GET" {
        ("405 Method Not Allowed", "text/plain", b"GET only".to_vec())
    } else if !ours(&headers, port) {
        (
            "403 Forbidden",
            "text/plain",
            b"this server answers only its own address".to_vec(),
        )
    } else {
        match target(root, &path).map(|file| (kind(&file), std::fs::read(&file))) {
            Some((kind, Ok(body))) => ("200 OK", kind, body),
            _ => ("404 Not Found", "text/plain", b"not found".to_vec()),
        }
    };
    respond(&mut stream, status, kind, &body)
}

/// Listens on this machine only: `--port <port>` or 8080.
fn listener(arguments: &[&str]) -> Result<TcpListener, String> {
    let port = match arguments {
        [] => 8080,
        ["--port", port] => port
            .parse::<u16>()
            .map_err(|problem| format!("--port {port}: {problem}"))?,
        _ => return Err("the web host takes only --port <port>".to_owned()),
    };
    TcpListener::bind(("127.0.0.1", port))
        .map_err(|problem| format!("cannot listen on 127.0.0.1:{port}: {problem}"))
}

/// `@serve <root> [--port <port>]`: serves the built page until the command is stopped.
pub(crate) fn serve(root: &Path, arguments: &[&str], out: &mut dyn Write) -> Result<(), String> {
    let listener = listener(arguments)?;
    let address = listener
        .local_addr()
        .map_err(|problem| format!("no listening address: {problem}"))?;
    say(
        out,
        &format!(
            "Serving {} at http://{address}/ (Ctrl+C stops it)",
            root.display()
        ),
    )?;
    let busy = Arc::new(AtomicUsize::new(0));
    for stream in listener.incoming().flatten() {
        // Each connection has its own thread, so one that is slow or silent never holds up the
        // page, up to CONNECTIONS at once; one dropped connection must not stop the server.
        while busy.load(Ordering::Acquire) >= CONNECTIONS {
            std::thread::sleep(Duration::from_millis(10));
        }
        let (root, busy) = (root.to_path_buf(), Arc::clone(&busy));
        let _ = busy.fetch_add(1, Ordering::AcqRel);
        let _ = std::thread::spawn(move || {
            let _ = answer(&root, address.port(), stream);
            let _ = busy.fetch_sub(1, Ordering::AcqRel);
        });
    }
    Ok(())
}
