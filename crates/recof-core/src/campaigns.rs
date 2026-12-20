//! Custom campaigns: the ones in the game, installing one from a zip into
//! a folder of its own, and removing one.
//!
//! ReCoF (since 0.2.7) runs a campaign from `cryoffear/custom/<folder>/`,
//! laid out like `cryoffear/`, so its files never mix with the game's or
//! another campaign's. The old way, a campaign extracted into `cryoffear/`
//! with its `.custom` file in `cryoffear/maps/`, still plays; such a one
//! is listed but not removed, because its files cannot be told apart from
//! the game's. The game's guide is the repository's `docs/campaigns.md`.
//!
//! A campaign is the player's own content, not one of the release's files,
//! so it does not go through the install journal: it is written into a
//! hidden `custom/.installing-<folder>` and renamed into place only when
//! every file is there, so a campaign is either complete or not listed.

use std::io::Read;
use std::path::{Path, PathBuf};

use crate::consts::GAME_DIR;
use crate::error::{Error, IoResultExt, Result};

/// The folder of the campaigns, inside the game folder.
pub const CUSTOM_DIR: &str = "custom";

/// The campaigns the game itself ships in `cryoffear/maps`.
const GAME_CAMPAIGNS: [&str; 3] = ["cc2", "communitysdk", "rumpelsdk"];

/// File types a campaign is made of. Anything else in a zip (programs,
/// libraries, configuration files the game would run) is left out.
const CONTENT: [&str; 28] = [
    "bsp", "mdl", "spr", "wav", "mp3", "ogg", "tga", "bmp", "png", "jpg", "jpeg", "wad", "txt",
    "res", "custom", "as", "lst", "rmf", "jmf", "map", "fgd", "avi", "wmv", "md", "pdf", "rtf",
    "nfo", "ttf",
];

/// Where a campaign is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// In `cryoffear/custom/<folder>`: can be removed.
    Folder(String),
    /// Extracted into `cryoffear/` the old way.
    Loose,
    /// One of the game's own.
    Game,
}

/// What a `.custom` file says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Manifest {
    pub first_map: String,
    pub title: String,
    pub author: String,
}

/// A campaign in the game.
#[derive(Debug, Clone)]
pub struct Campaign {
    pub place: Place,
    /// Its `.custom` file; `None` for a folder without one, which the
    /// game does not list.
    pub manifest_path: Option<PathBuf>,
    pub manifest: Manifest,
    /// The folder's size, for a campaign in a folder.
    pub size: Option<u64>,
    /// Save slots in use (of five).
    pub saves: usize,
}

impl Campaign {
    /// The name the list shows: the title, or the file or folder name.
    pub fn name(&self) -> String {
        if !self.manifest.title.is_empty() {
            return self.manifest.title.clone();
        }
        match (&self.place, &self.manifest_path) {
            (Place::Folder(folder), _) => folder.clone(),
            (_, Some(path)) => stem(path),
            _ => String::new(),
        }
    }
}

/// What an install did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub folder: String,
    pub files: usize,
    /// Files of the zip left out: not campaign content, or outside the
    /// campaign's own folder in it.
    pub skipped: Vec<String>,
}

fn stem(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The tokens of a `.custom` file as the game reads them: quoted strings
/// or runs of characters up to a space, `//` comments skipped.
fn tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c.is_ascii_whitespace() {
            i += 1;
        } else if c == b'/' && bytes.get(i + 1) == Some(&b'/') {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
        } else if c == b'"' {
            let start = i + 1;
            i = start;
            while i < bytes.len() && bytes[i] != b'"' {
                i += 1;
            }
            out.push(String::from_utf8_lossy(&bytes[start..i]).into_owned());
            i += 1;
        } else {
            let start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'"' {
                i += 1;
            }
            out.push(String::from_utf8_lossy(&bytes[start..i]).into_owned());
        }
    }
    out
}

fn cut(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

/// Reads a `.custom` file as the game does: a key, then its value; every
/// other token is skipped. Values end at 63 characters and the first map
/// at the first character a map name cannot have.
pub fn parse_manifest(text: &str) -> Manifest {
    let tokens = tokens(text);
    let mut manifest = Manifest::default();
    let mut i = 0;
    while i < tokens.len() {
        let key = tokens[i].to_ascii_lowercase();
        let value = tokens.get(i + 1).cloned().unwrap_or_default();
        match key.as_str() {
            "firstmap" => {
                let map = cut(&value, 63);
                let end = map
                    .find([' ', ';', '"', '\r', '\n', '\t', '%'])
                    .unwrap_or(map.len());
                manifest.first_map = map[..end].to_string();
                i += 2;
            }
            "description" => {
                manifest.title = cut(&value, 63).trim().to_string();
                i += 2;
            }
            "author" => {
                manifest.author = cut(&value, 63).trim().to_string();
                i += 2;
            }
            _ => i += 1,
        }
    }
    manifest
}

/// The name a campaign's saves start with: the folder's (or the `.custom`
/// file's) name in lower case, other characters than `a-z0-9_` as `_`.
pub fn save_key(name: &str) -> String {
    name.chars()
        .map(|c| {
            let c = c.to_ascii_lowercase();
            if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn count_saves(install_root: &Path, key: &str) -> usize {
    (1..=5)
        .filter(|n| {
            install_root
                .join("SAVE")
                .join(format!("{key}_cofsave{n}.sav"))
                .is_file()
        })
        .count()
}

fn folder_size(path: &Path) -> u64 {
    walkdir::WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}

/// The `.custom` files of a folder laid out like `cryoffear/`.
fn manifests_in(maps: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(maps)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("custom"))
        })
        .collect();
    out.sort();
    out
}

fn has_maps(maps: &Path) -> bool {
    std::fs::read_dir(maps)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .any(|e| {
            e.path()
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("bsp"))
        })
}

/// Every campaign of an install: the folders in `cryoffear/custom` first,
/// by name, then the `.custom` files in `cryoffear/maps`.
pub fn list(install_root: &Path) -> Vec<Campaign> {
    let game = install_root.join(GAME_DIR);
    let mut out = Vec::new();

    let mut folders: Vec<PathBuf> = std::fs::read_dir(game.join(CUSTOM_DIR))
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .filter(|p| {
            !p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with('.'))
        })
        .collect();
    folders.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
    for dir in folders {
        let folder = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let size = Some(folder_size(&dir));
        let saves = count_saves(install_root, &save_key(&folder));
        let mut manifests = manifests_in(&dir.join("maps"));
        manifests.extend(manifests_in(&dir.join(GAME_DIR).join("maps")));
        if manifests.is_empty() {
            if has_maps(&dir.join("maps")) || has_maps(&dir.join(GAME_DIR).join("maps")) {
                out.push(Campaign {
                    place: Place::Folder(folder),
                    manifest_path: None,
                    manifest: Manifest::default(),
                    size,
                    saves,
                });
            }
            continue;
        }
        for path in manifests {
            let text = std::fs::read(&path).unwrap_or_default();
            out.push(Campaign {
                place: Place::Folder(folder.clone()),
                manifest: parse_manifest(&String::from_utf8_lossy(&text)),
                manifest_path: Some(path),
                size,
                saves,
            });
        }
    }

    for path in manifests_in(&game.join("maps")) {
        let name = stem(&path);
        let place = if GAME_CAMPAIGNS.contains(&name.to_ascii_lowercase().as_str()) {
            Place::Game
        } else {
            Place::Loose
        };
        let text = std::fs::read(&path).unwrap_or_default();
        out.push(Campaign {
            place,
            manifest: parse_manifest(&String::from_utf8_lossy(&text)),
            saves: count_saves(install_root, &save_key(&name)),
            manifest_path: Some(path),
            size: None,
        });
    }
    out
}

fn campaign_error(message_id: &'static str, name: &str, detail: String) -> Error {
    Error::Campaign {
        message_id,
        name: name.to_string(),
        detail,
    }
}

/// A folder name for `custom/`: letters, digits, `_`, `-` and `.`, in
/// lower case, at most 48 characters.
pub fn folder_name(raw: &str) -> String {
    let name: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.' {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    let name = name.trim_matches(|c| c == '.' || c == '_').to_string();
    let name = cut(&name, 48);
    if name.is_empty() {
        "campaign".to_string()
    } else {
        name
    }
}

/// Whether a folder name can go on the engine's command line as one word
/// (`+rc_campaign_menu <folder>`): letters, digits, `_`, `-` and `.`.
pub fn is_plain_folder(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 63
        && !name.contains("..")
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
}

/// Whether a file of a campaign is content the game uses.
fn is_content(relative: &str) -> bool {
    let lower = relative.to_ascii_lowercase();
    // its own difficulty values: the game reads only the skill variables
    // out of it
    if lower == "skill.cfg" {
        return true;
    }
    Path::new(&lower)
        .extension()
        .and_then(|x| x.to_str())
        .is_some_and(|x| CONTENT.contains(&x))
}

/// Where the campaign is inside a zip: what comes before its `maps/`
/// folder, from its `.custom` file or else its first map. A zip made for
/// vanilla has `maps/` at its top or inside `cryoffear/`; others have a
/// folder of the campaign's name first.
fn campaign_prefix(names: &[String]) -> Option<String> {
    let find = |ext: &str| {
        names
            .iter()
            .filter_map(|n| {
                let lower = n.to_ascii_lowercase();
                let at = if lower.starts_with("maps/") {
                    Some(0)
                } else {
                    lower.find("/maps/").map(|i| i + 1)
                }?;
                let rest = &lower[at + 5..];
                (!rest.contains('/') && rest.ends_with(ext)).then(|| n[..at].to_string())
            })
            .min_by_key(|p| p.len())
    };
    find(".custom").or_else(|| find(".bsp"))
}

/// Installs a campaign from a zip into `cryoffear/custom/<folder>/`. The
/// folder is named after the campaign's top folder in the zip, or after
/// the zip. Only campaign content is taken; the rest is listed in the
/// result. A campaign already in that folder is not replaced.
pub fn install_zip(zip_path: &Path, install_root: &Path) -> Result<Installed> {
    let file = std::fs::File::open(zip_path).at(zip_path)?;
    let mut archive = zip::ZipArchive::new(std::io::BufReader::new(file)).map_err(|error| {
        campaign_error(
            "campaign-not-zip",
            &stem(zip_path),
            format!("{}: {error}", zip_path.display()),
        )
    })?;

    // the files, by their safe names (no absolute path, no `..`)
    let mut names = Vec::new();
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(|error| {
            campaign_error(
                "campaign-not-zip",
                &stem(zip_path),
                format!("{}: {error}", zip_path.display()),
            )
        })?;
        if entry.is_dir() {
            continue;
        }
        match entry.enclosed_name() {
            Some(name) => names.push((index, name.to_string_lossy().replace('\\', "/"))),
            None => names.push((index, String::new())),
        }
    }
    let plain: Vec<String> = names.iter().map(|(_, n)| n.clone()).collect();
    let Some(prefix) = campaign_prefix(&plain) else {
        return Err(campaign_error(
            "campaign-no-maps",
            &stem(zip_path),
            format!("{} has no maps/*.custom or maps/*.bsp", zip_path.display()),
        ));
    };

    // the folder's name: the campaign's own folder in the zip, else the zip's
    let from_prefix = prefix
        .trim_end_matches('/')
        .rsplit('/')
        .find(|part| !part.is_empty() && !part.eq_ignore_ascii_case(GAME_DIR))
        .map(str::to_string);
    let folder = folder_name(&from_prefix.unwrap_or_else(|| stem(zip_path)));

    let custom = install_root.join(GAME_DIR).join(CUSTOM_DIR);
    let target = custom.join(&folder);
    if target.exists() {
        return Err(campaign_error(
            "campaign-exists",
            &folder,
            format!("{} is there already", target.display()),
        ));
    }
    let temp = custom.join(format!(".installing-{folder}"));
    if temp.exists() {
        std::fs::remove_dir_all(&temp).at(&temp)?;
    }

    let mut installed = Installed {
        folder: folder.clone(),
        files: 0,
        skipped: Vec::new(),
    };
    let result = (|| -> Result<()> {
        for (index, name) in &names {
            let relative = match name.get(..prefix.len()) {
                Some(head) if !name.is_empty() && head.eq_ignore_ascii_case(&prefix) => {
                    &name[prefix.len()..]
                }
                _ => {
                    installed.skipped.push(if name.is_empty() {
                        "?".to_string()
                    } else {
                        name.clone()
                    });
                    continue;
                }
            };
            if relative.is_empty() || !is_content(relative) {
                installed.skipped.push(name.clone());
                continue;
            }
            let dest = temp.join(relative);
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent).at(parent)?;
            }
            let mut entry = archive.by_index(*index).map_err(|error| {
                campaign_error("campaign-not-zip", &folder, format!("{name}: {error}"))
            })?;
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).at(&dest)?;
            std::fs::write(&dest, &bytes).at(&dest)?;
            installed.files += 1;
        }
        if installed.files == 0 {
            return Err(campaign_error(
                "campaign-no-maps",
                &folder,
                format!("{} has no campaign files", zip_path.display()),
            ));
        }
        std::fs::rename(&temp, &target).at(&target)?;
        Ok(())
    })();
    if let Err(error) = result {
        let _ = std::fs::remove_dir_all(&temp);
        return Err(error);
    }
    Ok(installed)
}

/// Removes a campaign folder from `cryoffear/custom`. Its saves stay in
/// `SAVE/`.
pub fn remove(install_root: &Path, folder: &str) -> Result<()> {
    if folder.is_empty()
        || folder.contains(['/', '\\', ':'])
        || folder.contains("..")
        || folder.starts_with('.')
    {
        return Err(campaign_error(
            "campaign-bad-folder",
            folder,
            format!("{folder:?} is not a folder name inside custom/"),
        ));
    }
    let path = install_root.join(GAME_DIR).join(CUSTOM_DIR).join(folder);
    if !path.is_dir() {
        return Err(campaign_error(
            "campaign-bad-folder",
            folder,
            format!("{} is not a folder", path.display()),
        ));
    }
    std::fs::remove_dir_all(&path).at(&path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn scratch(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join("recof-campaign-tests").join(name);
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(path.join(GAME_DIR).join("maps")).unwrap();
        path
    }

    fn zip_of(path: &Path, files: &[(&str, &[u8])]) {
        let mut writer = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        for (name, data) in files {
            writer.start_file(*name, options).unwrap();
            writer.write_all(data).unwrap();
        }
        writer.finish().unwrap();
    }

    const CUSTOM: &[u8] =
        b"\"firstmap\" \"my_map1\"\n\"description\" \"My Campaign\"\n\"author\" \"Me\"\n";

    #[test]
    fn reads_a_manifest_as_the_game_does() {
        let m = parse_manifest("// note\n\"firstmap\" \"c_one; quit\" \"version\" \"2\"\ndescription \"A Title  \"\n\"author\" \" Someone\"");
        assert_eq!(m.first_map, "c_one");
        assert_eq!(m.title, "A Title");
        assert_eq!(m.author, "Someone");
        let long = format!("\"description\" \"{}\"", "x".repeat(100));
        assert_eq!(parse_manifest(&long).title.len(), 63);
        assert_eq!(parse_manifest("").first_map, "");
    }

    #[test]
    fn save_keys_and_folder_names() {
        assert_eq!(save_key("My Camp-2"), "my_camp_2");
        assert_eq!(folder_name("My Camp (v2)"), "my_camp__v2");
        assert_eq!(folder_name("..."), "campaign");
        assert_eq!(folder_name(&"a".repeat(80)).len(), 48);
    }

    #[test]
    fn installs_a_vanilla_zip_with_cryoffear_at_its_top() {
        let root = scratch("vanilla");
        let zip = root.join("The Stairway.zip");
        zip_of(
            &zip,
            &[
                ("cryoffear/maps/stairway.custom", CUSTOM),
                ("cryoffear/maps/my_map1.bsp", b"bsp"),
                ("cryoffear/sound/x.wav", b"wav"),
                ("cryoffear/skill.cfg", b"sk_x1 2"),
                ("cryoffear/autoexec.cfg", b"bind x quit"),
                ("cryoffear/cl_dlls/client.dll", b"MZ"),
                ("readme.txt", b"hello"),
            ],
        );
        let done = install_zip(&zip, &root).unwrap();
        assert_eq!(done.folder, "the_stairway");
        assert_eq!(done.files, 4);
        let dir = root.join(GAME_DIR).join(CUSTOM_DIR).join("the_stairway");
        assert!(dir.join("maps/my_map1.bsp").is_file());
        assert!(dir.join("skill.cfg").is_file());
        assert!(!dir.join("autoexec.cfg").exists());
        assert!(!dir.join("cl_dlls").exists());
        assert!(done
            .skipped
            .contains(&"cryoffear/cl_dlls/client.dll".to_string()));
        assert!(done.skipped.contains(&"readme.txt".to_string()));

        let found = list(&root);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].place, Place::Folder("the_stairway".into()));
        assert_eq!(found[0].manifest.title, "My Campaign");
        assert_eq!(found[0].size, Some(CUSTOM.len() as u64 + 3 + 3 + 7));

        // a second time: the folder is there
        let again = install_zip(&zip, &root).unwrap_err();
        assert_eq!(again.message_id(), "campaign-exists");

        remove(&root, "the_stairway").unwrap();
        assert!(!dir.exists());
        assert!(list(&root).is_empty());
    }

    #[test]
    fn installs_a_zip_with_the_campaigns_folder_first() {
        let root = scratch("folder");
        let zip = root.join("download.zip");
        zip_of(
            &zip,
            &[
                ("MyCamp/maps/a.bsp", b"bsp"),
                ("MyCamp/models/m.mdl", b"mdl"),
                ("other/x.bsp", b"x"),
            ],
        );
        let done = install_zip(&zip, &root).unwrap();
        assert_eq!(done.folder, "mycamp");
        assert_eq!(done.files, 2);
        assert_eq!(done.skipped, vec!["other/x.bsp".to_string()]);
        let found = list(&root);
        assert_eq!(found.len(), 1);
        assert!(found[0].manifest_path.is_none());
        assert_eq!(found[0].name(), "mycamp");
    }

    #[test]
    fn refuses_what_is_not_a_campaign() {
        let root = scratch("refuse");
        let zip = root.join("tool.zip");
        zip_of(&zip, &[("tool.exe", b"MZ"), ("readme.txt", b"x")]);
        assert_eq!(
            install_zip(&zip, &root).unwrap_err().message_id(),
            "campaign-no-maps"
        );
        let bad = root.join("bad.zip");
        std::fs::write(&bad, b"not a zip").unwrap();
        assert_eq!(
            install_zip(&bad, &root).unwrap_err().message_id(),
            "campaign-not-zip"
        );
        // only programs where the maps should be
        let only = root.join("only.zip");
        zip_of(&only, &[("maps/run.exe", b"MZ"), ("maps/x.bsp.exe", b"MZ")]);
        assert_eq!(
            install_zip(&only, &root).unwrap_err().message_id(),
            "campaign-no-maps"
        );
        assert!(!root
            .join(GAME_DIR)
            .join(CUSTOM_DIR)
            .join(".installing-only")
            .exists());
    }

    #[test]
    fn plain_folders_for_the_command_line() {
        assert!(is_plain_folder("rctemplate"));
        assert!(is_plain_folder("my-camp_2.0"));
        for bad in ["", "a b", "x;quit", "a+b", "..", "a/b", "\"quoted\""] {
            assert!(!is_plain_folder(bad), "{bad}");
        }
    }

    #[test]
    fn remove_takes_only_a_folder_name() {
        let root = scratch("remove");
        for bad in ["", "..", "../x", "a/b", "a\\b", "C:", ".hidden"] {
            assert_eq!(
                remove(&root, bad).unwrap_err().message_id(),
                "campaign-bad-folder"
            );
        }
        assert_eq!(
            remove(&root, "missing").unwrap_err().message_id(),
            "campaign-bad-folder"
        );
    }

    #[test]
    fn lists_old_and_game_campaigns() {
        let root = scratch("loose");
        let maps = root.join(GAME_DIR).join("maps");
        std::fs::write(maps.join("cc2.custom"), b"\"description\" \"Memories\"").unwrap();
        std::fs::write(maps.join("stairway.custom"), CUSTOM).unwrap();
        std::fs::create_dir_all(root.join("SAVE")).unwrap();
        std::fs::write(root.join("SAVE").join("stairway_cofsave2.sav"), b"s").unwrap();
        let found = list(&root);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].place, Place::Game);
        assert_eq!(found[1].place, Place::Loose);
        assert_eq!(found[1].saves, 1);
        assert_eq!(found[1].size, None);
    }
}
