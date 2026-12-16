//! The person's home folder, read the same way by the GPUI host, the `FerroUI` host and the launcher.

/// The person's home folder: `HOME`, or `USERPROFILE` on Windows.
pub(crate) fn home() -> Result<String, String> {
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .map_err(|problem| format!("neither HOME nor USERPROFILE is set: {problem}"))
}
