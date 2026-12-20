# ReCoF Launcher

[![Discord](https://img.shields.io/badge/Discord-join%20the%20server-5865F2?logo=discord&logoColor=white)](https://discord.gg/m63drEUJ4v)

Installer, updater and launcher for [ReCoF](https://github.com/caixax/ReCoF), the improved recompilation of Cry of Fear.

It finds your Steam copy of Cry of Fear, copies it to a folder you choose, applies ReCoF on top of the copy, keeps it updated from GitHub Releases with signature and hash checks, backs up your saves, and starts either build.

**Your Steam installation is never modified.** The launcher reads and hashes it, and nothing more. ReCoF always lives in a separate copy.

> [!WARNING]
> **Windows 11 and Smart App Control.** ReCoF's files are not digitally signed yet. On a PC where Smart App Control is on, Windows refuses to load them and the game stops with a "Bad Image" error that names `hw.dll` (error status `0xc0e90002`). The launcher checks for this when you press Play and offers to open the setting. To play ReCoF, turn it off: open **Windows Security**, go to **App & browser control**, click **Smart App Control settings** and choose **Off**. A shortcut: press Win+R, type `windowsdefender://smartapp/` and press Enter. On many versions of Windows 11 it cannot be turned back on afterwards without resetting Windows; Microsoft Defender keeps protecting the PC either way.
>
> Windows 10 is not affected, nor is Windows 11 when Smart App Control is off or still in evaluation mode.

This is a standalone MIT licensed project. It is not a replacement for `CoFLaunchApp.exe` and has no relationship with it.

## What it does

- Finds Cry of Fear through the Steam registry key, `libraryfolders.vdf` and `appmanifest_223710.acf`, or through a folder you pick by hand.
- Checks the install against the known SHA-256 hashes of retail 1.6a and reports anything unexpected, without blocking you.
- Works out the real size of the copy and checks it against the free space on both the destination volume and the volume holding `%LOCALAPPDATA%`.
- Copies the game with a cancelable progress bar, then applies ReCoF through a recoverable journal, so an interrupted install is never left half done.
- Updates ReCoF and itself from GitHub Releases, verifying an Ed25519 signature over the manifest, the SHA-256 of the archive against both the manifest and the GitHub asset digest, and every extracted file.
- Keeps the last few versions so you can roll back.
- Backs up your saves on demand and automatically before every update.
- Imports your progress from the vanilla install, one way only.
- Verifies and repairs, moves the installation, and uninstalls cleanly.
- Starts ReCoF directly, or vanilla Cry of Fear through Steam.
- Offers to add the launcher, its data folder and the ReCoF copy to the Windows Security (Microsoft Defender) exclusions, behind one administrator prompt, because neither ReCoF nor the launcher is signed yet and antivirus programs can wrongly block or delete their files. It asks at start and after an install when Defender's real-time protection is on, never excludes a Steam folder, a drive or a broad top level folder, and can add them again or stop asking from Settings, Behaviour.
- Joins a server: Join a server, in the menu beside Play, starts ReCoF connected to the address you type (for servers such as [ReCoF Server](https://github.com/caixax/ReCoF-Server)).
- Shows ReCoF's achievements, on a page of their own and as a count on the main screen. It reads the list the installed ReCoF ships and the file the game keeps for each Steam account in `%APPDATA%\ReCoF\achievements`, never writes there, and checks the file's signature, so a file edited by hand shows as modified and does not count. A launcher built from source has no key to check with and shows the file as unverified.
- Manages custom campaigns on the Campaigns page: lists the ones in the ReCoF copy (each in its own folder in `cryoffear/custom`, and those extracted into `cryoffear/` the old way), installs one from its zip into a folder of its own, taking only campaign files (maps, models, sounds, pictures, text, scripts, its `skill.cfg`) and leaving out programs, libraries and configuration files, and removes a campaign folder (its saves stay). A campaign extracted the old way is listed but never removed, because its files are mixed with the game's.

## Rules it follows

1. The Steam installation is read only. The launcher never writes, deletes or renames anything inside it.
2. The launcher writes in exactly two places: the ReCoF copy folder you chose, and `%LOCALAPPDATA%\ReCoF Launcher`. The one documented exception is `shortcuts.vdf`, for adding ReCoF to Steam as a non Steam game, which is opt in, requires Steam to be closed, and backs the file up first. Outside files, the only system setting it changes is the Windows Security exclusions above, and only when you accept them.
3. No retail game file is ever distributed or downloaded. The base game always comes from your own copy, and a release carries only ReCoF's rebuilt binaries (the rebuilt `CoFLaunchApp.exe` includes the images and sounds of the retail settings dialog).
4. Every download is verified by signature and hash before it is used. If any check fails, nothing is installed.
5. No operation may leave a half finished installation.
6. ReCoF is never installed inside the Steam folder or in `Program Files`.

## Requirements

- Windows 10 or 11, 64 bit, or Linux on x86_64 with Steam (Arch, Fedora, Debian, Ubuntu and the distributions based on them, openSUSE, SteamOS, Bazzite).
- Cry of Fear on Steam, build 5821301 (retail 1.6a). On Linux, Steam installs it through Steam Play.
- Free disk space for a full copy of the game, about 4.4 GiB, plus room for the version store and backups. The launcher measures this and tells you before it starts.

No Visual C++ redistributable and no .NET runtime are needed: the launcher is a single executable of about 7 MB, built against the static CRT. See [docs/binary-size.md](docs/binary-size.md) for what that is made of and what was measured to get there.

## Installing

Every [release](https://github.com/caixax/ReCoF-Launcher/releases) has the same launcher in two forms:

- **`ReCoF-Launcher-<version>-setup.exe`** installs it for your Windows user in `%LOCALAPPDATA%\Programs\ReCoF Launcher`, with a Start menu entry, an optional desktop shortcut, and an entry in the list of installed apps. It needs no administrator rights, which is also what lets the launcher update itself in that folder.
- **`ReCoF-Launcher.exe`** is the portable launcher: one file, nothing to install. Put it in any folder you can write to.

Both keep their settings, save backups and downloaded releases in `%LOCALAPPDATA%\ReCoF Launcher`, and both update themselves from GitHub Releases. Uninstalling the launcher leaves a ReCoF copy where it is, so remove that first from Maintenance, Uninstall if you want it gone too. The uninstaller removes the launcher's settings and downloads only when asked, and never the save backups.

Each release also has `SHA256SUMS` and its PGP signature `SHA256SUMS.asc`, made with the ReCoF release key (`ReCoF releases (caixax)`, fingerprint `AAA8 6952 0011 4022 91AE  6B18 2531 3F84 3590 FF2A`). How to check them is in the ReCoF README, [Verifying a download](https://github.com/caixax/ReCoF#verifying-a-download).

### Linux

```sh
curl -fsSL https://recof.dev/install.sh | bash
```

`recof.dev/install.sh` points at the script in the latest release, so `curl -fsSL https://github.com/caixax/ReCoF-Launcher/releases/latest/download/install.sh | bash` does the same.

[`installer/install.sh`](installer/install.sh) reads `/etc/os-release`, offers to install Steam if it is missing (the way your distribution does it, and only after you say yes; on SteamOS, Bazzite and other read only systems it never touches the system), checks the release's Ed25519 signature with OpenSSL and every file's SHA-256, and installs the launcher for your user only: `~/.local/share/recof-launcher`, a link in `~/.local/bin/recof-launcher`, and a menu entry. Run it again to update by hand; `--uninstall` removes the launcher; `--help` lists the rest. The launcher keeps its settings, backups and downloads in `~/.local/share/ReCoF Launcher` and updates itself like the Windows one.

The game itself stays the Windows build: the launcher starts ReCoF's `cof.exe` through Proton, the way Steam starts a Windows game, from your own Steam install (Proton and the Steam Linux Runtime are free Steam tools, and the launcher offers to install them through Steam when they are missing). Proton 11.0 is recommended; any other build installed in Steam or in `compatibilitytools.d` (GE-Proton) can be chosen in Launch options, Proton. The launcher always sets `WINEDLLOVERRIDES=opengl32=n,b`, so Wine loads ReCoF's own `opengl32.dll`: without it the flashlight, the phone light and the dynamic lights are gone. The Wine prefix lives in `~/.local/share/ReCoF Launcher/proton`, never in Steam's own folders.

Desktop shortcuts and Add to Steam start the launcher with `--play`, which starts the game with the saved options and closes, so a shortcut in Steam also works from the Steam Deck's Game Mode.

## Building

```sh
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

The executable lands in `target/x86_64-pc-windows-msvc/release/ReCoF-Launcher.exe`. On Linux, `cargo build --release --package recof-launcher` builds `target/release/ReCoF-Launcher`; it needs only a C compiler (for `ring`), since X11, Wayland and OpenGL are loaded at run time. Releases are built on Ubuntu 22.04, so the launcher runs on any distribution with glibc 2.35 or newer.

Useful commands:

```sh
cargo test --workspace          # unit and integration tests
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cargo xtask check-dashes        # repository rule, see below
cargo xtask detect --measure    # what the launcher sees on this machine
cargo xtask help                # every command
```

`cargo xtask detect` is the first thing to run when something is not found: it prints the Steam path, every library, the app manifest, the hash of each in scope file and the space check, which is also what the bug report collects.

## Working on this repository

After cloning, enable the versioned hooks:

```sh
git config core.hooksPath .githooks
```

The `commit-msg` hook strips attribution trailers and rejects commit messages containing an em dash or an en dash.

**No em dashes (U+2014) and no en dashes (U+2013) anywhere in this repository**, including code, comments, documentation, translation files and UI strings. Use a comma, a colon, parentheses or a plain hyphen. This is enforced by `cargo xtask check-dashes`, by the `no_dashes` test, by the `commit-msg` hook, and by CI.

## Layout

| Path | Contents |
|---|---|
| `crates/recof-core` | Install, verification, journal, update and backup logic. No UI. |
| `crates/recof-platform` | The only crate allowed to touch platform APIs. Windows and Linux backends. |
| `crates/recof-launcher` | The egui application and the embedded translations. |
| `xtask` | Release tooling: key generation, packing, signing, repository checks. |
| `installer/` | The Windows installer (NSIS) and the Linux install script. |
| `docs/` | How releases are made, what the binary size is made of, and ideas not implemented. |

## Translating

Translations live in `crates/recof-launcher/i18n/<locale>.ftl`, one [Fluent](https://projectfluent.org/) file per language, embedded in the binary. English is the source language. Languages other than English and Spanish are machine assisted first drafts and are marked in the file as pending review by a native speaker. Corrections are very welcome.

## Making a release

Documented in [docs/releases.md](docs/releases.md). In short: generate the signing key once with `cargo xtask keygen`, keep the private half out of the repository, and let `cargo xtask pack-recof` or `pack-launcher` build the archive, the manifest and the signature. Pushing a `v*` tag does the launcher's own release through CI. Once it is published, `python tools/pgp_sign_release.py --repo caixax/ReCoF-Launcher --tag v<version>` from the ReCoF checkout adds `SHA256SUMS` and `SHA256SUMS.asc`; CI never holds that key.

## Out of scope for now

- LiveSplit, autosplitters and speedrun tooling.
- A native Linux build of the game itself: on Linux the launcher is native and the game runs through Proton.
- Saving space with hardlinks or shared assets. See [docs/ideas.md](docs/ideas.md).
- Installing ReCoF inside the Steam folder.

## Credits

The launcher draws its own look, so it runs with no artwork at all. The background it ships with is by Greez (https://www.steamgriddb.com/hero/2549), used with permission. See [CREDITS.md](CREDITS.md) for that permission, for the font, and for what to do if you add artwork of your own.

## License

MIT, see [LICENSE](LICENSE). ReCoF itself is a separate project under its own terms; this launcher downloads nothing except what that project publishes.
