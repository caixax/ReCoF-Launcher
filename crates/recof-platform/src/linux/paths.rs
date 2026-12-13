//! XDG equivalents of the Windows known folders.

use std::path::PathBuf;

use crate::{PlatformError, Result};

/// The user's home folder, `$HOME`.
pub fn home_dir() -> Result<PathBuf> {
    std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .ok_or(PlatformError::Unsupported("HOME is not set"))
}

/// `$XDG_DATA_HOME`, falling back to `~/.local/share`.
pub fn local_app_data() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME").filter(|value| !value.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    Ok(home_dir()?.join(".local").join("share"))
}

/// `$XDG_CONFIG_HOME`, falling back to `~/.config`, the nearest thing to
/// `%APPDATA%`.
pub fn roaming_app_data() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME").filter(|value| !value.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    Ok(home_dir()?.join(".config"))
}

/// The user's desktop, which has a translated name on many systems
/// (`~/Escritorio`, `~/Schreibtisch`): `XDG_DESKTOP_DIR` from
/// `user-dirs.dirs`, falling back to `~/Desktop`.
pub fn desktop_dir() -> Result<PathBuf> {
    let home = home_dir()?;
    let file = roaming_app_data()?.join("user-dirs.dirs");
    if let Ok(text) = std::fs::read_to_string(file) {
        if let Some(dir) = desktop_from_user_dirs(&text, &home) {
            return Ok(dir);
        }
    }
    Ok(home.join("Desktop"))
}

/// Reads `XDG_DESKTOP_DIR="$HOME/Escritorio"` out of `user-dirs.dirs`.
fn desktop_from_user_dirs(text: &str, home: &std::path::Path) -> Option<PathBuf> {
    let line = text
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("XDG_DESKTOP_DIR="))?;
    let value = line["XDG_DESKTOP_DIR=".len()..].trim_matches('"');
    if let Some(rest) = value.strip_prefix("$HOME") {
        let rest = rest.trim_start_matches('/');
        return Some(if rest.is_empty() {
            home.to_path_buf()
        } else {
            home.join(rest)
        });
    }
    value.starts_with('/').then(|| PathBuf::from(value))
}

/// Where menu entries go: `~/.local/share/applications`.
pub fn start_menu_programs_dir() -> Result<PathBuf> {
    Ok(local_app_data()?.join("applications"))
}

/// Directories an install must never be placed in.
pub fn protected_dirs() -> Vec<PathBuf> {
    ["/usr", "/bin", "/sbin", "/etc", "/boot", "/lib", "/opt"]
        .iter()
        .map(PathBuf::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn user_dirs_are_read() {
        let home = Path::new("/home/x");
        let text = "# comment\nXDG_DESKTOP_DIR=\"$HOME/Escritorio\"\nXDG_DOWNLOAD_DIR=\"$HOME/Descargas\"\n";
        assert_eq!(
            desktop_from_user_dirs(text, home),
            Some(PathBuf::from("/home/x/Escritorio"))
        );
        assert_eq!(
            desktop_from_user_dirs("XDG_DESKTOP_DIR=\"/data/desk\"", home),
            Some(PathBuf::from("/data/desk"))
        );
        assert_eq!(desktop_from_user_dirs("nothing", home), None);
    }
}
