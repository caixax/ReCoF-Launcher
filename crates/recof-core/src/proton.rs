//! Starting the Windows game through Proton, on Linux.
//!
//! The launcher builds the same command Steam builds for a Windows game:
//! the Steam Linux Runtime's entry point, which runs Proton's `proton`
//! script inside the runtime's container, which runs `cof.exe` under
//! Wine. Everything comes from the player's own Steam install (Proton and
//! the runtime are free Steam tools), so nothing is downloaded and the
//! game keeps its connection to the running Steam client.
//!
//! Proton builds are found in two places: Valve's, which Steam installs
//! into a library's `steamapps/common` like a game, and custom ones such as
//! GE-Proton in a `compatibilitytools.d` folder.

use std::path::{Path, PathBuf};

use crate::consts::{GAME_EXE, STEAM_APP_ID};
use crate::kv;
use crate::steam::SteamLayout;

/// Proton builds in the order they are recommended for ReCoF, by the name
/// Steam shows. Proton 11.0 first: Cry of Fear needs Proton 9 or newer for
/// the DLL override below, and Proton 11 runs 32 bit games without WoW64
/// unless asked to, which keeps old OpenGL games fast. GE-Proton11-18 is
/// left out on purpose: its author marked it broken.
pub const RECOMMENDED: &[&str] = &[
    "Proton 11.0",
    "Proton 10.0",
    "GE-Proton11-17",
    "Proton - Experimental",
];

/// Steam app id of Proton 11.0, offered when no Proton is installed.
pub const RECOMMENDED_APP_ID: u32 = 4_628_710;

/// Wine has to load ReCoF's own `opengl32.dll` from the game folder, not
/// its builtin one: the renderer needs the wrapper's stencil and alpha
/// bits, and without it the flashlight, the phone light and the dynamic
/// lights are gone and the console says the custom renderer is disabled.
pub const DLL_OVERRIDES: &str = "opengl32=n,b";

/// One Proton build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtonBuild {
    /// The name Steam shows, which is also what the settings remember.
    pub name: String,
    /// The folder holding the `proton` script.
    pub dir: PathBuf,
    /// The Steam app id of the runtime this build runs in, if any.
    pub runtime_app_id: Option<u32>,
    /// Whether it came from `compatibilitytools.d` rather than Steam.
    pub custom: bool,
}

impl ProtonBuild {
    pub fn script(&self) -> PathBuf {
        self.dir.join("proton")
    }

    /// Whether this is one of the recommended builds, and which.
    pub fn rank(&self) -> Option<usize> {
        RECOMMENDED.iter().position(|name| *name == self.name)
    }

    /// GE-Proton and Proton-CachyOS carry a bridge that passes Discord's
    /// Rich Presence from the game to the Discord client.
    pub fn has_discord_bridge(&self) -> bool {
        let name = self.name.to_ascii_lowercase();
        name.starts_with("ge-proton") || name.contains("cachyos")
    }
}

/// Every Proton build found, recommended ones first in their order, then
/// the rest by name.
pub fn find_builds(layout: &SteamLayout) -> Vec<ProtonBuild> {
    let mut builds = Vec::new();

    for library in &layout.libraries {
        let common = library.join("steamapps").join("common");
        let Ok(entries) = std::fs::read_dir(&common) else {
            continue;
        };
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.join("proton").is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            push(&mut builds, build_at(dir, name, false));
        }
    }

    for tools in compatibility_tool_dirs(&layout.steam_path) {
        let Ok(entries) = std::fs::read_dir(&tools) else {
            continue;
        };
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.join("proton").is_file() {
                continue;
            }
            let name = std::fs::read_to_string(dir.join("compatibilitytool.vdf"))
                .ok()
                .and_then(|text| display_name(&text))
                .unwrap_or_else(|| entry.file_name().to_string_lossy().into_owned());
            push(&mut builds, build_at(dir, name, true));
        }
    }

    builds.sort_by(|left, right| match (left.rank(), right.rank()) {
        (Some(a), Some(b)) => a.cmp(&b),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => left.name.cmp(&right.name),
    });
    builds
}

fn push(builds: &mut Vec<ProtonBuild>, build: ProtonBuild) {
    if !builds.iter().any(|known| known.name == build.name) {
        builds.push(build);
    }
}

fn build_at(dir: PathBuf, name: String, custom: bool) -> ProtonBuild {
    let runtime_app_id = std::fs::read_to_string(dir.join("toolmanifest.vdf"))
        .ok()
        .and_then(|text| required_runtime(&text));
    ProtonBuild {
        name,
        dir,
        runtime_app_id,
        custom,
    }
}

/// The folders custom compatibility tools are installed in.
fn compatibility_tool_dirs(steam_root: &Path) -> Vec<PathBuf> {
    let mut dirs = vec![steam_root.join("compatibilitytools.d")];
    if let Some(extra) = std::env::var_os("STEAM_EXTRA_COMPAT_TOOLS_PATHS") {
        dirs.extend(std::env::split_paths(&extra));
    }
    dirs.push(PathBuf::from("/usr/share/steam/compatibilitytools.d"));
    dirs.push(PathBuf::from("/usr/local/share/steam/compatibilitytools.d"));
    dirs
}

/// `require_tool_appid` from a `toolmanifest.vdf`.
pub fn required_runtime(text: &str) -> Option<u32> {
    let root = kv::parse(text).ok()?;
    let manifest = root
        .get_object("manifest")
        .or_else(|| root.iter().find_map(|(_, value)| value.as_object()))?;
    manifest
        .get_u64("require_tool_appid")
        .and_then(|id| u32::try_from(id).ok())
}

/// The `display_name` of the one tool a `compatibilitytool.vdf` declares.
pub fn display_name(text: &str) -> Option<String> {
    let root = kv::parse(text).ok()?;
    let tools = root
        .get_object("compatibilitytools")?
        .get_object("compat_tools")?;
    let name = tools.iter().find_map(|(_, value)| {
        value
            .as_object()?
            .get_str("display_name")
            .map(str::to_owned)
    });
    name
}

/// The folder of a Steam tool installed in any library, by app id: the
/// Steam Linux Runtime a Proton build asks for.
pub fn find_tool(layout: &SteamLayout, app_id: u32) -> Option<PathBuf> {
    for library in &layout.libraries {
        let steamapps = library.join("steamapps");
        let Ok(text) = std::fs::read_to_string(steamapps.join(format!("appmanifest_{app_id}.acf")))
        else {
            continue;
        };
        let Ok(root) = kv::parse(&text) else {
            continue;
        };
        let installdir = root
            .get_object("AppState")
            .and_then(|state| state.get_str("installdir"))
            .map(str::to_owned);
        if let Some(installdir) = installdir {
            let dir = steamapps.join("common").join(installdir);
            if dir.join("_v2-entry-point").is_file() {
                return Some(dir);
            }
        }
    }
    None
}

/// The build to use: the one the player chose if it is still there,
/// otherwise the first recommended one, otherwise any.
pub fn choose<'a>(builds: &'a [ProtonBuild], chosen: Option<&str>) -> Option<&'a ProtonBuild> {
    if let Some(name) = chosen.filter(|name| !name.is_empty()) {
        if let Some(build) = builds.iter().find(|build| build.name == name) {
            return Some(build);
        }
        log::warn!("the chosen Proton build {name} is gone, using the recommended one");
    }
    builds.first()
}

/// Everything needed to start the game through Proton.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
}

/// What the command is built from.
#[derive(Debug, Clone)]
pub struct Request<'a> {
    pub build: &'a ProtonBuild,
    /// The runtime folder, when the build asks for one.
    pub runtime: Option<&'a Path>,
    pub steam_root: &'a Path,
    /// `STEAM_COMPAT_DATA_PATH`: Proton makes its Wine prefix inside.
    pub compat_data: &'a Path,
    pub install_root: &'a Path,
    /// The game's own arguments.
    pub game_args: &'a [String],
    pub proton_log: bool,
    pub discord_bridge: bool,
    /// `KEY=VALUE` lines the player added.
    pub extra_env: &'a str,
}

/// Builds the command, the way Steam starts a Windows game.
pub fn command(request: &Request<'_>) -> Command {
    let exe = request.install_root.join(GAME_EXE);
    let mut proton_args = vec![
        request.build.script().display().to_string(),
        "waitforexitandrun".to_owned(),
        exe.display().to_string(),
    ];
    proton_args.extend(request.game_args.iter().cloned());

    let (program, args) = match request.runtime {
        Some(runtime) => {
            let mut args = vec!["--verb=waitforexitandrun".to_owned(), "--".to_owned()];
            args.extend(proton_args);
            (runtime.join("_v2-entry-point"), args)
        }
        None => {
            let script = PathBuf::from(proton_args.remove(0));
            (script, proton_args)
        }
    };

    let app_id = STEAM_APP_ID.to_string();
    let overrides = match std::env::var("WINEDLLOVERRIDES") {
        Ok(existing) if !existing.trim().is_empty() => format!("{DLL_OVERRIDES};{existing}"),
        _ => DLL_OVERRIDES.to_owned(),
    };
    let mut env = vec![
        (
            "STEAM_COMPAT_DATA_PATH".to_owned(),
            request.compat_data.display().to_string(),
        ),
        (
            "STEAM_COMPAT_CLIENT_INSTALL_PATH".to_owned(),
            request.steam_root.display().to_string(),
        ),
        (
            "STEAM_COMPAT_INSTALL_PATH".to_owned(),
            request.install_root.display().to_string(),
        ),
        // The container only sees what it is told about besides the home
        // folder: Proton itself, the copy and the prefix.
        (
            "STEAM_COMPAT_TOOL_PATHS".to_owned(),
            request.build.dir.display().to_string(),
        ),
        (
            "STEAM_COMPAT_MOUNTS".to_owned(),
            format!(
                "{}:{}",
                request.install_root.display(),
                request.compat_data.display()
            ),
        ),
        ("SteamAppId".to_owned(), app_id.clone()),
        ("SteamGameId".to_owned(), app_id),
        ("WINEDLLOVERRIDES".to_owned(), overrides),
    ];
    if request.proton_log {
        env.push(("PROTON_LOG".to_owned(), "1".to_owned()));
        env.push((
            "PROTON_LOG_DIR".to_owned(),
            request.compat_data.display().to_string(),
        ));
    }
    if request.discord_bridge && request.build.has_discord_bridge() {
        env.push(("PROTON_DISCORD_BRIDGE".to_owned(), "1".to_owned()));
    }
    for (key, value) in parse_env(request.extra_env) {
        env.retain(|(known, _)| *known != key);
        env.push((key, value));
    }

    Command { program, args, env }
}

/// `KEY=VALUE` pairs, one per line or separated by spaces. Anything that
/// is not a plain name followed by `=` is skipped.
pub fn parse_env(text: &str) -> Vec<(String, String)> {
    text.split_whitespace()
        .filter_map(|pair| {
            let (key, value) = pair.split_once('=')?;
            let valid = !key.is_empty()
                && key
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric() || character == '_')
                && !key.starts_with(|character: char| character.is_ascii_digit());
            valid.then(|| (key.to_owned(), value.to_owned()))
        })
        .collect()
}

/// The command as one line, for the log and the "command line" preview.
pub fn preview(command: &Command) -> String {
    let mut line: Vec<String> = command
        .env
        .iter()
        .map(|(key, value)| format!("{key}={}", quote(value)))
        .collect();
    line.push(quote(&command.program.display().to_string()));
    line.extend(command.args.iter().map(|arg| quote(arg)));
    line.join(" ")
}

fn quote(text: &str) -> String {
    if !text.is_empty()
        && text
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "/._-=:,+".contains(character))
    {
        text.to_owned()
    } else {
        format!("'{}'", text.replace('\'', "'\\''"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOOLMANIFEST: &str = r#""manifest"
{
  "version" "2"
  "commandline" "/proton %verb%"
  "require_tool_appid" "4183110"
  "use_sessions" "1"
  "compatmanager_layer_name" "proton"
}"#;

    const COMPATIBILITYTOOL: &str = r#""compatibilitytools"
{
  "compat_tools"
  {
    "GE-Proton11-17"
    {
      "install_path" "."
      "display_name" "GE-Proton11-17"
      "from_oslist"  "windows"
      "to_oslist"    "linux"
    }
  }
}"#;

    #[test]
    fn manifests_are_read() {
        assert_eq!(required_runtime(TOOLMANIFEST), Some(4_183_110));
        assert_eq!(
            display_name(COMPATIBILITYTOOL).as_deref(),
            Some("GE-Proton11-17")
        );
    }

    fn build(name: &str) -> ProtonBuild {
        ProtonBuild {
            name: name.to_owned(),
            dir: PathBuf::from(format!("/steam/common/{name}")),
            runtime_app_id: Some(4_183_110),
            custom: false,
        }
    }

    #[test]
    fn the_chosen_build_wins_while_it_exists() {
        let builds = vec![build("Proton 11.0"), build("GE-Proton11-17")];
        assert_eq!(
            choose(&builds, Some("GE-Proton11-17")).unwrap().name,
            "GE-Proton11-17"
        );
        assert_eq!(
            choose(&builds, Some("Proton 8.0")).unwrap().name,
            "Proton 11.0"
        );
        assert_eq!(choose(&builds, None).unwrap().name, "Proton 11.0");
        assert!(choose(&[], None).is_none());
    }

    // The paths are Linux ones, which only join the Linux way on Linux.
    #[cfg(unix)]
    #[test]
    fn the_command_is_the_one_steam_builds() {
        let proton = build("Proton 11.0");
        let runtime = PathBuf::from("/steam/common/SteamLinuxRuntime_4");
        let args = vec!["-game".to_owned(), "cryoffear".to_owned()];
        let command = command(&Request {
            build: &proton,
            runtime: Some(&runtime),
            steam_root: Path::new("/home/x/.local/share/Steam"),
            compat_data: Path::new("/home/x/.local/share/ReCoF Launcher/proton"),
            install_root: Path::new("/home/x/Games/ReCoF"),
            game_args: &args,
            proton_log: false,
            discord_bridge: true,
            extra_env: "DXVK_HUD=1 not-a-pair 1BAD=x",
        });
        assert_eq!(command.program, runtime.join("_v2-entry-point"));
        assert_eq!(
            command.args,
            vec![
                "--verb=waitforexitandrun",
                "--",
                "/steam/common/Proton 11.0/proton",
                "waitforexitandrun",
                "/home/x/Games/ReCoF/cof.exe",
                "-game",
                "cryoffear",
            ]
        );
        let get = |key: &str| {
            command
                .env
                .iter()
                .find(|(known, _)| known == key)
                .map(|(_, value)| value.clone())
        };
        assert_eq!(get("SteamAppId").as_deref(), Some("223710"));
        assert!(get("WINEDLLOVERRIDES").unwrap().starts_with("opengl32=n,b"));
        assert_eq!(get("DXVK_HUD").as_deref(), Some("1"));
        assert_eq!(get("1BAD"), None);
        // Valve's Proton has no Discord bridge to switch on.
        assert_eq!(get("PROTON_DISCORD_BRIDGE"), None);
    }

    #[test]
    fn ge_proton_has_the_bridge() {
        assert!(build("GE-Proton11-17").has_discord_bridge());
        assert!(!build("Proton 11.0").has_discord_bridge());
    }
}
