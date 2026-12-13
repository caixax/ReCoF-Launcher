#!/usr/bin/env bash
# ReCoF Launcher for Linux: install, update or remove.
#
#   curl -fsSL https://recof.dev/install.sh | bash
#
# What it does, in order:
#   1. Reads /etc/os-release to know the distribution family (Arch, Fedora,
#      Debian and Ubuntu, openSUSE, or an immutable system such as SteamOS
#      or Bazzite, where it never touches the system).
#   2. Checks that Steam is installed. Cry of Fear comes from Steam and the
#      game runs through Steam's Proton. If Steam is missing it shows the
#      commands for your distribution and runs them only if you say yes.
#   3. Downloads the launcher from its GitHub release, checks the release's
#      Ed25519 signature with OpenSSL and every file's SHA-256 against it.
#   4. Installs for your user only, without root: the launcher in
#      ~/.local/share/recof-launcher, a link in ~/.local/bin, a menu entry
#      and its icon. The launcher updates itself from then on.
#
# Run it again to update. Options:
#   --uninstall      remove the launcher (your game copy, saves and the
#                    launcher's settings stay where they are)
#   --yes            answer yes to every question
#   --no-steam       do not offer to install Steam
#   --version TAG    install this release (for example v1.1.0) instead of
#                    the latest one
#   --dry-run        say what would happen and change nothing
#   --from DIR, --public-key KEY
#                    install from files in DIR checked against KEY instead
#                    of the release; for testing the script
#
# Source: https://github.com/caixax/ReCoF-Launcher/blob/master/installer/install.sh

set -euo pipefail

REPO="caixax/ReCoF-Launcher"
# recof-2026b, the key every ReCoF Launcher release is signed with: the
# raw Ed25519 public key, as in keys/recof-2026b.public.key.
PUBLIC_KEY="60GwfoSleqJGAyY4qnNvwCDr5bz680Kqc8foe0BVemI="

MANIFEST="recof-launcher-linux-manifest.json"
BINARY_ASSET="ReCoF-Launcher-linux-x86_64"
BINARY_NAME="ReCoF-Launcher"
ICON_NAME="recof-launcher.png"

DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
INSTALL_DIR="$DATA_HOME/recof-launcher"
BIN_DIR="$HOME/.local/bin"
LINK="$BIN_DIR/recof-launcher"
DESKTOP_FILE="$DATA_HOME/applications/recof-launcher.desktop"
ICON_FILE="$DATA_HOME/icons/hicolor/64x64/apps/recof-launcher.png"

ASSUME_YES=0
OFFER_STEAM=1
DRY_RUN=0
UNINSTALL=0
VERSION=""
FROM_DIR=""

FAMILY=""
DISTRO_NAME=""
IMMUTABLE=0
WORK=""

say() { printf '%s\n' "$*"; }
step() { printf '\n==> %s\n' "$*"; }
warn() { printf 'warning: %s\n' "$*" >&2; }
die() {
    printf 'error: %s\n' "$*" >&2
    exit 1
}

# Questions are read from the terminal, not from stdin, which is this
# script itself when it is piped from curl.
ask() {
    local question="$1" answer
    if [ "$ASSUME_YES" = 1 ]; then
        return 0
    fi
    if ! have_tty; then
        warn "no terminal to ask \"$question\"; answering no (use --yes to answer yes)"
        return 1
    fi
    printf '%s [y/N] ' "$question" > /dev/tty
    read -r answer < /dev/tty || answer=""
    case "$answer" in
        y | Y | yes | YES | Yes) return 0 ;;
        *) return 1 ;;
    esac
}

# Whether there is a terminal to talk to (there is none in CI or cron).
have_tty() {
    { : < /dev/tty; } 2> /dev/null
}

# Runs a command as root, through sudo or doas, after showing it. Its
# input is the terminal, so a package manager's own questions (and sudo's
# password prompt) reach the user even though stdin is this script.
as_root() {
    say "    \$ $*"
    if [ "$DRY_RUN" = 1 ]; then
        return 0
    fi
    local runner=""
    if [ "$(id -u)" != 0 ]; then
        if command -v sudo > /dev/null 2>&1; then
            runner="sudo"
        elif command -v doas > /dev/null 2>&1; then
            runner="doas"
        else
            die "this needs root and neither sudo nor doas is installed"
        fi
    fi
    if have_tty; then
        $runner "$@" < /dev/tty
    else
        $runner "$@"
    fi
}

parse_args() {
    while [ $# -gt 0 ]; do
        case "$1" in
            --yes | -y) ASSUME_YES=1 ;;
            --no-steam) OFFER_STEAM=0 ;;
            --dry-run) DRY_RUN=1 ;;
            --uninstall) UNINSTALL=1 ;;
            --version)
                [ $# -ge 2 ] || die "--version needs a tag, for example v1.1.0"
                VERSION="$2"
                shift
                ;;
            --from)
                [ $# -ge 2 ] || die "--from needs a folder"
                FROM_DIR="$2"
                shift
                ;;
            --public-key)
                [ $# -ge 2 ] || die "--public-key needs a key"
                PUBLIC_KEY="$2"
                shift
                ;;
            --help | -h)
                sed -n '2,/^$/p' "$0" 2> /dev/null | sed 's/^# \{0,1\}//'
                exit 0
                ;;
            *) die "unknown option $1 (see --help)" ;;
        esac
        shift
    done
}

# ---------------------------------------------------------------------------
# The distribution

detect_distro() {
    local file="" id="" like="" word
    for file in /etc/os-release /usr/lib/os-release; do
        [ -r "$file" ] && break
    done
    if [ -r "$file" ]; then
        # The file is shell variable assignments, read in a subshell.
        # shellcheck disable=SC1090
        id="$(. "$file" && printf '%s' "${ID:-}")"
        # shellcheck disable=SC1090
        like="$(. "$file" && printf '%s' "${ID_LIKE:-}")"
        # shellcheck disable=SC1090
        DISTRO_NAME="$(. "$file" && printf '%s' "${PRETTY_NAME:-${NAME:-$id}}")"
    fi

    if [ -e /run/ostree-booted ] || command -v transactional-update > /dev/null 2>&1; then
        IMMUTABLE=1
    fi

    case "$id" in
        steamos | holo | bazzite | aurora | bluefin) FAMILY="immutable" ;;
        arch | cachyos | endeavouros | manjaro | garuda | artix | arcolinux) FAMILY="arch" ;;
        fedora | nobara | ultramarine) FAMILY="fedora" ;;
        debian | ubuntu | linuxmint | pop | zorin | elementary | neon | kali | pika | tuxedo) FAMILY="debian" ;;
        opensuse-tumbleweed | opensuse-slowroll | opensuse-leap | opensuse | suse) FAMILY="suse" ;;
        *)
            for word in $like; do
                case "$word" in
                    arch) FAMILY="arch" ;;
                    fedora | rhel) FAMILY="fedora" ;;
                    debian | ubuntu) FAMILY="debian" ;;
                    suse | opensuse) FAMILY="suse" ;;
                esac
                [ -n "$FAMILY" ] && break
            done
            ;;
    esac
    [ -n "$FAMILY" ] || FAMILY="unknown"
    if [ "$IMMUTABLE" = 1 ]; then
        FAMILY="immutable"
    fi
    [ -n "$DISTRO_NAME" ] || DISTRO_NAME="an unknown distribution"
}

# ---------------------------------------------------------------------------
# Steam

steam_installed() {
    local dir
    command -v steam > /dev/null 2>&1 && return 0
    for dir in "$HOME/.steam/root" "$HOME/.steam/steam" "$DATA_HOME/Steam" \
        "$HOME/.var/app/com.valvesoftware.Steam/data/Steam" \
        "$HOME/snap/steam/common/.local/share/Steam"; do
        [ -d "$dir/steamapps" ] && return 0
    done
    if command -v flatpak > /dev/null 2>&1 &&
        flatpak info com.valvesoftware.Steam > /dev/null 2>&1; then
        return 0
    fi
    return 1
}

install_steam_arch() {
    if ! grep -q '^\[multilib\]' /etc/pacman.conf; then
        say "Steam needs the multilib repository, which is not enabled in /etc/pacman.conf."
        ask "Enable multilib (a backup goes to /etc/pacman.conf.recof-backup)?" ||
            die "enable [multilib] in /etc/pacman.conf, then run this again"
        as_root cp /etc/pacman.conf /etc/pacman.conf.recof-backup
        as_root sed -i '/^#\[multilib\]/,/^#Include/ s/^#//' /etc/pacman.conf
    fi
    # Not --noconfirm: pacman asks which 32-bit Vulkan driver to install,
    # and the first one in its list (NVIDIA's) is wrong on AMD and Intel.
    as_root pacman -Sy --needed steam
}

install_steam_fedora() {
    local release
    release="$(rpm -E %fedora)"
    if ! rpm -q rpmfusion-nonfree-release > /dev/null 2>&1; then
        say "Steam comes from RPM Fusion's nonfree repository, which is not enabled."
        as_root dnf install -y \
            "https://mirrors.rpmfusion.org/free/fedora/rpmfusion-free-release-$release.noarch.rpm" \
            "https://mirrors.rpmfusion.org/nonfree/fedora/rpmfusion-nonfree-release-$release.noarch.rpm"
    fi
    as_root dnf install -y steam
}

install_steam_debian() {
    # Valve's own package works on Debian, Ubuntu and their derivatives;
    # it needs the i386 architecture for the 32-bit libraries.
    local deb="$WORK/steam.deb"
    as_root dpkg --add-architecture i386
    say "    downloading Valve's Steam package"
    if [ "$DRY_RUN" = 0 ]; then
        fetch "https://cdn.akamai.steamstatic.com/client/installer/steam.deb" "$deb"
        chmod 644 "$deb"
    fi
    as_root apt-get update
    as_root apt-get install -y "$deb"
}

install_steam_suse() {
    as_root zypper install -y steam
}

check_steam() {
    step "Steam"
    if steam_installed; then
        say "Steam is installed."
        return
    fi
    if [ "$OFFER_STEAM" = 0 ]; then
        warn "Steam is not installed; ReCoF needs it (Cry of Fear and Proton come from Steam)"
        return
    fi
    case "$FAMILY" in
        immutable)
            say "Steam is not installed. This system keeps its root read only, so this script"
            say "does not install system packages. Install Steam the way your system does"
            say "(it is already there on SteamOS and Bazzite), then run this again."
            return
            ;;
        unknown)
            say "Steam is not installed, and this script does not know how $DISTRO_NAME installs it."
            say "Install Steam from your distribution, then run this again."
            return
            ;;
    esac
    say "Steam is not installed. ReCoF needs it: Cry of Fear and Proton come from Steam."
    ask "Install Steam now (this uses sudo)?" || {
        warn "skipping Steam; install it before playing"
        return
    }
    "install_steam_$FAMILY"
}

# ---------------------------------------------------------------------------
# Download and verification

fetch() {
    local url="$1" out="$2"
    if command -v curl > /dev/null 2>&1; then
        curl -fsSL --retry 3 -o "$out" "$url"
    elif command -v wget > /dev/null 2>&1; then
        wget -q -O "$out" "$url"
    else
        die "neither curl nor wget is installed"
    fi
}

asset_url() {
    if [ -n "$VERSION" ]; then
        printf 'https://github.com/%s/releases/download/%s/%s' "$REPO" "$VERSION" "$1"
    else
        printf 'https://github.com/%s/releases/latest/download/%s' "$REPO" "$1"
    fi
}

get_asset() {
    local name="$1" out="$2"
    if [ -n "$FROM_DIR" ]; then
        cp "$FROM_DIR/$name" "$out" || die "$FROM_DIR has no $name"
    else
        fetch "$(asset_url "$name")" "$out" || die "could not download $name"
    fi
}

check_tools() {
    local tool missing=""
    for tool in openssl sha256sum base64 sed awk; do
        command -v "$tool" > /dev/null 2>&1 || missing="$missing $tool"
    done
    if [ -z "$FROM_DIR" ] && ! command -v curl > /dev/null 2>&1 && ! command -v wget > /dev/null 2>&1; then
        missing="$missing curl"
    fi
    if [ -n "$missing" ]; then
        die "missing:$missing. Install them with your package manager and run this again"
    fi
    # -rawin, which Ed25519 needs, came with OpenSSL 3.0.
    case "$(openssl version 2> /dev/null)" in
        "OpenSSL 1."* | "LibreSSL"*) die "OpenSSL 3.0 or newer is needed to check the signature ($(openssl version))" ;;
    esac
}

# The value of a "key": "value" pair in the signature or the manifest.
json_value() {
    sed -n "s/.*\"$1\": *\"\\([^\"]*\\)\".*/\\1/p" "$2" | head -n 1
}

# The sha256 of one file entry in the manifest: the "sha256" that follows
# its "path". The manifest is the launcher's own pretty printed JSON.
manifest_sha256() {
    awk -v path="\"path\": \"$1\"" '
        index($0, path) { found = 1; next }
        found && /"path":/ { exit }
        found && /"sha256":/ {
            sub(/.*"sha256": *"/, ""); sub(/".*/, ""); print; exit
        }' "$2"
}

verify_signature() {
    local manifest="$1" signature="$2"
    local pem="$WORK/key.pem" raw="$WORK/sig.bin" sig
    # The raw 32-byte key becomes a SubjectPublicKeyInfo: a fixed 12-byte
    # Ed25519 header, then the key.
    {
        printf -- '-----BEGIN PUBLIC KEY-----\n'
        {
            printf '\060\052\060\005\006\003\053\145\160\003\041\000'
            printf '%s' "$PUBLIC_KEY" | base64 -d
        } | base64 | tr -d '\n'
        printf '\n-----END PUBLIC KEY-----\n'
    } > "$pem"
    [ "$(json_value alg "$signature")" = "ed25519" ] || die "the signature is not an Ed25519 one"
    sig="$(json_value sig "$signature")"
    [ -n "$sig" ] || die "the signature file holds no signature"
    printf '%s' "$sig" | base64 -d > "$raw" || die "the signature is not valid base64"
    openssl pkeyutl -verify -pubin -inkey "$pem" -rawin -in "$manifest" -sigfile "$raw" > /dev/null 2>&1 ||
        die "the release's signature does not match: nothing was installed"
}

verify_file() {
    local name="$1" file="$2" manifest="$3" expected actual
    expected="$(manifest_sha256 "$name" "$manifest")"
    [ -n "$expected" ] || die "the manifest does not list $name"
    actual="$(sha256sum "$file" | awk '{print $1}')"
    [ "$expected" = "$actual" ] || die "$name does not match the signed manifest: nothing was installed"
}

# ---------------------------------------------------------------------------
# Install and remove

write_desktop_entry() {
    mkdir -p "$(dirname "$DESKTOP_FILE")"
    cat > "$DESKTOP_FILE" << EOF
[Desktop Entry]
Type=Application
Name=ReCoF Launcher
GenericName=Game launcher
Comment=Install, update and play ReCoF, the rebuilt Cry of Fear
Exec="$INSTALL_DIR/$BINARY_NAME"
Path=$INSTALL_DIR
Icon=recof-launcher
Terminal=false
Categories=Game;
StartupWMClass=recof-launcher
EOF
    if command -v update-desktop-database > /dev/null 2>&1; then
        update-desktop-database "$(dirname "$DESKTOP_FILE")" > /dev/null 2>&1 || true
    fi
}

install_launcher() {
    local manifest="$WORK/$MANIFEST" signature="$WORK/$MANIFEST.sig"
    local binary="$WORK/$BINARY_NAME" icon="$WORK/$ICON_NAME" version

    step "Downloading ReCoF Launcher"
    if [ "$DRY_RUN" = 1 ]; then
        say "Would download $MANIFEST, its signature, $BINARY_ASSET and $ICON_NAME from"
        say "$(asset_url "")"
        say "check them, and install into $INSTALL_DIR."
        return
    fi
    get_asset "$MANIFEST" "$manifest"
    get_asset "$MANIFEST.sig" "$signature"
    verify_signature "$manifest" "$signature"
    [ "$(json_value product "$manifest")" = "recof-launcher" ] || die "the manifest is not a launcher release"
    version="$(json_value version "$manifest")"
    say "Release $version, signature checked."

    get_asset "$BINARY_ASSET" "$binary"
    verify_file "$BINARY_NAME" "$binary" "$manifest"
    get_asset "$ICON_NAME" "$icon"
    verify_file "$ICON_NAME" "$icon" "$manifest"
    say "Files checked."

    step "Installing"
    mkdir -p "$INSTALL_DIR" "$BIN_DIR" "$(dirname "$ICON_FILE")"
    # Replaced by a rename, so a launcher that is open keeps running.
    install -m 755 "$binary" "$INSTALL_DIR/.$BINARY_NAME.new"
    mv -f "$INSTALL_DIR/.$BINARY_NAME.new" "$INSTALL_DIR/$BINARY_NAME"
    install -m 644 "$icon" "$ICON_FILE"
    ln -sfn "$INSTALL_DIR/$BINARY_NAME" "$LINK"
    write_desktop_entry
    say "ReCoF Launcher $version is in $INSTALL_DIR."

    case ":$PATH:" in
        *":$BIN_DIR:"*) ;;
        *) say "Note: $BIN_DIR is not in your PATH, so start it from your menu or as $LINK." ;;
    esac
}

uninstall_launcher() {
    step "Removing ReCoF Launcher"
    local path
    for path in "$LINK" "$DESKTOP_FILE" "$ICON_FILE" "$INSTALL_DIR"; do
        if [ -e "$path" ] || [ -L "$path" ]; then
            say "    removing $path"
            [ "$DRY_RUN" = 1 ] || rm -rf -- "$path"
        fi
    done
    say "Done. Your ReCoF copy, your saves and the launcher's settings and backups"
    say "($DATA_HOME/ReCoF Launcher) were left where they are."
}

main() {
    parse_args "$@"

    [ "$(uname -s)" = "Linux" ] || die "this installer is for Linux"
    if [ "$UNINSTALL" = 1 ]; then
        uninstall_launcher
        return
    fi
    case "$(uname -m)" in
        x86_64 | amd64) ;;
        *) die "ReCoF Launcher is built for x86_64 only, not $(uname -m)" ;;
    esac
    [ "$(id -u)" != 0 ] || die "run this as your own user, not as root: the launcher installs for one user"
    [ -n "${HOME:-}" ] || die "HOME is not set"

    detect_distro
    step "System"
    say "$DISTRO_NAME ($FAMILY)"

    check_tools
    WORK="$(mktemp -d)"
    trap 'rm -rf -- "$WORK"' EXIT

    check_steam
    install_launcher

    if [ "$DRY_RUN" = 0 ]; then
        step "Ready"
        say "Open ReCoF Launcher from your applications menu, or run: $LINK"
        say "It finds Cry of Fear in Steam, makes the ReCoF copy and starts it through Proton."
    fi
}

main "$@"
