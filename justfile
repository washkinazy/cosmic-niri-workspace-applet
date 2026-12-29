set positional-arguments
set shell := ["bash", "-eu", "-o", "pipefail", "-c"]

name := "niri-workspace-applet"
appid := "dev.washkinazy.NiriWorkspaceApplet"

build:
    cargo build --release --locked

check:
    cargo test --locked
    desktop-file-validate data/{{appid}}.desktop

# Build and install a development copy for the current user.
install: _require-user build
    install -Dvm0755 "${CARGO_TARGET_DIR:-target}/release/{{name}}" "$HOME/.local/bin/{{name}}"
    install -Dvm0644 data/{{appid}}.desktop "${XDG_DATA_HOME:-$HOME/.local/share}/applications/{{appid}}.desktop"

# Remove the current user’s development copy.
uninstall: _require-user
    rm -fv -- "$HOME/.local/bin/{{name}}" "${XDG_DATA_HOME:-$HOME/.local/share}/applications/{{appid}}.desktop"

_require-user:
    test "$EUID" -ne 0 || { printf "%s\n" "Run this development recipe as your regular user." >&2; exit 1; }

# Fast-forward local main and fetch published tags.
sync-main:
    git switch main
    git pull --ff-only --tags origin main

# Build a source RPM and validate the binary RPM with vendored dependencies.
rpm output *flags:
    bash packaging/build-rpm.sh -ba "$@"

# Build the self-contained source RPM for COPR.
srpm output:
    bash packaging/build-rpm.sh -bs "$1"
