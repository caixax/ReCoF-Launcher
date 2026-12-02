//! The Steam accounts that have signed in on this machine.
//!
//! `config/loginusers.vdf` in the Steam folder lists them by SteamID64,
//! with the name each one shows to friends and which one signed in last.
//! The achievements page uses it to put a name on each achievements file
//! and to open on the account that plays. Read only, like everything else
//! under Steam.

use std::path::Path;

use crate::kv;

/// One account from `loginusers.vdf`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamAccount {
    /// The 64 bit SteamID in decimal, as Steam writes it.
    pub steamid: String,
    /// The name the account shows, when Steam has one for it.
    pub persona: Option<String>,
    /// Whether it is the account that signed in last.
    pub most_recent: bool,
    /// When it last signed in, in Unix seconds, or 0 when not known.
    pub timestamp: u64,
}

/// The accounts of the Steam the registry points at. No Steam, no file or
/// a file that does not parse all give no accounts: the names are a
/// convenience, and the page works without them.
pub fn find() -> Vec<SteamAccount> {
    match super::steam_path() {
        Ok(Some(steam)) => accounts_in(&steam),
        Ok(None) => Vec::new(),
        Err(error) => {
            log::warn!("the Steam folder could not be read: {error}");
            Vec::new()
        }
    }
}

/// The accounts listed in a Steam folder's `config/loginusers.vdf`.
pub fn accounts_in(steam: &Path) -> Vec<SteamAccount> {
    let path = steam.join("config").join("loginusers.vdf");
    match std::fs::read_to_string(&path) {
        Ok(text) => parse(&text),
        Err(error) => {
            if error.kind() != std::io::ErrorKind::NotFound {
                log::warn!("{} could not be read: {error}", path.display());
            }
            Vec::new()
        }
    }
}

/// The accounts in the text of a `loginusers.vdf`.
pub fn parse(text: &str) -> Vec<SteamAccount> {
    let root = match kv::parse(text) {
        Ok(root) => root,
        Err(error) => {
            log::warn!("loginusers.vdf did not parse, ignoring it: {error}");
            return Vec::new();
        }
    };
    let Some(users) = root.get_object("users") else {
        return Vec::new();
    };

    users
        .iter()
        .filter(|(steamid, _)| is_steamid64(steamid))
        .filter_map(|(steamid, value)| {
            let block = value.as_object()?;
            Some(SteamAccount {
                steamid: steamid.to_owned(),
                persona: block
                    .get_str("PersonaName")
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                    .map(str::to_owned),
                most_recent: block
                    .get_str("MostRecent")
                    .is_some_and(|flag| flag.trim() == "1"),
                timestamp: block.get_u64("Timestamp").unwrap_or(0),
            })
        })
        .collect()
}

/// The account that signed in last: the one Steam marks, else the one
/// with the latest sign in time.
pub fn most_recent(accounts: &[SteamAccount]) -> Option<&SteamAccount> {
    accounts
        .iter()
        .find(|account| account.most_recent)
        .or_else(|| {
            accounts
                .iter()
                .filter(|account| account.timestamp > 0)
                .max_by_key(|account| account.timestamp)
        })
}

/// Whether a text is a SteamID64 in decimal: digits only, no leading zero,
/// and a number that fits in 64 bits.
pub fn is_steamid64(text: &str) -> bool {
    !text.is_empty()
        && !text.starts_with('0')
        && text.bytes().all(|byte| byte.is_ascii_digit())
        && text.parse::<u64>().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO_ACCOUNTS: &str = r#""users"
{
	"76561197960287930"
	{
		"AccountName"		"first"
		"PersonaName"		"Simon"
		"RememberPassword"		"1"
		"MostRecent"		"0"
		"Timestamp"		"1764000000"
	}
	"76561198000000001"
	{
		"AccountName"		"second"
		"PersonaName"		"Sophie"
		"MostRecent"		"1"
		"Timestamp"		"1763000000"
	}
}
"#;

    #[test]
    fn reads_every_account_with_its_name() {
        let accounts = parse(TWO_ACCOUNTS);
        assert_eq!(accounts.len(), 2);
        assert_eq!(accounts[0].steamid, "76561197960287930");
        assert_eq!(accounts[0].persona.as_deref(), Some("Simon"));
        assert!(!accounts[0].most_recent);
        assert_eq!(accounts[0].timestamp, 1_764_000_000);
        assert_eq!(accounts[1].persona.as_deref(), Some("Sophie"));
        assert!(accounts[1].most_recent);
    }

    #[test]
    fn the_flag_wins_over_the_latest_time() {
        let accounts = parse(TWO_ACCOUNTS);
        assert_eq!(
            most_recent(&accounts).map(|account| account.steamid.as_str()),
            Some("76561198000000001")
        );
    }

    #[test]
    fn without_a_flag_the_latest_sign_in_is_the_most_recent() {
        let text = TWO_ACCOUNTS.replace("\"MostRecent\"\t\t\"1\"", "\"MostRecent\"\t\t\"0\"");
        assert_ne!(text, TWO_ACCOUNTS);
        let accounts = parse(&text);
        assert_eq!(
            most_recent(&accounts).map(|account| account.steamid.as_str()),
            Some("76561197960287930")
        );
    }

    #[test]
    fn an_older_client_writes_the_flag_in_lower_case() {
        let text = r#""users" { "76561197960287930" { "PersonaName" "x" "mostrecent" "1" } }"#;
        assert!(parse(text)[0].most_recent);
    }

    #[test]
    fn anything_that_is_not_an_account_is_skipped() {
        let text = r#""users"
        {
            "notanid" { "PersonaName" "x" }
            "0123" { "PersonaName" "y" }
            "76561197960287930" "flat value"
            "76561197960287931" { "PersonaName" "   " }
        }"#;
        let accounts = parse(text);
        assert_eq!(accounts.len(), 1);
        assert_eq!(accounts[0].steamid, "76561197960287931");
        assert_eq!(accounts[0].persona, None, "a blank name is no name");
    }

    #[test]
    fn a_broken_or_empty_file_gives_no_accounts() {
        assert!(parse("\"users\" { \"7656\" {").is_empty());
        assert!(parse("").is_empty());
        assert!(most_recent(&[]).is_none());
    }

    #[test]
    fn a_steam_folder_without_the_file_gives_no_accounts() {
        let base = std::env::temp_dir()
            .join("recof-accounts-tests")
            .join("none");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        assert!(accounts_in(&base).is_empty());

        std::fs::create_dir_all(base.join("config")).unwrap();
        std::fs::write(base.join("config").join("loginusers.vdf"), TWO_ACCOUNTS).unwrap();
        assert_eq!(accounts_in(&base).len(), 2);
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn steamids_are_digits_that_fit() {
        assert!(is_steamid64("76561197960287930"));
        assert!(!is_steamid64(""));
        assert!(!is_steamid64("07656119796028793"));
        assert!(!is_steamid64("7656119796028793x"));
        assert!(!is_steamid64("99999999999999999999"));
        assert!(!is_steamid64("+7656119796028793"));
    }
}
