#!/usr/bin/env bash
# Build, verify, cross-check parity (native == C == wasm32) and package binaries-only C ABI
# archives for @osprey/shadcn ([DESIGN-CORE-CABI], [DESIGN-CORE-WASM], [NATIVE-DISTRIBUTION]).
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
bin=${OSPREY_BIN:-osprey}
capi_dir="$repo/src/osprey/packages/shadcn/capi"
wasm_dir="$repo/src/osprey/packages/shadcn/wasm"
out_dir=${SHADCN_OUT:-"$repo/target/shadcn-capi"}
version=${SHADCN_CAPI_VERSION:-0.0.0-dev}

cmd=${1:-test}
shift || true

header_body() {
    # Every target's header must be identical apart from the first two comment lines naming the target.
    tail -n +3 "$1"
}

host_target() {
    case "$(uname -s)-$(uname -m)" in
        Darwin-arm64) echo "macos" ;;
        Linux-x86_64) echo "linux-x64" ;;
        Linux-aarch64) echo "linux-arm64" ;;
        MINGW*|MSYS*|CYGWIN*) echo "windows-x64" ;;
        *) echo "unsupported host $(uname -s)-$(uname -m)" >&2; exit 1 ;;
    esac
}

build_target() {
    local target=$1
    local dest="$out_dir/$target"
    mkdir -p "$dest"
    local ext=".a"
    [ "$target" = "windows-x64" ] && ext=".dll"
    "$bin" build "$capi_dir" --target="$target" -o "$dest/libshadcn$ext"
    test -f "$dest/libshadcn$ext"
    test -f "$dest/libshadcn.h"
}

link_and_run_c() {
    local target=$1
    local dest="$out_dir/$target"
    local exe="$dest/test_shadcn_capi"
    case "$target" in
        macos)
            clang -std=c11 -Wall -Wextra -Werror -I"$dest" "$capi_dir/test.c" "$dest/libshadcn.a" \
                -framework Metal -framework Foundation -o "$exe"
            "$exe"
            ;;
        linux-x64|linux-arm64)
            clang -std=c11 -Wall -Wextra -Werror -I"$dest" "$capi_dir/test.c" "$dest/libshadcn.a" \
                -lm -lpthread -ldl -o "$exe"
            "$exe"
            ;;
        windows-x64)
            clang -std=c11 -Wall -Wextra -Werror -I"$dest" "$capi_dir/test.c" "$dest/libshadcn.dll" -o "$exe.exe"
            "$exe.exe"
            ;;
        *) echo "cannot natively execute target $target" >&2; exit 1 ;;
    esac
}

verify_headers_match() {
    local ref=$1
    shift
    for other in "$@"; do
        diff -u <(header_body "$ref") <(header_body "$other") || {
            echo "FAIL: generated C header differs beyond target comment between $ref and $other" >&2
            exit 1
        }
    done
    echo "headers: identical across all built targets"
}

package_target() {
    local target=$1
    local pkg_out=${2:-"$out_dir/dist"}
    local stage="$out_dir/stage-$target"
    rm -rf "$stage"
    mkdir -p "$stage/lib" "$stage/include" "$pkg_out"
    local ext=".a"
    [ "$target" = "windows-x64" ] && ext=".dll"
    cp "$out_dir/$target/libshadcn$ext" "$stage/lib/"
    cp "$out_dir/$target/libshadcn.h" "$stage/include/"
    [ -f "$repo/src/osprey/packages/shadcn/LICENSE" ] && cp "$repo/src/osprey/packages/shadcn/LICENSE" "$stage/"
    [ -f "$repo/src/osprey/packages/shadcn/NOTICE.md" ] && cp "$repo/src/osprey/packages/shadcn/NOTICE.md" "$stage/"
    local archive="$pkg_out/osprey-shadcn-capi-$version-$target.tar.gz"
    tar -czf "$archive" -C "$stage" .
    # [NATIVE-DISTRIBUTION]: archives carry binaries and C header only, never Osprey source files.
    if tar -tzf "$archive" | grep -Eq '\.(osp|ospml)$'; then
        echo "FAIL: Osprey source file found inside $archive [NATIVE-DISTRIBUTION]" >&2
        exit 1
    fi
    echo "packaged: $archive"
}

test_package_cleanroom() {
    local target=$1
    local archive="$out_dir/dist/osprey-shadcn-capi-$version-$target.tar.gz"
    local tmp="$out_dir/cleanroom-$target"
    rm -rf "$tmp" && mkdir -p "$tmp"
    tar -xzf "$archive" -C "$tmp"
    local link_flags=()
    case "$target" in
        macos) link_flags=(-framework Metal -framework Foundation) ;;
        linux-*) link_flags=(-lm -lpthread -ldl) ;;
    esac
    local ext=".a"
    [ "$target" = "windows-x64" ] && ext=".dll"
    clang -std=c11 -Wall -Wextra -Werror -I"$tmp/include" "$capi_dir/test.c" "$tmp/lib/libshadcn$ext" \
        "${link_flags[@]}" -o "$tmp/consumer"
    "$tmp/consumer"
    echo "cleanroom: built and ran C consumer from $archive alone"
}

case "$cmd" in
    build)
        target=${1:-$(host_target)}
        build_target "$target"
        ;;
    test)
        target=$(host_target)
        build_target "$target"
        link_and_run_c "$target"
        if [ "$target" = "macos" ]; then
            build_target ios
            build_target ios-sim
            verify_headers_match "$out_dir/macos/libshadcn.h" "$out_dir/ios/libshadcn.h" "$out_dir/ios-sim/libshadcn.h"
        fi
        ;;
    wasm)
        mkdir -p "$out_dir/wasm"
        "$bin" build "$wasm_dir" --target=wasm32 -o "$out_dir/wasm/shadcn.wasm"
        if command -v wasm-validate >/dev/null 2>&1; then
            wasm-validate "$out_dir/wasm/shadcn.wasm"
        fi
        node "$wasm_dir/test.mjs" "$out_dir/wasm/shadcn.wasm"
        ;;
    parity)
        target=$(host_target)
        build_target "$target"
        link_and_run_c "$target"
        mkdir -p "$out_dir/wasm"
        "$bin" build "$wasm_dir" --target=wasm32 -o "$out_dir/wasm/shadcn.wasm"
        node "$capi_dir/parity.mjs" "$bin" "$capi_dir" "$out_dir/$target/test_shadcn_capi" "$wasm_dir/test.mjs" "$out_dir/wasm/shadcn.wasm"
        ;;
    package)
        target=${1:-$(host_target)}
        pkg_out=${2:-"$out_dir/dist"}
        build_target "$target"
        package_target "$target" "$pkg_out"
        if [ "$target" = "$(host_target)" ]; then
            test_package_cleanroom "$target"
        fi
        ;;
    *)
        echo "usage: $0 {build [target]|test|wasm|parity|package [target] [out-dir]}" >&2
        exit 2
        ;;
esac
