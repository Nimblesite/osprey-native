#!/usr/bin/env bash
# Fetches or builds once per pinned FerroUI revision the universal C ABI library (`ferroui-capi`)
# and caches ONLY the shared library + `ferroui.h` (~20 MB instead of a 3.5 GB Cargo target, #38).
# Prints the cached prefix directory (`<prefix>/lib`, `<prefix>/include/ferroui.h`).
set -euo pipefail

here=$(cd "$(dirname "$0")/.." && pwd)
rev=${FERROUI_CAPI_REV:-$(tr -d '[:space:]' < "$here/scripts/ferroui-capi-version")}
os=$(uname -s | tr '[:upper:]' '[:lower:]')
arch=$(uname -m)
cache_root=${FERROUI_CAPI_CACHE:-$HOME/.cache/osprey-native/ferroui-capi}
prefix="$cache_root/${rev}-${os}-${arch}"

case "$os" in
    darwin) lib_name="libferroui_capi.dylib" ;;
    linux) lib_name="libferroui_capi.so" ;;
    mingw*|msys*|cygwin*) lib_name="ferroui_capi.dll" ;;
    *) echo "Unsupported OS for ferroui-capi: $os" >&2; exit 1 ;;
esac

if [ -f "$prefix/lib/$lib_name" ] && [ -f "$prefix/include/ferroui.h" ]; then
    echo "$prefix"
    exit 0
fi

# Reuse a pre-existing local checkout if present, otherwise shallow-fetch into a temporary build dir.
work=$(mktemp -d "${TMPDIR:-/tmp}/ferroui-capi-build.XXXXXX")
cleanup() { rm -rf "$work"; }
trap cleanup EXIT

src="$work/FerroUI"
if [ -d "${FERROUI_SRC_DIR:-$HOME/.cache/osprey-native/ferroui-src}/.git" ] && \
   [ "$(git -C "${FERROUI_SRC_DIR:-$HOME/.cache/osprey-native/ferroui-src}" rev-parse HEAD 2>/dev/null || true)" = "$rev" ]; then
    src="${FERROUI_SRC_DIR:-$HOME/.cache/osprey-native/ferroui-src}"
else
    mkdir -p "$src"
    git -C "$src" init --quiet
    git -C "$src" fetch --quiet --depth 1 https://github.com/wieslawsoltes/FerroUI.git "$rev"
    git -C "$src" -c advice.detachedHead=false checkout --quiet FETCH_HEAD
    # ferroui-capi links ProGPU's Rust bindings, which live in that submodule (not its nested ones).
    git -C "$src" submodule update --quiet --init --depth 1 third_party/ProGPU
fi

target_dir="${FERROUI_CAPI_TARGET_DIR:-$work/target}"
# Run from inside $src so Cargo never inherits an enclosing Osprey workspace's .cargo/config.toml
# (which sets build.warnings = "deny" and would fail on upstream FerroUI crate warnings).
(cd "$src" && CARGO_TARGET_DIR="$target_dir" cargo build --release --locked -p ferroui-capi >&2)

mkdir -p "$prefix/lib" "$prefix/include"
cp "$target_dir/release/$lib_name" "$prefix/lib/$lib_name"
if [ -f "$target_dir/release/ferroui_capi.dll.lib" ]; then
    cp "$target_dir/release/ferroui_capi.dll.lib" "$prefix/lib/ferroui_capi.dll.lib"
fi
cp "$src/src/FerroUI.CApi/include/ferroui.h" "$prefix/include/ferroui.h"
[ -f "$src/LICENSE" ] && cp "$src/LICENSE" "$prefix/LICENSE"
[ -f "$src/NOTICE-PROJECT.md" ] && cp "$src/NOTICE-PROJECT.md" "$prefix/NOTICE-PROJECT.md"

echo "$prefix"
