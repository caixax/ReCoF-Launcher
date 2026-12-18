//! Where the Steam client lives on Linux.
//!
//! There is no registry: the client keeps links in `~/.steam` that point
//! at its real folder, and the Flatpak and Snap packages keep it inside
//! their own sandbox folders. Every place that holds a `steamapps` folder
//! is returned, resolved through its links and without repeats, the
//! native client first.

use std::path::{Path, PathBuf};

/// Every Steam client folder found, most likely first.
pub fn steam_roots() -> Vec<PathBuf> {
    let Ok(home) = crate::home_dir() else {
        return Vec::new();
    };
    let data_home = crate::local_app_data().unwrap_or_else(|_| home.join(".local/share"));
    let roots = roots_under(&home, &data_home);
    log::debug!("Steam folders found: {roots:?}");
    roots
}

fn roots_under(home: &Path, data_home: &Path) -> Vec<PathBuf> {
    let candidates = [
        home.join(".steam/root"),
        home.join(".steam/steam"),
        data_home.join("Steam"),
        home.join(".local/share/Steam"),
        home.join(".var/app/com.valvesoftware.Steam/data/Steam"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        home.join("snap/steam/common/.local/share/Steam"),
        home.join("snap/steam/common/.steam/steam"),
    ];

    let mut found: Vec<PathBuf> = Vec::new();
    for candidate in candidates {
        if !candidate.join("steamapps").is_dir() {
            continue;
        }
        let real = std::fs::canonicalize(&candidate).unwrap_or(candidate);
        if !found.contains(&real) {
            found.push(real);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_to_the_same_folder_count_once() {
        let home = std::env::temp_dir().join(format!("recof-steam-{}", std::process::id()));
        let real = home.join(".local/share/Steam");
        std::fs::create_dir_all(real.join("steamapps")).unwrap();
        std::fs::create_dir_all(home.join(".steam")).unwrap();
        std::os::unix::fs::symlink(&real, home.join(".steam/root")).unwrap();
        std::os::unix::fs::symlink(&real, home.join(".steam/steam")).unwrap();

        let roots = roots_under(&home, &home.join(".local/share"));
        assert_eq!(roots, vec![std::fs::canonicalize(&real).unwrap()]);
        std::fs::remove_dir_all(&home).unwrap();
    }
}
