//! Local dates on Linux.
//!
//! Reading the time zone database is not in scope yet. The caller falls
//! back to the UTC date, which is at most a day off.

use crate::{PlatformError, Result};

pub fn local_date(_unix_seconds: i64) -> Result<(i32, u32, u32)> {
    Err(PlatformError::Unsupported("local_date"))
}
