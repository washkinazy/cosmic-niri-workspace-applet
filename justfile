set positional-arguments
set shell := ["bash", "-eu", "-o", "pipefail", "-c"]

name := "niri-workspace-applet"
appid := "dev.washkinazy.NiriWorkspaceApplet"

build:
    cargo build --release --locked

check:
    cargo test --locked
    desktop-file-validate data/{{appid}}.desktop

# Install a prebuilt release for all users, or stage it under rootdir.
install rootdir="" prefix="/usr/local":
    install -Dvm0755 "${CARGO_TARGET_DIR:-target}/release/{{name}}" "$1${2%/}/bin/{{name}}"
    install -Dvm0644 data/{{appid}}.desktop "$1${2%/}/share/applications/{{appid}}.desktop"

# Install for the current user without sudo.
install-user:
    install -Dvm0755 "${CARGO_TARGET_DIR:-target}/release/{{name}}" "$HOME/.local/bin/{{name}}"
    install -Dvm0644 data/{{appid}}.desktop "${XDG_DATA_HOME:-$HOME/.local/share}/applications/{{appid}}.desktop"

uninstall rootdir="" prefix="/usr/local":
    rm -fv -- "$1${2%/}/bin/{{name}}" "$1${2%/}/share/applications/{{appid}}.desktop"

uninstall-user:
    rm -fv -- "$HOME/.local/bin/{{name}}" "${XDG_DATA_HOME:-$HOME/.local/share}/applications/{{appid}}.desktop"

# Prepare the versions in Cargo.toml, Cargo.lock, and the RPM spec from the PR title.
prepare-pr title:
    git fetch origin main
    python3 scripts/version.py prepare -- "$1"

# Prepare an explicitly requested major version.
version-major:
    git fetch origin main
    python3 scripts/version.py major

# Fast-forward local main and fetch published tags.
sync-main:
    git switch main
    git pull --ff-only --tags origin main

# Build a source RPM and validate the binary RPM with vendored dependencies.
rpm output:
    bash packaging/build-rpm.sh -ba "$1"

# Build the self-contained source RPM for COPR.
srpm output:
    bash packaging/build-rpm.sh -bs "$1"
