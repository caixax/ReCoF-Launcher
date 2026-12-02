//! Local dates.
//!
//! The achievements page says on which day something was unlocked, and a
//! day is the player's own, not UTC's. Windows knows the time zone and its
//! daylight saving rules for any date, so it is asked rather than guessed.

use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};

use crate::{PlatformError, Result};

/// Seconds from 1601-01-01, where `FILETIME` counts from, to 1970-01-01.
const UNIX_TO_FILETIME: i64 = 11_644_473_600;

/// The local year, month and day of a Unix time in seconds, with the time
/// zone rules that applied on that date.
pub fn local_date(unix_seconds: i64) -> Result<(i32, u32, u32)> {
    let ticks = unix_seconds
        .checked_add(UNIX_TO_FILETIME)
        .filter(|seconds| *seconds >= 0)
        .and_then(|seconds| seconds.checked_mul(10_000_000))
        .ok_or(PlatformError::Api {
            api: "FileTimeToSystemTime",
            detail: format!("{unix_seconds} is out of range"),
        })? as u64;
    let file_time = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };

    let mut universal = SYSTEMTIME::default();
    let mut local = SYSTEMTIME::default();
    // SAFETY: both pointers are to locals that live through the calls, and
    // no time zone means the one the system is set to.
    unsafe {
        FileTimeToSystemTime(&file_time, &mut universal).map_err(|error| PlatformError::Api {
            api: "FileTimeToSystemTime",
            detail: error.to_string(),
        })?;
        SystemTimeToTzSpecificLocalTime(None, &universal, &mut local).map_err(|error| {
            PlatformError::Api {
                api: "SystemTimeToTzSpecificLocalTime",
                detail: error.to_string(),
            }
        })?;
    }
    Ok((
        i32::from(local.wYear),
        u32::from(local.wMonth),
        u32::from(local.wDay),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_is_within_a_day_of_utc() {
        // 2024-02-29T12:00:00Z: noon UTC is the same day everywhere from
        // UTC-12 to UTC+11, and the next day in the zones beyond.
        let date = local_date(1_709_208_000).unwrap();
        assert!(date == (2024, 2, 29) || date == (2024, 3, 1), "{date:?}");
    }

    #[test]
    fn a_time_before_1601_is_refused_rather_than_wrapped() {
        assert!(local_date(-UNIX_TO_FILETIME - 1).is_err());
        assert!(local_date(i64::MAX).is_err());
    }
}
