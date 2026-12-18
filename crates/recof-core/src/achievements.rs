//! ReCoF's own achievements: the list a release ships and the signed file
//! the game keeps, read and checked. The launcher never writes either.
//!
//! The list, [`LIST_FILE`], sits next to `cof.exe` in the copy. Nothing
//! about which achievements exist is built into the launcher, so a game
//! update that adds some brings them with it, and fields the launcher
//! does not know are ignored.
//!
//! The file is `%APPDATA%\ReCoF\achievements\<steamid64>.dat`, one per
//! Steam account, written by the game. It is one line of ASCII,
//! `RCA1.<payload>.<signature>`: the payload is the JSON of what is
//! unlocked in standard base64, and the signature is the standard base64
//! of HMAC-SHA256 over `"ReCoF achievements v1\n"`, the steamid64 from the
//! file name, `"\n"` and the payload's JSON bytes. ReCoF's
//! `docs/achievements.md` describes it in full.
//!
//! A file whose signature does not match was edited by hand or copied
//! from another account, and its achievements do not count. A launcher
//! built without the key (anyone building from source) cannot tell, and
//! says so rather than vouching for a file it did not check.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use hmac::{Hmac, KeyInit, Mac};
use serde::Deserialize;
use sha2::Sha256;

use crate::steam::accounts::{self, SteamAccount};

/// The list of achievements, next to `cof.exe`.
pub const LIST_FILE: &str = "recof-achievements.json";

/// What every file starts with: the format, then a dot.
const PREFIX: &str = "RCA1.";

/// What the signature covers before the steamid64 and the payload.
const DOMAIN: &[u8] = b"ReCoF achievements v1\n";

/// A file larger than this is not one the game wrote. Thirty five
/// achievements take well under a kilobyte.
const LARGEST_FILE: u64 = 1024 * 1024;

/// The HMAC key, 32 bytes.
pub type Key = [u8; 32];

/// The list of achievements a release ships.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct List {
    pub version: u32,
    /// In the order the page shows them.
    pub categories: Vec<Category>,
    /// In the order the page shows them, within their category.
    pub achievements: Vec<Achievement>,
}

/// A group of achievements on the page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Category {
    pub id: String,
    pub name: String,
    /// One word naming a picture, which each program maps to its own.
    pub icon: String,
}

/// One achievement. The name and the description stay in English.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Achievement {
    pub id: String,
    pub category: String,
    pub name: String,
    pub description: String,
    /// Shown as "Hidden achievement" until it is unlocked.
    pub hidden: bool,
}

/// One category's achievements, in the list's order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section<'a> {
    pub id: &'a str,
    /// The category's name, or its id when the list does not define it.
    pub name: &'a str,
    /// Empty when the list does not define the category.
    pub icon: &'a str,
    pub achievements: Vec<&'a Achievement>,
}

impl List {
    /// The list in a release folder, or `None` when there is none, as in
    /// a ReCoF from before achievements. A list that does not parse is
    /// logged and treated the same way.
    pub fn load(path: &Path) -> Option<List> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) => {
                if error.kind() != std::io::ErrorKind::NotFound {
                    log::warn!("{} could not be read: {error}", path.display());
                }
                return None;
            }
        };
        match List::parse(&text) {
            Ok(list) => Some(list),
            Err(error) => {
                log::warn!("{} is not a list of achievements: {error}", path.display());
                None
            }
        }
    }

    /// Parses the list, dropping entries with no id and keeping the first
    /// of any id that appears twice.
    pub fn parse(text: &str) -> Result<List, serde_json::Error> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut list: List = serde_json::from_str(text)?;
        let mut seen = std::collections::BTreeSet::new();
        list.achievements.retain(|achievement| {
            !achievement.id.is_empty() && seen.insert(achievement.id.clone())
        });
        Ok(list)
    }

    /// How many achievements there are.
    pub fn total(&self) -> usize {
        self.achievements.len()
    }

    /// How many of them are unlocked. An unlocked id the list does not
    /// have belongs to a newer game and is not counted.
    pub fn unlocked_count(&self, unlocked: &[Unlocked]) -> usize {
        self.achievements
            .iter()
            .filter(|achievement| unlocked.iter().any(|entry| entry.id == achievement.id))
            .count()
    }

    /// The achievements by category, in the order of the categories, then
    /// any whose category the list does not define, by that category's id
    /// in order of first appearance. Empty categories are left out.
    pub fn sections(&self) -> Vec<Section<'_>> {
        let mut sections: Vec<Section<'_>> = Vec::new();
        for category in &self.categories {
            if sections.iter().any(|section| section.id == category.id) {
                continue;
            }
            sections.push(Section {
                id: &category.id,
                name: &category.name,
                icon: &category.icon,
                achievements: Vec::new(),
            });
        }
        for achievement in &self.achievements {
            match sections
                .iter_mut()
                .find(|section| section.id == achievement.category)
            {
                Some(section) => section.achievements.push(achievement),
                None => sections.push(Section {
                    id: &achievement.category,
                    name: &achievement.category,
                    icon: "",
                    achievements: vec![achievement],
                }),
            }
        }
        sections.retain(|section| !section.achievements.is_empty());
        sections
    }
}

/// One unlocked achievement, as the game recorded it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Unlocked {
    pub id: String,
    /// When, in Unix seconds, UTC.
    pub time: i64,
    /// The ReCoF version that wrote it.
    pub build: String,
    /// 1 Easy, 2 Normal, 3 Hard, 4 Nightmare, 0 when it does not apply.
    pub difficulty: u32,
    /// Earned in a co-op game.
    pub coop: bool,
}

/// The payload of the file. Only what the page shows is read.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Payload {
    unlocked: Vec<Unlocked>,
}

/// What a file turned out to be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// The signature matches: these count.
    Verified(Vec<Unlocked>),
    /// The signature does not match, or the file is not one the game
    /// wrote. Nothing in it counts.
    Modified,
    /// This launcher has no key to check it with. What the file says,
    /// unchecked.
    Unverified(Vec<Unlocked>),
}

impl Status {
    /// What the file unlocks, which is nothing when it was modified.
    pub fn unlocked(&self) -> &[Unlocked] {
        match self {
            Status::Verified(unlocked) | Status::Unverified(unlocked) => unlocked,
            Status::Modified => &[],
        }
    }

    /// The record of one achievement, when it is unlocked.
    pub fn get(&self, id: &str) -> Option<&Unlocked> {
        self.unlocked().iter().find(|entry| entry.id == id)
    }
}

/// Checks one file's text. `steamid` is the one from the file name, which
/// the signature covers, so a file copied to another account's name does
/// not check out.
pub fn check(text: &str, steamid: &str, key: Option<&Key>) -> Status {
    let Some((payload, signature)) = split(text) else {
        return Status::Modified;
    };
    if let Some(key) = key {
        // verify_slice compares in constant time.
        if mac(key, steamid, &payload)
            .verify_slice(&signature)
            .is_err()
        {
            return Status::Modified;
        }
    }
    let Ok(parsed) = serde_json::from_slice::<Payload>(&payload) else {
        return Status::Modified;
    };

    let mut unlocked: Vec<Unlocked> = Vec::with_capacity(parsed.unlocked.len());
    for entry in parsed.unlocked {
        if !entry.id.is_empty() && !unlocked.iter().any(|kept| kept.id == entry.id) {
            unlocked.push(entry);
        }
    }
    match key {
        Some(_) => Status::Verified(unlocked),
        None => Status::Unverified(unlocked),
    }
}

/// The payload's JSON bytes and the signature, or `None` when the text is
/// not shaped like a file the game wrote.
fn split(text: &str) -> Option<(Vec<u8>, Vec<u8>)> {
    let line = text.trim_matches(|character: char| character.is_ascii_whitespace());
    let (payload, signature) = line.strip_prefix(PREFIX)?.split_once('.')?;
    let payload = STANDARD.decode(payload).ok()?;
    let signature = STANDARD.decode(signature).ok()?;
    (signature.len() == 32).then_some((payload, signature))
}

fn mac(key: &Key, steamid: &str, payload: &[u8]) -> Hmac<Sha256> {
    let mut mac =
        <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("HMAC takes a key of any length");
    mac.update(DOMAIN);
    mac.update(steamid.as_bytes());
    mac.update(b"\n");
    mac.update(payload);
    mac
}

/// Reads and checks one file.
pub fn read_file(path: &Path, steamid: &str, key: Option<&Key>) -> Status {
    let too_large = std::fs::metadata(path).is_ok_and(|meta| meta.len() > LARGEST_FILE);
    if too_large {
        return Status::Modified;
    }
    match std::fs::read(path) {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(text) => check(&text, steamid, key),
            Err(_) => Status::Modified,
        },
        Err(error) => {
            log::warn!("{} could not be read: {error}", path.display());
            Status::Modified
        }
    }
}

/// Where the game keeps the files: `%APPDATA%\ReCoF\achievements`, which
/// on Linux is inside the Wine prefix the launcher runs the game in.
pub fn files_dir() -> crate::Result<PathBuf> {
    let roaming = if recof_platform::GAME_NEEDS_PROTON {
        crate::paths::AppPaths::discover()?.proton_roaming_app_data()
    } else {
        recof_platform::roaming_app_data()?
    };
    Ok(roaming.join("ReCoF").join("achievements"))
}

/// One account's file, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountFile {
    pub steamid: String,
    /// The account's name on Steam, when this machine's Steam knows it.
    pub persona: Option<String>,
    pub modified: Option<SystemTime>,
    pub status: Status,
}

/// The steamid64 in a file name, for `<steamid64>.dat` only. The game's
/// other files (`.dev.dat` from an unofficial build, `.dat.bak`,
/// `.dat.bad`, `.dat.tmp`) are not achievements files to show.
pub fn steamid_of(file_name: &str) -> Option<&str> {
    let stem = file_name
        .len()
        .checked_sub(4)
        .filter(|cut| file_name.is_char_boundary(*cut))
        .filter(|cut| file_name[*cut..].eq_ignore_ascii_case(".dat"))
        .map(|cut| &file_name[..cut])?;
    accounts::is_steamid64(stem).then_some(stem)
}

/// Every account's file in `dir`, checked, the most recently written
/// first. A folder that does not exist yet has none.
pub fn read_all(dir: &Path, steam: &[SteamAccount], key: Option<&Key>) -> Vec<AccountFile> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) => {
            if error.kind() != std::io::ErrorKind::NotFound {
                log::warn!("{} could not be listed: {error}", dir.display());
            }
            return Vec::new();
        }
    };

    let mut files = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(steamid) = name.to_str().and_then(steamid_of) else {
            continue;
        };
        let meta = entry.metadata().ok();
        if !meta.as_ref().is_some_and(|meta| meta.is_file()) {
            continue;
        }
        files.push(AccountFile {
            steamid: steamid.to_owned(),
            persona: steam
                .iter()
                .find(|account| account.steamid == steamid)
                .and_then(|account| account.persona.clone()),
            modified: meta.and_then(|meta| meta.modified().ok()),
            status: read_file(&entry.path(), steamid, key),
        });
    }
    files.sort_by(|left, right| {
        right
            .modified
            .cmp(&left.modified)
            .then_with(|| left.steamid.cmp(&right.steamid))
    });
    files
}

/// Which file to open on: the one of the account that signed in to Steam
/// last, else the most recently written.
pub fn preferred(files: &[AccountFile], steam: &[SteamAccount]) -> Option<usize> {
    if let Some(account) = accounts::most_recent(steam) {
        if let Some(index) = files
            .iter()
            .position(|file| file.steamid == account.steamid)
        {
            return Some(index);
        }
    }
    // The first of the newest, should two have the same time.
    files
        .iter()
        .enumerate()
        .min_by(|(_, left), (_, right)| right.modified.cmp(&left.modified))
        .map(|(index, _)| index)
}

/// Everything the achievements page shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    /// `None` when the installed ReCoF ships no list, and then nothing
    /// else is read.
    pub list: Option<List>,
    pub files: Vec<AccountFile>,
    /// The file to open on.
    pub preferred: Option<usize>,
}

/// Reads the list, then every file, and picks the one to open on.
pub fn snapshot(list: &Path, dir: &Path, steam: &[SteamAccount], key: Option<&Key>) -> Snapshot {
    let Some(list) = List::load(list) else {
        return Snapshot::default();
    };
    let files = read_all(dir, steam, key);
    let preferred = preferred(&files, steam);
    Snapshot {
        list: Some(list),
        files,
        preferred,
    }
}

/// What build.rs wrote: the key XORed with a mask, or nothing.
mod embedded {
    include!(concat!(env!("OUT_DIR"), "/achievement_key.rs"));
}

/// The key this launcher was built with, or `None` for a build without
/// one, which reads every file as [`Status::Unverified`].
pub fn official_key() -> Option<Key> {
    // Through black_box so the optimiser cannot fold the XOR at compile
    // time and leave the plain key in the binary after all.
    let masked = std::hint::black_box(&embedded::MASKED).as_ref()?;
    Some(unmask(masked, &embedded::MASK))
}

fn unmask(masked: &Key, mask: &Key) -> Key {
    let mut key = [0u8; 32];
    for (index, byte) in key.iter_mut().enumerate() {
        *byte = masked[index] ^ mask[index];
    }
    key
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The test vector shared with ReCoF's client.dll: a made up key, not
    /// the real one, and the exact line the game must write for it.
    const VECTOR_KEY: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";
    const VECTOR_STEAMID: &str = "76561197960287930";
    const VECTOR_PAYLOAD: &str = concat!(
        r#"{"version":1,"steamid":"76561197960287930","unlocked":["#,
        r#"{"id":"story_0","time":1764700000,"build":"0.2.4-beta.4","difficulty":2,"coop":false},"#,
        r#"{"id":"press_me","time":1764786400,"build":"0.2.4-beta.4","difficulty":4,"coop":true}"#,
        r#"]}"#
    );
    const VECTOR_LINE: &str = concat!(
        "RCA1.",
        "eyJ2ZXJzaW9uIjoxLCJzdGVhbWlkIjoiNzY1NjExOTc5NjAyODc5MzAiLCJ1bmxvY2tlZCI6W3siaWQiOiJzdG9yeV8w",
        "IiwidGltZSI6MTc2NDcwMDAwMCwiYnVpbGQiOiIwLjIuNC1iZXRhLjQiLCJkaWZmaWN1bHR5IjoyLCJjb29wIjpmYWxz",
        "ZX0seyJpZCI6InByZXNzX21lIiwidGltZSI6MTc2NDc4NjQwMCwiYnVpbGQiOiIwLjIuNC1iZXRhLjQiLCJkaWZmaWN1",
        "bHR5Ijo0LCJjb29wIjp0cnVlfV19",
        ".sdblsM+BwDjrnQ7KnXidhiwpZBqYCJnIIM3q10/Kz9E="
    );

    fn vector_key() -> Key {
        hex::decode(VECTOR_KEY).unwrap().try_into().unwrap()
    }

    /// Writes a file the way the game does. Only tests sign anything.
    fn seal(payload: &str, steamid: &str, key: &Key) -> String {
        let signature = mac(key, steamid, payload.as_bytes())
            .finalize()
            .into_bytes();
        format!(
            "{PREFIX}{}.{}",
            STANDARD.encode(payload),
            STANDARD.encode(signature)
        )
    }

    fn scratch(name: &str) -> PathBuf {
        let path = std::env::temp_dir()
            .join("recof-achievements-tests")
            .join(name);
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    const LIST: &str = r#"{
        "version": 1,
        "something_new": [1, 2, 3],
        "categories": [
            { "id": "story", "name": "Story", "icon": "book", "colour": "red" },
            { "id": "secrets", "name": "Secrets", "icon": "eye" },
            { "id": "empty", "name": "Nothing here", "icon": "flag" }
        ],
        "achievements": [
            { "id": "story_0", "category": "story", "name": "Wrong Place, Wrong Time", "description": "Finish the prologue.", "hidden": false },
            { "id": "press_me", "category": "secrets", "name": "Press Me", "description": "???", "hidden": true, "points": 5 },
            { "id": "story_1", "category": "story", "name": "Lost in a City", "description": "Finish chapter 1." },
            { "id": "stray", "category": "later", "name": "From a newer list", "description": "x" },
            { "id": "story_0", "category": "story", "name": "Twice", "description": "x" },
            { "id": "", "category": "story", "name": "No id", "description": "x" }
        ]
    }"#;

    #[test]
    fn the_test_vector_signs_to_the_line_the_game_must_write() {
        assert_eq!(
            seal(VECTOR_PAYLOAD, VECTOR_STEAMID, &vector_key()),
            VECTOR_LINE
        );
    }

    #[test]
    fn the_test_vector_checks_out_and_reads_back() {
        let status = check(VECTOR_LINE, VECTOR_STEAMID, Some(&vector_key()));
        let Status::Verified(unlocked) = &status else {
            panic!("{status:?}");
        };
        assert_eq!(
            unlocked,
            &vec![
                Unlocked {
                    id: "story_0".to_owned(),
                    time: 1_764_700_000,
                    build: "0.2.4-beta.4".to_owned(),
                    difficulty: 2,
                    coop: false,
                },
                Unlocked {
                    id: "press_me".to_owned(),
                    time: 1_764_786_400,
                    build: "0.2.4-beta.4".to_owned(),
                    difficulty: 4,
                    coop: true,
                },
            ]
        );
    }

    #[test]
    fn a_line_ending_after_the_line_is_fine() {
        for text in [
            format!("{VECTOR_LINE}\n"),
            format!("{VECTOR_LINE}\r\n"),
            format!(" {VECTOR_LINE} "),
        ] {
            assert!(matches!(
                check(&text, VECTOR_STEAMID, Some(&vector_key())),
                Status::Verified(_)
            ));
        }
    }

    #[test]
    fn a_file_under_another_accounts_name_does_not_check_out() {
        assert_eq!(
            check(VECTOR_LINE, "76561197960287931", Some(&vector_key())),
            Status::Modified
        );
    }

    #[test]
    fn a_different_key_does_not_check_out() {
        let mut key = vector_key();
        key[0] ^= 1;
        assert_eq!(
            check(VECTOR_LINE, VECTOR_STEAMID, Some(&key)),
            Status::Modified
        );
    }

    #[test]
    fn an_edited_payload_does_not_check_out() {
        let key = vector_key();
        let edited = VECTOR_PAYLOAD.replace("\"difficulty\":2", "\"difficulty\":4");
        assert_ne!(edited, VECTOR_PAYLOAD);
        let (_, signature) = VECTOR_LINE.rsplit_once('.').unwrap();
        let forged = format!("{PREFIX}{}.{signature}", STANDARD.encode(&edited));
        assert_eq!(check(&forged, VECTOR_STEAMID, Some(&key)), Status::Modified);
    }

    #[test]
    fn anything_not_shaped_like_the_file_is_modified() {
        let key = vector_key();
        let (body, signature) = VECTOR_LINE.rsplit_once('.').unwrap();
        let cases = [
            String::new(),
            "RCA1".to_owned(),
            VECTOR_LINE.replacen("RCA1", "RCA2", 1),
            VECTOR_LINE.replacen("RCA1.", "rca1.", 1),
            format!("{body}.{signature}.extra"),
            // Base64 without its padding is not what the format says.
            format!("{body}.{}", signature.trim_end_matches('=')),
            // A signature of the wrong length.
            format!("{body}.{}", STANDARD.encode([0u8; 16])),
            format!("{PREFIX}not base64!.{signature}"),
            // Signed, but not JSON.
            seal("not json", VECTOR_STEAMID, &key),
            seal(r#"{"unlocked": "story_0"}"#, VECTOR_STEAMID, &key),
        ];
        for case in &cases {
            assert_eq!(
                check(case, VECTOR_STEAMID, Some(&key)),
                Status::Modified,
                "{case:?}"
            );
        }
    }

    #[test]
    fn without_a_key_the_file_is_shown_unverified() {
        let Status::Unverified(unlocked) = check(VECTOR_LINE, VECTOR_STEAMID, None) else {
            panic!("expected unverified");
        };
        assert_eq!(unlocked.len(), 2);
        // Even unchecked, a file that is not shaped right is not shown.
        assert_eq!(check("garbage", VECTOR_STEAMID, None), Status::Modified);
    }

    #[test]
    fn the_payload_ignores_what_it_does_not_know_and_keeps_one_of_each() {
        let key = vector_key();
        let payload = r#"{"version":2,"steamid":"x","extra":{"a":1},"unlocked":[
            {"id":"story_0","time":5,"build":"b","difficulty":1,"coop":false,"new_field":true},
            {"id":"story_0","time":9},
            {"id":"","time":1},
            {"id":"ending1"}
        ]}"#;
        let status = check(&seal(payload, "1", &key), "1", Some(&key));
        let ids: Vec<&str> = status
            .unlocked()
            .iter()
            .map(|entry| entry.id.as_str())
            .collect();
        assert_eq!(ids, ["story_0", "ending1"]);
        assert_eq!(status.get("story_0").map(|entry| entry.time), Some(5));
        assert_eq!(status.get("ending1").map(|entry| entry.difficulty), Some(0));
        assert!(status.get("story_1").is_none());
    }

    #[test]
    fn a_modified_file_unlocks_nothing() {
        assert!(Status::Modified.unlocked().is_empty());
        assert!(Status::Modified.get("story_0").is_none());
    }

    #[test]
    fn the_list_ignores_unknown_fields_and_bad_entries() {
        let list = List::parse(LIST).unwrap();
        assert_eq!(list.version, 1);
        let ids: Vec<&str> = list.achievements.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["story_0", "press_me", "story_1", "stray"]);
        assert_eq!(list.achievements[0].name, "Wrong Place, Wrong Time");
        assert!(list.achievements[1].hidden);
        assert!(!list.achievements[2].hidden, "hidden defaults to false");
        assert_eq!(list.total(), 4);
    }

    #[test]
    fn the_sections_follow_the_list() {
        let list = List::parse(LIST).unwrap();
        let sections = list.sections();
        let shape: Vec<(&str, &str, Vec<&str>)> = sections
            .iter()
            .map(|section| {
                (
                    section.id,
                    section.icon,
                    section.achievements.iter().map(|a| a.id.as_str()).collect(),
                )
            })
            .collect();
        assert_eq!(
            shape,
            vec![
                ("story", "book", vec!["story_0", "story_1"]),
                ("secrets", "eye", vec!["press_me"]),
                // A category the list does not define still shows, under
                // its id, and an empty one does not.
                ("later", "", vec!["stray"]),
            ]
        );
        assert_eq!(sections[0].name, "Story");
        assert_eq!(sections[2].name, "later");
    }

    #[test]
    fn only_ids_in_the_list_are_counted() {
        let list = List::parse(LIST).unwrap();
        let unlocked = vec![
            Unlocked {
                id: "story_0".to_owned(),
                ..Default::default()
            },
            Unlocked {
                id: "from_a_newer_game".to_owned(),
                ..Default::default()
            },
        ];
        assert_eq!(list.unlocked_count(&unlocked), 1);
        assert_eq!(list.unlocked_count(&[]), 0);
    }

    #[test]
    fn the_shipped_list_parses() {
        // The same shape as the list in ReCoF's tools/dist_extra.
        let text = r#"{ "version": 1,
            "categories": [ { "id": "story", "name": "Story", "icon": "book" } ],
            "achievements": [
                { "id": "story_0", "category": "story", "name": "Wrong Place, Wrong Time", "description": "Finish the prologue.", "hidden": false }
            ] }"#;
        let list = List::parse(text).unwrap();
        assert_eq!(list.total(), 1);
        assert_eq!(list.sections().len(), 1);
        assert!(List::parse("{ not json").is_err());
        assert!(List::parse("\u{feff}{}").is_ok(), "a BOM is not an error");
    }

    #[test]
    fn a_missing_or_broken_list_is_no_list() {
        let dir = scratch("list");
        assert_eq!(List::load(&dir.join(LIST_FILE)), None);
        std::fs::write(dir.join(LIST_FILE), b"[1, 2").unwrap();
        assert_eq!(List::load(&dir.join(LIST_FILE)), None);
        std::fs::write(dir.join(LIST_FILE), LIST).unwrap();
        assert_eq!(
            List::load(&dir.join(LIST_FILE)).map(|list| list.total()),
            Some(4)
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn only_plain_dat_files_are_achievements_files() {
        assert_eq!(
            steamid_of("76561197960287930.dat"),
            Some("76561197960287930")
        );
        assert_eq!(
            steamid_of("76561197960287930.DAT"),
            Some("76561197960287930")
        );
        for name in [
            "76561197960287930.dev.dat",
            "76561197960287930.dat.bak",
            "76561197960287930.dat.bad",
            "76561197960287930.dat.tmp",
            "76561197960287930",
            ".dat",
            "dat",
            "notes.dat",
            "0.dat",
            "7656119796028793é.dat",
        ] {
            assert_eq!(steamid_of(name), None, "{name}");
        }
    }

    fn account(steamid: &str, persona: &str, most_recent: bool) -> SteamAccount {
        SteamAccount {
            steamid: steamid.to_owned(),
            persona: Some(persona.to_owned()),
            most_recent,
            timestamp: 0,
        }
    }

    /// Sets a file's modification time, so "newest" does not depend on
    /// how fast the test writes.
    fn age(path: &Path, seconds_ago: u64) {
        let file = std::fs::File::options().write(true).open(path).unwrap();
        file.set_modified(SystemTime::now() - std::time::Duration::from_secs(seconds_ago))
            .unwrap();
    }

    #[test]
    fn every_account_file_is_read_and_the_rest_are_left_alone() {
        let dir = scratch("folder");
        let key = vector_key();
        let other = "76561198000000001";
        let other_payload = format!(r#"{{"version":1,"steamid":"{other}","unlocked":[]}}"#);

        std::fs::write(dir.join(format!("{VECTOR_STEAMID}.dat")), VECTOR_LINE).unwrap();
        std::fs::write(
            dir.join(format!("{other}.dat")),
            seal(&other_payload, other, &key),
        )
        .unwrap();
        // A copy of the first file under a third account's name.
        std::fs::write(dir.join("76561198000000002.dat"), VECTOR_LINE).unwrap();
        // The game's other files, which are not shown.
        for name in [
            format!("{VECTOR_STEAMID}.dev.dat"),
            format!("{VECTOR_STEAMID}.dat.bak"),
            format!("{VECTOR_STEAMID}.dat.bad"),
            format!("{VECTOR_STEAMID}.dat.tmp"),
        ] {
            std::fs::write(dir.join(name), "anything").unwrap();
        }
        std::fs::create_dir_all(dir.join("76561198000000003.dat")).unwrap();
        age(&dir.join(format!("{VECTOR_STEAMID}.dat")), 300);
        age(&dir.join(format!("{other}.dat")), 100);
        age(&dir.join("76561198000000002.dat"), 200);

        let steam = vec![account(VECTOR_STEAMID, "Simon", false)];
        let files = read_all(&dir, &steam, Some(&key));
        let shape: Vec<(&str, Option<&str>, usize, bool)> = files
            .iter()
            .map(|file| {
                (
                    file.steamid.as_str(),
                    file.persona.as_deref(),
                    file.status.unlocked().len(),
                    file.status == Status::Modified,
                )
            })
            .collect();
        assert_eq!(
            shape,
            vec![
                (other, None, 0, false),
                ("76561198000000002", None, 0, true),
                (VECTOR_STEAMID, Some("Simon"), 2, false),
            ],
            "newest first, the copy modified, the other files ignored"
        );

        // No Steam account marked: the newest file.
        assert_eq!(preferred(&files, &[]), Some(0));
        // The account that signed in last, even when its file is older.
        let steam = vec![
            account(other, "Sophie", false),
            account(VECTOR_STEAMID, "Simon", true),
        ];
        assert_eq!(preferred(&files, &steam), Some(2));
        // The last account has no file: the newest one again.
        let steam = vec![account("76561198000000009", "Nobody", true)];
        assert_eq!(preferred(&files, &steam), Some(0));
        assert_eq!(preferred(&[], &steam), None);

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_missing_folder_has_no_files() {
        let dir = scratch("missing").join("not-there");
        assert!(read_all(&dir, &[], None).is_empty());
    }

    #[test]
    fn an_oversized_or_binary_file_is_modified() {
        let dir = scratch("odd-files");
        let big = dir.join(format!("{VECTOR_STEAMID}.dat"));
        std::fs::write(&big, vec![b'A'; LARGEST_FILE as usize + 1]).unwrap();
        assert_eq!(read_file(&big, VECTOR_STEAMID, None), Status::Modified);
        std::fs::write(&big, [0xff, 0xfe, 0x00]).unwrap();
        assert_eq!(read_file(&big, VECTOR_STEAMID, None), Status::Modified);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_snapshot_reads_nothing_without_a_list() {
        let dir = scratch("snapshot");
        std::fs::write(dir.join(format!("{VECTOR_STEAMID}.dat")), VECTOR_LINE).unwrap();
        let key = vector_key();

        let empty = snapshot(&dir.join(LIST_FILE), &dir, &[], Some(&key));
        assert_eq!(empty, Snapshot::default());

        std::fs::write(dir.join(LIST_FILE), LIST).unwrap();
        let full = snapshot(&dir.join(LIST_FILE), &dir, &[], Some(&key));
        let list = full.list.as_ref().unwrap();
        assert_eq!(full.files.len(), 1);
        assert_eq!(full.preferred, Some(0));
        let unlocked = full.files[0].status.unlocked();
        assert_eq!(list.unlocked_count(unlocked), 2);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_embedded_key_comes_back_out_of_its_mask() {
        let key = vector_key();
        let mut masked = [0u8; 32];
        for (index, byte) in masked.iter_mut().enumerate() {
            *byte = key[index] ^ embedded::MASK[index];
        }
        assert_ne!(masked, key, "the mask has to change the bytes");
        assert_eq!(unmask(&masked, &embedded::MASK), key);
        // Whatever this build has, asking for it does not panic.
        let _ = official_key();
    }

    #[test]
    fn the_files_are_under_roaming_app_data() {
        let dir = files_dir().unwrap();
        assert!(dir.ends_with(Path::new("ReCoF").join("achievements")));
    }
}
