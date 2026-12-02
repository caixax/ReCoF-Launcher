//! Windows backend.

mod disk;
mod display;
mod paths;
mod process;
mod registry;
mod security;
mod shortcut;
mod time;

pub use disk::{cluster_size, disk_space, volume_root};
pub use display::{current_display_mode, display_modes};
pub use paths::{
    desktop_dir, local_app_data, protected_dirs, roaming_app_data, start_menu_programs_dir,
};
pub use process::{is_running_by_name, is_steam_running, open_in_shell, spawn};
pub use registry::{read_string, read_u32, RegRoot};
pub use security::{
    add_defender_exclusions, defender_exclusion_allowed, defender_realtime_on,
    smart_app_control_enforcing,
};
pub use shortcut::{create_shortcut, Shortcut};
pub use time::local_date;

/// Name of the platform, for logs and the bug report.
pub const PLATFORM_NAME: &str = "windows";
