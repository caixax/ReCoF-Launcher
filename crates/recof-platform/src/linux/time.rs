//! Local dates on Linux.
//!
//! The C library knows the time zone (`TZ`, `/etc/localtime`) and its
//! daylight saving rules for any date, so it is asked rather than guessed.

use crate::{PlatformError, Result};

/// The local year, month and day of a Unix time in seconds, with the time
/// zone rules that applied on that date.
pub fn local_date(unix_seconds: i64) -> Result<(i32, u32, u32)> {
    let time = unix_seconds as libc::time_t;
    // SAFETY: localtime_r reads the time and fills the struct it is given;
    // both live for the whole call, and it is the thread safe variant.
    let mut parts: libc::tm = unsafe { std::mem::zeroed() };
    let result = unsafe { libc::localtime_r(&time, &mut parts) };
    if result.is_null() {
        return Err(PlatformError::Api {
            api: "localtime_r",
            detail: format!("{unix_seconds} is out of range"),
        });
    }
    Ok((
        parts.tm_year + 1900,
        (parts.tm_mon + 1) as u32,
        parts.tm_mday as u32,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_in_2026() {
        // 2026-12-02 noon UTC is the same day in every time zone.
        assert_eq!(local_date(1_796_212_800).unwrap(), (2026, 12, 2));
    }
}
