#!/usr/bin/env bash
set -euo pipefail

mode=$1
case "$mode" in
    -ba|-bs) ;;
    *) printf 'Choose -ba for source and binary RPMs or -bs for a source RPM\n' >&2; exit 2 ;;
esac
topdir=$(realpath -m -- "$2")
shift 2
name=cosmic-niri-workspace-applet
version=$(python3 scripts/version.py check --number)
archive="$name-$version"
workdir=$(mktemp -d)
trap 'rm -rf -- "$workdir"' EXIT

mkdir -p "$topdir/SOURCES" "$topdir/tmp" "$workdir/$archive"
cp -r -- Cargo.toml Cargo.lock LICENSE README.md data src packaging "$workdir/$archive/"
tar -C "$workdir" -czf "$topdir/SOURCES/$archive.tar.gz" "$archive"

(
    cd "$workdir/$archive"
    mkdir .cargo
    cargo vendor --locked vendor > .cargo/config.toml
    tar --zstd -cf "$topdir/SOURCES/$archive-vendor.tar.zst" .cargo vendor
)

rpmbuild "$mode" --define "_topdir $topdir" --define "_tmppath $topdir/tmp" "$@" "packaging/$name.spec"
