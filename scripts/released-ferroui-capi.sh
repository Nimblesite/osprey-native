#!/usr/bin/env bash
# [FERROUI-RAW] Resolves FerroUI's universal C ABI library (`libferroui_capi` + `ferroui.h` + LICENSE)
# from the Nimblesite/osprey release named in scripts/osprey-version: uses FERROUI_CAPI_PREFIX if set,
# then a matching Homebrew `ferroui-capi` install, otherwise downloads and caches the release tarball
# `ferroui-capi-<ver>-<platform>.tar.gz` from Nimblesite/osprey. Prints the prefix directory.
set -euo pipefail

here=$(cd "$(dirname "$0")/.." && pwd)
version=$(tr -d 'v[:space:]' < "$here/scripts/osprey-version")
[ -n "$version" ] || { echo "released-ferroui-capi.sh: scripts/osprey-version is empty" >&2; exit 1; }

case "$(uname -s)-$(uname -m)" in
    Darwin-arm64) platform=darwin-arm64; lib_name="libferroui_capi.dylib" ;;
    Linux-x86_64) platform=linux-x64; lib_name="libferroui_capi.so" ;;
    MINGW*-x86_64 | MSYS*-x86_64 | CYGWIN*-x86_64) platform=win32-x64; lib_name="ferroui_capi.dll" ;;
    *) echo "released-ferroui-capi.sh: ferroui-capi $version has no build for $(uname -s)-$(uname -m)" >&2; exit 2 ;;
esac

fix_macos_id() {
    local dylib="$1"
    if [ "$platform" = darwin-arm64 ] && command -v otool >/dev/null 2>&1; then
        local current
        current=$(otool -D "$dylib" | tail -n 1)
        if [ "$current" != "@rpath/libferroui_capi.dylib" ]; then
            install_name_tool -id @rpath/libferroui_capi.dylib "$dylib"
            codesign --force --sign - "$dylib" >/dev/null 2>&1 || true
        fi
    fi
}

valid_prefix() {
    local dir="$1"
    [ -f "$dir/lib/$lib_name" ] && [ -f "$dir/include/ferroui.h" ]
}

if [ -n "${FERROUI_CAPI_PREFIX:-}" ]; then
    prefix="$FERROUI_CAPI_PREFIX"
    if [ "$platform" = win32-x64 ] && command -v cygpath >/dev/null 2>&1; then
        prefix=$(cygpath -u "$prefix")
    fi
    valid_prefix "$prefix" || {
        echo "released-ferroui-capi.sh: FERROUI_CAPI_PREFIX=$FERROUI_CAPI_PREFIX lacks lib/$lib_name or include/ferroui.h" >&2
        exit 1
    }
    fix_macos_id "$prefix/lib/$lib_name"
    echo "$prefix"
    exit 0
fi

if [ "$platform" != win32-x64 ] && command -v brew >/dev/null 2>&1; then
    brew_versions=$(brew list --versions ferroui-capi 2>/dev/null || true)
    if printf '%s\n' "$brew_versions" | grep -Eq "(^| )${version}( |$)"; then
        brew_prefix=$(brew --prefix ferroui-capi 2>/dev/null || true)
        if [ -n "$brew_prefix" ] && valid_prefix "$brew_prefix"; then
            echo "$brew_prefix"
            exit 0
        fi
    fi
fi

cache_root=${FERROUI_CAPI_CACHE:-$HOME/.cache/osprey-native/ferroui-capi}
prefix="$cache_root/osprey-${version}-${platform}"

if valid_prefix "$prefix"; then
    fix_macos_id "$prefix/lib/$lib_name"
    echo "$prefix"
    exit 0
fi

archive="ferroui-capi-${version}-${platform}.tar.gz"
work=$(mktemp -d "${TMPDIR:-/tmp}/released-ferroui-capi.XXXXXX")
trap 'rm -rf "$work"' EXIT

if [ -n "${GH_TOKEN:-}" ] && [ -z "${FERROUI_CAPI_BASE_URL:-}" ] && command -v gh >/dev/null 2>&1; then
    gh release download "v${version}" --repo Nimblesite/osprey --pattern "$archive" --dir "$work"
else
    base_url=${FERROUI_CAPI_BASE_URL:-https://github.com/Nimblesite/osprey/releases/download}
    curl --fail --silent --show-error --location --proto =https \
        --output "$work/$archive" "${base_url}/v${version}/${archive}"
fi

tar_work="$work"
if [ "$platform" = win32-x64 ] && command -v cygpath >/dev/null 2>&1; then
    tar_work=$(cygpath -u "$work")
fi
tar -xzf "$tar_work/$archive" -C "$tar_work"

unpacked="$work/ferroui-capi-${version}-${platform}"
valid_prefix "$unpacked" || {
    echo "released-ferroui-capi.sh: $archive holds no ferroui-capi-${version}-${platform}/lib/$lib_name and include/ferroui.h" >&2
    exit 1
}

mkdir -p "$cache_root"
rm -rf "$prefix"
mv "$unpacked" "$prefix"
fix_macos_id "$prefix/lib/$lib_name"
echo "$prefix"
