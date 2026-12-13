//! Free space on Linux, from `statvfs`.

use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::{DiskSpace, PlatformError, Result};

/// Free and total space of the file system holding `path`.
///
/// The path may not exist yet (a destination about to be created), so the
/// nearest existing parent is asked instead.
pub fn disk_space(path: &Path) -> Result<DiskSpace> {
    use std::os::unix::fs::MetadataExt;

    let at = existing(path);
    let stats = statvfs(at)?;
    let block = stats.f_frsize as u64;
    // Two paths are on the same volume when they are on the same device,
    // which is what the space check needs to know.
    let device = std::fs::metadata(at).map(|meta| meta.dev()).unwrap_or(0);
    Ok(DiskSpace {
        volume: format!("device {device}"),
        // f_bavail is what an unprivileged user may still write, which is
        // what the launcher can count on.
        available: stats.f_bavail as u64 * block,
        total: stats.f_blocks as u64 * block,
    })
}

pub fn volume_root(_path: &Path) -> Result<String> {
    Err(PlatformError::Unsupported("volume root"))
}

/// The file system's block size, which is what a file's size is rounded
/// up to on disk.
pub fn cluster_size(path: &Path) -> Result<u64> {
    let stats = statvfs(existing(path))?;
    Ok(if stats.f_bsize > 0 {
        stats.f_bsize as u64
    } else {
        4096
    })
}

fn existing(path: &Path) -> &Path {
    path.ancestors()
        .find(|ancestor| ancestor.exists())
        .unwrap_or(Path::new("/"))
}

fn statvfs(path: &Path) -> Result<libc::statvfs> {
    let c_path = CString::new(path.as_os_str().as_bytes()).map_err(|_| PlatformError::Api {
        api: "statvfs",
        detail: format!("{}: the path holds a NUL byte", path.display()),
    })?;
    // SAFETY: statvfs fills the struct it is given and reads a NUL
    // terminated path; both live for the whole call.
    let mut stats: libc::statvfs = unsafe { std::mem::zeroed() };
    let result = unsafe { libc::statvfs(c_path.as_ptr(), &mut stats) };
    if result != 0 {
        return Err(PlatformError::Api {
            api: "statvfs",
            detail: format!("{}: {}", path.display(), std::io::Error::last_os_error()),
        });
    }
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_folders_of_one_file_system_are_one_volume() {
        let temp = std::env::temp_dir();
        let a = disk_space(&temp).unwrap();
        let b = disk_space(&temp.join("not/there/yet")).unwrap();
        assert_eq!(a.volume, b.volume);
    }

    #[test]
    fn the_root_has_a_size() {
        let space = disk_space(Path::new("/")).unwrap();
        assert!(space.total > 0);
        assert!(cluster_size(Path::new("/does/not/exist/yet")).unwrap() > 0);
    }
}
