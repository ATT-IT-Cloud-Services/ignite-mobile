//! Small persisted store next to the user profile.

use std::fs;
use std::path::PathBuf;

/// Data directory for the shell. Overridable with `IGNITE_DATA_DIR` (useful for
/// portable builds and CI); mobile builds without a home directory fall back to
/// the temp dir, and the native host may point the variable at its sandbox.
pub fn data_dir() -> PathBuf {
    if let Ok(raw) = std::env::var("IGNITE_DATA_DIR") {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    let base = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
            })
    };
    base.unwrap_or_else(std::env::temp_dir)
        .join(if cfg!(target_os = "windows") {
            "Ignite"
        } else {
            "ignite"
        })
        // Each app keeps its own hoster list and device token.
        .join(crate::brand::current().kind.as_str())
}

pub fn ensure_dir() -> Result<PathBuf, String> {
    let dir = data_dir();
    fs::create_dir_all(&dir).map_err(|error| format!("Datenverzeichnis: {error}"))?;
    Ok(dir)
}

pub fn read_text(name: &str) -> Option<String> {
    let path = data_dir().join(name);
    fs::read_to_string(path).ok()
}

/// Atomic-ish write: temp file in the same directory, then rename.
pub fn write_text(name: &str, contents: &str) -> Result<(), String> {
    let dir = ensure_dir()?;
    let target = dir.join(name);
    let tmp = dir.join(format!("{name}.tmp"));
    fs::write(&tmp, contents).map_err(|error| format!("Schreiben fehlgeschlagen: {error}"))?;
    fs::rename(&tmp, &target).map_err(|error| format!("Speichern fehlgeschlagen: {error}"))
}
