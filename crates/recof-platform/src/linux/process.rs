//! Starting programs on Linux, and finding out what is running.
//!
//! What is running is read from `/proc`, the same place `ps` reads it
//! from, so no extra dependency is needed.

use std::path::{Path, PathBuf};

use crate::{PlatformError, Result};

/// Whether the Steam client is running.
///
/// Steam writes its pid to `steam.pid` next to its `~/.steam` links and
/// leaves it behind when it crashes, so the pid is confirmed in `/proc`.
/// Without the file, the process list is searched for the client itself.
pub fn is_steam_running() -> Result<bool> {
    if let Some(home) = std::env::var_os("HOME") {
        let pid_file = PathBuf::from(home).join(".steam").join("steam.pid");
        if let Ok(text) = std::fs::read_to_string(&pid_file) {
            if let Ok(pid) = text.trim().parse::<u32>() {
                if pid != 0 && process_name(pid).is_some_and(|name| is_steam_name(&name)) {
                    return Ok(true);
                }
            }
        }
    }
    Ok(processes()?.any(|pid| process_name(pid).is_some_and(|name| is_steam_name(&name))))
}

/// The names the Steam client runs under: `steam` for the client itself,
/// `steam-runtime-l` (cut to 15 characters by the kernel) for the
/// launcher script of the containerised client.
fn is_steam_name(name: &str) -> bool {
    name == "steam" || name == "steam-runtime-l"
}

/// Whether a process with this executable name is running.
///
/// Used to notice that the game is already open. A Windows program run
/// through Wine or Proton keeps its Windows file name in its command line,
/// so every argument is compared by its last path component, without case,
/// as Windows compares names.
pub fn is_running_by_name(name: &str) -> Result<bool> {
    let wanted = name.to_ascii_lowercase();
    for pid in processes()? {
        let Ok(bytes) = std::fs::read(format!("/proc/{pid}/cmdline")) else {
            continue;
        };
        // Only the first two arguments: the program, or the program Wine
        // was asked to run. A file name further on is just an argument.
        for argument in bytes.split(|byte| *byte == 0).take(2) {
            let text = String::from_utf8_lossy(argument);
            let last = text.rsplit(['/', '\\']).next().unwrap_or_default();
            if last.to_ascii_lowercase() == wanted {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// The pids in `/proc`.
fn processes() -> Result<impl Iterator<Item = u32>> {
    let entries = std::fs::read_dir("/proc").map_err(|error| PlatformError::Api {
        api: "/proc",
        detail: error.to_string(),
    })?;
    Ok(entries.filter_map(|entry| entry.ok()?.file_name().to_str()?.parse::<u32>().ok()))
}

/// The short name of a process, from `/proc/<pid>/comm`.
fn process_name(pid: u32) -> Option<String> {
    let text = std::fs::read_to_string(format!("/proc/{pid}/comm")).ok()?;
    Some(text.trim_end().to_owned())
}

pub fn spawn(program: &Path, args: &[String], working_dir: &Path) -> Result<u32> {
    spawn_with_env(program, args, &[], working_dir)
}

/// Starts a program with extra environment variables, without waiting for
/// it. The variables are added to the launcher's own environment.
pub fn spawn_with_env(
    program: &Path,
    args: &[String],
    env: &[(String, String)],
    working_dir: &Path,
) -> Result<u32> {
    let child = std::process::Command::new(program)
        .args(args)
        .envs(env.iter().map(|(key, value)| (key, value)))
        .current_dir(working_dir)
        .spawn()
        .map_err(|error| PlatformError::Api {
            api: "spawn",
            detail: format!("{}: {error}", program.display()),
        })?;
    Ok(child.id())
}

/// Opens a URL, a `steam://` link or a folder with the desktop's handler.
pub fn open_in_shell(target: &str) -> Result<()> {
    std::process::Command::new("xdg-open")
        .arg(target)
        .spawn()
        .map_err(|error| PlatformError::Api {
            api: "xdg-open",
            detail: format!("{target}: {error}"),
        })?;
    Ok(())
}

/// Marks a file as executable by its owner, group and others, keeping its
/// other bits. A file unpacked from a zip has no execute bit, and a
/// launcher that replaced itself with such a file could not start again.
pub fn make_executable(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let metadata = std::fs::metadata(path).map_err(|error| PlatformError::Api {
        api: "stat",
        detail: format!("{}: {error}", path.display()),
    })?;
    let mut permissions = metadata.permissions();
    permissions.set_mode(permissions.mode() | 0o755);
    std::fs::set_permissions(path, permissions).map_err(|error| PlatformError::Api {
        api: "chmod",
        detail: format!("{}: {error}", path.display()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_test_is_running() {
        let me = std::env::current_exe().unwrap();
        let name = me.file_name().unwrap().to_str().unwrap().to_owned();
        assert!(is_running_by_name(&name).unwrap());
        assert!(!is_running_by_name("no-such-program-recof.exe").unwrap());
    }

    #[test]
    fn steam_names() {
        assert!(is_steam_name("steam"));
        assert!(!is_steam_name("steamwebhelper"));
    }
}
