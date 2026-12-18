//! Linux backend.
//!
//! The launcher runs natively on Linux and starts the Windows game through
//! Proton. What has an obvious answer here is implemented; Windows only
//! features (the registry, Smart App Control, Windows Security) answer
//! "not there" so their callers carry on.

mod disk;
mod display;
mod paths;
mod process;
mod registry;
mod security;
mod shortcut;
mod steam;
mod time;

pub use disk::{cluster_size, disk_space, volume_root};
pub use display::{current_display_mode, display_modes};
pub use paths::{
    desktop_dir, home_dir, local_app_data, protected_dirs, roaming_app_data,
    start_menu_programs_dir,
};
pub use process::{
    is_running_by_name, is_steam_running, make_executable, open_in_shell, spawn, spawn_with_env,
};
pub use registry::{read_string, read_u32, RegRoot};
pub use security::{
    add_defender_exclusions, defender_exclusion_allowed, defender_realtime_on,
    smart_app_control_enforcing,
};
pub use shortcut::{create_shortcut, shortcut_file_name, Shortcut};
pub use steam::steam_roots;
pub use time::local_date;

pub const PLATFORM_NAME: &str = "linux";

/// Whether the Windows game has to be started through a compatibility
/// layer (Proton) here.
pub const GAME_NEEDS_PROTON: bool = true;
