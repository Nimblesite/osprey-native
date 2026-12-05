#!/usr/bin/env bash
# Prints the path of osprey-pkg, the package client ([NATIVE-DISTRIBUTION]), fetched once from its
# release at the tag in osprey-pkg-version beside it and held to the digest pinned there.
#   osprey-pkg.sh [cache folder]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
# A Windows checkout may end each line with a carriage return; a tag or digest that kept it would match nothing.
read -r tag < "$here/osprey-pkg-version"
tag=${tag%$'\r'}
case "$(uname -s)-$(uname -m)" in
    Darwin-arm64) platform=darwin-arm64 ;;
    Linux-x86_64) platform=linux-x64 ;;
    MINGW*-x86_64 | MSYS*-x86_64 | CYGWIN*-x86_64) platform=win32-x64 ;;
    *) echo "osprey-pkg.sh: osprey-pkg $tag has no build for $(uname -s)-$(uname -m)" >&2; exit 2 ;;
esac
packed=tar.gz exe=
if [ "$platform" = win32-x64 ]; then packed=zip exe=.exe; fi
archive="osprey-pkg-$tag-$platform.$packed"
pinned=$(awk -v file="$archive" '{ sub(/\r$/, "") } $2 == file { print $1 }' "$here/osprey-pkg-version")
[ -n "$pinned" ] || { echo "osprey-pkg.sh: osprey-pkg-version pins no digest for $archive" >&2; exit 1; }
cache=${1:-$HOME/.cache/osprey-native/osprey-pkg}/$tag
# On Windows the folder is named as Windows names it (D:/...): the unzip on PATH may be Git's, whose
# /home is another folder, and the launcher that runs the printed path is a Windows program.
if [ "$platform" = win32-x64 ]; then cache=$(cygpath -m "$cache"); fi
binary="$cache/osprey-pkg-$tag-$platform/osprey-pkg$exe"
if [ ! -x "$binary" ]; then
    mkdir -p "$cache"
    curl --fail --silent --show-error --location --proto =https --output "$cache/$archive" \
        "https://github.com/Nimblesite/osprey-packages/releases/download/$tag/$archive"
    found=$( (sha256sum "$cache/$archive" 2>/dev/null || shasum -a 256 "$cache/$archive") | cut -d' ' -f1)
    [ "$found" = "$pinned" ] || { rm -f "$cache/$archive"; echo "osprey-pkg.sh: $archive has SHA-256 $found, not the pinned $pinned" >&2; exit 1; }
    case "$archive" in
        *.zip) unzip -q -o "$cache/$archive" -d "$cache" ;;
        *) tar -xzf "$cache/$archive" -C "$cache" ;;
    esac
fi
[ -x "$binary" ] || { echo "osprey-pkg.sh: $archive holds no $binary" >&2; exit 1; }
echo "$binary"
