//! Starting the game.
//!
//! ReCoF is started by running the copy's own `cof.exe` directly, with the
//! working directory at the root of the copy; on Linux through Proton (see
//! [`crate::proton`]). Retail Cry of Fear is left to Steam.

pub mod args;
pub mod cvars;
pub mod server;

use std::path::{Path, PathBuf};

pub use args::{build, preview, CvarArg, MAX_COMMAND_LINE};
pub use cvars::{saved_values, Cvar, CvarFile, CvarKind};
pub use server::server_address;

use crate::consts::{GAME_EXE, SMART_APP_CONTROL_URL, VANILLA_LAUNCH_URL};
use crate::paths::AppPaths;
use crate::proton::{self, ProtonBuild};
use crate::settings::LaunchSettings;
use crate::steam::SteamLayout;
use crate::{Error, Result};

/// Name of the game process, for noticing that it is already running.
pub const GAME_PROCESS: &str = "cof.exe";

/// Why the game cannot be started, or a warning about starting it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchProblem {
    /// Steam is not running. The game works through Steam while it runs,
    /// so this is a warning rather than a refusal.
    SteamNotRunning,
    /// The game is already open.
    AlreadyRunning,
    /// There is no cof.exe where there should be.
    MissingExe,
    /// Windows Smart App Control is on: it refuses ReCoF's unsigned DLLs,
    /// so the game would stop with a "Bad Image" box. A warning, since the
    /// user may know better (and signed builds will not trip it).
    SmartAppControl,
    /// Linux: no Proton build is installed, so the game cannot start.
    NoProton,
    /// Linux: the Proton build needs a Steam Linux Runtime (this Steam app
    /// id) that is not installed.
    NoRuntime(u32),
}

impl LaunchProblem {
    pub fn message_id(&self) -> &'static str {
        match self {
            LaunchProblem::SteamNotRunning => "launch-steam-not-running",
            LaunchProblem::AlreadyRunning => "launch-already-running",
            LaunchProblem::MissingExe => "err-no-game-exe",
            LaunchProblem::SmartAppControl => "launch-sac",
            LaunchProblem::NoProton => "launch-no-proton",
            LaunchProblem::NoRuntime(_) => "launch-no-runtime",
        }
    }

    /// The Steam tool that would solve this problem, if one would.
    pub fn steam_app_to_install(&self) -> Option<u32> {
        match self {
            LaunchProblem::NoProton => Some(proton::RECOMMENDED_APP_ID),
            LaunchProblem::NoRuntime(app_id) => Some(*app_id),
            _ => None,
        }
    }

    /// Whether the user may go ahead anyway.
    pub fn is_only_a_warning(&self) -> bool {
        matches!(
            self,
            LaunchProblem::SteamNotRunning | LaunchProblem::SmartAppControl
        )
    }
}

/// Everything worth saying before the play button is pressed.
pub fn check(install_root: &Path, settings: &LaunchSettings) -> Vec<LaunchProblem> {
    let mut problems = Vec::new();

    if !install_root.join(GAME_EXE).is_file() {
        problems.push(LaunchProblem::MissingExe);
    }
    if recof_platform::GAME_NEEDS_PROTON {
        match proton_setup(settings) {
            Ok(_) => {}
            Err(Error::NoProtonRuntime(app_id)) => problems.push(LaunchProblem::NoRuntime(app_id)),
            Err(_) => problems.push(LaunchProblem::NoProton),
        }
    }
    // A platform that cannot answer is not a reason to refuse.
    if matches!(recof_platform::is_steam_running(), Ok(false)) {
        problems.push(LaunchProblem::SteamNotRunning);
    }
    if matches!(recof_platform::is_running_by_name(GAME_PROCESS), Ok(true)) {
        problems.push(LaunchProblem::AlreadyRunning);
    }
    if matches!(recof_platform::smart_app_control_enforcing(), Ok(true)) {
        log::warn!("Smart App Control is on: Windows blocks unsigned DLLs such as ReCoF's");
        problems.push(LaunchProblem::SmartAppControl);
    }
    problems
}

/// Starts ReCoF from a copy.
///
/// The working directory is the root of the copy, which is what the engine
/// expects: `-basedir cryoffear` is relative to it.
pub fn play_recof(
    install_root: &Path,
    settings: &LaunchSettings,
    cvars: &[CvarArg],
) -> Result<u32> {
    let exe = install_root.join(GAME_EXE);
    if !exe.is_file() {
        return Err(Error::NoGameExe(install_root.to_path_buf()));
    }

    let arguments = build(settings, cvars);
    let line = preview(&exe.display().to_string(), &arguments);
    if line.len() > MAX_COMMAND_LINE {
        return Err(Error::CommandLineTooLong { length: line.len() });
    }
    // The engine reads config.cfg after the command line, so an option the
    // game saved there goes in there too. Failing to write it is not a
    // reason to refuse to play.
    match cvars::write_saved(install_root, cvars) {
        Ok(0) => {}
        Ok(count) => log::info!("{count} options in config.cfg set to the launcher's values"),
        Err(error) => log::warn!("config.cfg was not updated, saved options may win: {error}"),
    }
    if recof_platform::GAME_NEEDS_PROTON {
        return play_through_proton(install_root, settings, &arguments);
    }
    log::info!("starting {line}");
    Ok(recof_platform::spawn(&exe, &arguments, install_root)?)
}

/// The Steam layout, the Proton build and its runtime the game would
/// start with.
#[derive(Debug, Clone)]
pub struct ProtonSetup {
    pub layout: SteamLayout,
    pub build: ProtonBuild,
    pub runtime: Option<PathBuf>,
}

/// Finds Steam, the Proton build to use and the runtime it asks for.
pub fn proton_setup(settings: &LaunchSettings) -> Result<ProtonSetup> {
    let steam = crate::steam::steam_path()?.ok_or(Error::NoProton)?;
    let layout = crate::steam::libraries(&steam)?;
    let builds = proton::find_builds(&layout);
    let build = proton::choose(&builds, Some(&settings.proton))
        .cloned()
        .ok_or(Error::NoProton)?;
    let runtime = match build.runtime_app_id {
        Some(app_id) => {
            Some(proton::find_tool(&layout, app_id).ok_or(Error::NoProtonRuntime(app_id))?)
        }
        None => None,
    };
    Ok(ProtonSetup {
        layout,
        build,
        runtime,
    })
}

/// Linux: starts `cof.exe` through Proton, the way Steam would.
fn play_through_proton(
    install_root: &Path,
    settings: &LaunchSettings,
    arguments: &[String],
) -> Result<u32> {
    let setup = proton_setup(settings)?;
    let paths = AppPaths::discover()?;
    let compat_data = paths.proton_dir();
    std::fs::create_dir_all(&compat_data).map_err(|error| Error::io(&compat_data, error))?;

    let command = proton::command(&proton::Request {
        build: &setup.build,
        runtime: setup.runtime.as_deref(),
        steam_root: &setup.layout.steam_path,
        compat_data: &compat_data,
        install_root,
        game_args: arguments,
        proton_log: settings.proton_log,
        discord_bridge: settings.discord_bridge,
        extra_env: &settings.proton_env,
    });
    log::info!(
        "starting through {}: {}",
        setup.build.name,
        proton::preview(&command)
    );
    Ok(recof_platform::spawn_with_env(
        &command.program,
        &command.args,
        &command.env,
        install_root,
    )?)
}

/// Starts retail Cry of Fear through Steam.
pub fn play_vanilla() -> Result<()> {
    log::info!("opening {VANILLA_LAUNCH_URL}");
    Ok(recof_platform::open_in_shell(VANILLA_LAUNCH_URL)?)
}

/// Opens Windows Security at the Smart App Control settings.
pub fn open_smart_app_control() -> Result<()> {
    Ok(recof_platform::open_in_shell(SMART_APP_CONTROL_URL)?)
}

/// Opens the Steam client.
pub fn open_steam() -> Result<()> {
    Ok(recof_platform::open_in_shell("steam://open/main")?)
}

/// The resolutions to offer, from the display rather than from a list.
pub fn available_resolutions() -> Vec<recof_platform::DisplayMode> {
    recof_platform::display_modes().unwrap_or_else(|error| {
        log::warn!("the display modes could not be read: {error}");
        Vec::new()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_without_the_game_is_refused() {
        let empty = std::env::temp_dir().join("recof-launch-empty");
        let _ = std::fs::remove_dir_all(&empty);
        std::fs::create_dir_all(&empty).unwrap();

        let problems = check(&empty, &LaunchSettings::default());
        assert!(problems.contains(&LaunchProblem::MissingExe));
        assert!(!LaunchProblem::MissingExe.is_only_a_warning());

        let outcome = play_recof(&empty, &LaunchSettings::default(), &[]);
        assert!(matches!(outcome, Err(Error::NoGameExe(_))));

        std::fs::remove_dir_all(&empty).unwrap();
    }

    #[test]
    fn a_command_line_the_engine_would_overrun_on_is_refused() {
        let copy = std::env::temp_dir().join("recof-launch-long");
        let _ = std::fs::remove_dir_all(&copy);
        std::fs::create_dir_all(&copy).unwrap();
        std::fs::write(copy.join(GAME_EXE), b"not really the game").unwrap();

        let settings = LaunchSettings {
            extra_args: "-x ".repeat(400),
            ..LaunchSettings::default()
        };
        let outcome = play_recof(&copy, &settings, &[]);
        assert!(
            matches!(outcome, Err(Error::CommandLineTooLong { length }) if length > MAX_COMMAND_LINE),
            "{outcome:?}"
        );

        std::fs::remove_dir_all(&copy).unwrap();
    }

    #[test]
    fn steam_not_running_is_a_warning_and_not_a_refusal() {
        assert!(LaunchProblem::SteamNotRunning.is_only_a_warning());
        assert!(LaunchProblem::SmartAppControl.is_only_a_warning());
        assert!(!LaunchProblem::AlreadyRunning.is_only_a_warning());
    }

    #[test]
    fn every_problem_has_a_message() {
        for problem in [
            LaunchProblem::SteamNotRunning,
            LaunchProblem::AlreadyRunning,
            LaunchProblem::MissingExe,
            LaunchProblem::SmartAppControl,
        ] {
            assert!(
                problem.message_id().starts_with("launch-")
                    || problem.message_id().starts_with("err-")
            );
        }
    }

    #[test]
    fn asking_the_display_for_modes_never_fails() {
        // On a machine with no display this is empty, which the options
        // screen handles as "whatever the game decides".
        let _ = available_resolutions();
    }
}
