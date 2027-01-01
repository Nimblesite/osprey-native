#!/usr/bin/env bash
# Installs the released compiler at scripts/osprey-version into the current directory, an Osprey workspace. The
# release's archive holds the binary and its runtime archives side by side: all of it goes to target/release (BIN),
# where the compiler finds them, and the archives to compiler/lib, which the hosts read (OSPREY_RUNTIME_DIR). Nothing
# goes to compiler/bin: there the compiler expects objects built from source.
# CI's released-osprey action and .devcontainer/setup.sh run it. Usage: cd <workspace> && scripts/released-osprey.sh
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
version=$(tr -d 'v[:space:]' < "$here/scripts/osprey-version")
exe=
case "$(uname -s)-$(uname -m)" in
    Darwin-arm64) platform=darwin-arm64 ;;
    Linux-x86_64) platform=linux-x64 ;;
    MINGW*-x86_64 | MSYS*-x86_64) platform=win32-x64 exe=.exe ;;
    *) echo "osprey $version has no release for $(uname -s)-$(uname -m)" >&2; exit 1 ;;
esac
runs() { "target/release/osprey$exe" --version 2>/dev/null | grep -qF "osprey $version"; }
! runs || exit 0
archive="osprey-$version-$platform"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
curl -fsSL --retry 3 -o "$scratch/$archive.tar.gz" \
    "https://github.com/Nimblesite/osprey/releases/download/v$version/$archive.tar.gz"
tar -xzf "$scratch/$archive.tar.gz" -C "$scratch"
mkdir -p target/release src/toolchain/compiler/lib
cp -R "$scratch/$archive"/. target/release/
find "$scratch/$archive" -maxdepth 1 -name '*.a' -exec cp {} src/toolchain/compiler/lib/ \;
# The compiler keys the findings it keeps by its own path and time, so a fresh install would miss every one CI restored
# (osprey#1048). One time for every install; the cache's name already holds the version.
touch -t 202001010000 "target/release/osprey$exe"
runs || { echo "target/release/osprey$exe is not osprey $version" >&2; exit 1; }
