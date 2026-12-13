//! Desktop entries on Linux.
//!
//! A `.desktop` file is the Linux shortcut: on the desktop it is an icon
//! (some desktops ask once whether to trust it), in
//! `~/.local/share/applications` it is a menu entry.

use std::path::Path;

use crate::{PlatformError, Result};

#[derive(Debug, Clone)]
pub struct Shortcut<'a> {
    pub link_path: &'a Path,
    pub target: &'a Path,
    pub working_dir: &'a Path,
    pub arguments: &'a str,
    pub description: &'a str,
}

/// The file name a shortcut called `name` gets.
pub fn shortcut_file_name(name: &str) -> String {
    format!("{name}.desktop")
}

pub fn create_shortcut(shortcut: &Shortcut<'_>) -> Result<()> {
    let text = desktop_entry(shortcut);
    if let Some(parent) = shortcut.link_path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| PlatformError::Api {
            api: "mkdir",
            detail: format!("{}: {error}", parent.display()),
        })?;
    }
    std::fs::write(shortcut.link_path, text).map_err(|error| PlatformError::Api {
        api: "write",
        detail: format!("{}: {error}", shortcut.link_path.display()),
    })?;
    // A desktop entry on the desktop only starts when it is executable.
    crate::make_executable(shortcut.link_path)
}

fn desktop_entry(shortcut: &Shortcut<'_>) -> String {
    let mut exec = quote(&shortcut.target.display().to_string());
    if !shortcut.arguments.trim().is_empty() {
        exec.push(' ');
        exec.push_str(shortcut.arguments.trim());
    }
    format!(
        "[Desktop Entry]\nType=Application\nName={name}\nComment={name}\nExec={exec}\nPath={dir}\nIcon=recof-launcher\nTerminal=false\nCategories=Game;\n",
        name = shortcut.description,
        dir = shortcut.working_dir.display(),
    )
}

/// Quotes an `Exec` argument as the desktop entry specification asks:
/// double quotes, with `"`, `` ` ``, `$` and `\` escaped by a backslash.
fn quote(argument: &str) -> String {
    let mut quoted = String::from("\"");
    for character in argument.chars() {
        if matches!(character, '"' | '`' | '$' | '\\') {
            quoted.push('\\');
        }
        quoted.push(character);
    }
    quoted.push('"');
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_with_a_space_in_the_path() {
        let entry = desktop_entry(&Shortcut {
            link_path: Path::new("/tmp/x.desktop"),
            target: Path::new("/home/x/My Games/ReCoF-Launcher"),
            working_dir: Path::new("/home/x/My Games"),
            arguments: "--play",
            description: "ReCoF",
        });
        assert!(entry.contains("Exec=\"/home/x/My Games/ReCoF-Launcher\" --play\n"));
        assert!(entry.contains("Name=ReCoF\n"));
    }
}
