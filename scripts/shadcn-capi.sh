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

# The interface in a target's header, without the lines that only name the target. A Windows DLL also exports the
# runtime's shared-memory bridge, which no other library here has and libshadcn's callers never use.
header_body() {
    tail -n +3 "$1" | tr -d '\r' | sed -E \
        -e 's/\[(IOS|ANDROID|LINUX|WINDOWS)-TARGET-ENTRY\]/[TARGET-ENTRY]/g; s/\[(IOS|ANDROID|LINUX|WINDOWS)-HOST-ABI\]/[HOST-ABI]/g' \
        -e '/^\/\/ Import slots \[WINUI-HOST-IMPORTS\]/d; /^\/\/ before osprey_main, which returns -2 /d' \
        -e '/^\/\/ The shared-memory bridge \[NATIVE-SHM-OWNERSHIP\]/d; /^\/\/ osp_native_open, /d' \
        -e '/^extern const void \*const osprey_native_bridge\[[0-9]+\];$/d' | cat -s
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
    local run_dir="$repo"
    if [[ "$target" == android-* ]] && [ ! -f "$repo/src/toolchain/compiler/bin/libosprey_runtime_${target//-/_}_arc.a" ]; then
        local ws=${OSPREY_WORKSPACE:-"$HOME/.cache/osprey-native/workspace"}
        [ -f "$ws/src/toolchain/compiler/bin/libosprey_runtime_${target//-/_}_arc.a" ] && run_dir="$ws"
    fi
    (cd "$run_dir" && "$bin" build "$capi_dir" --target="$target" -o "$dest/libshadcn$ext")
    test -f "$dest/libshadcn$ext"
    test -f "$dest/libshadcn.h"
    if [ "$target" = windows-x64 ]; then import_library "$dest"; fi
}

# A C program linked against a DLL loads it by the name inside it, and osprey names every DLL app.dll (Nimblesite/osprey#633).
# This import library names libshadcn.dll, so a program built with it starts.
import_library() {
    { printf 'LIBRARY libshadcn.dll\nEXPORTS\n'; sed '/^\/\//d' "$1/libshadcn.h" | grep -oE 'osprey_[A-Za-z0-9_]+\(' | tr -d '(' | sort -u; } > "$1/libshadcn.def"
    "${DLLTOOL:-dlltool}" -m i386:x86-64 -d "$1/libshadcn.def" -l "$1/libshadcn.lib"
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
            clang -std=c11 -Wall -Wextra -Werror -I"$dest" "$capi_dir/test.c" "$dest/libshadcn.lib" -o "$exe.exe"
            "$exe.exe"
            ;;
        *) echo "cannot natively execute target $target" >&2; exit 1 ;;
    esac
}

# The library's C interface is one file in git, so each system holds its own target's header to it.
verify_header() {
    local kept="$capi_dir/libshadcn.h" made="$out_dir/$1/libshadcn.h"
    # Git may check the kept file out with Windows line endings.
    diff -u <(tr -d '\r' < "$kept") <(header_body "$made") || {
        echo "FAIL: the C header for $1 is not $kept. If the interface was meant to change, run: $0 header" >&2
        exit 1
    }
    echo "header: $1 has the interface in $kept"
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
    if [ "$target" = windows-x64 ]; then cp "$out_dir/$target/libshadcn.lib" "$stage/lib/"; fi
    cp "$out_dir/$target/libshadcn.h" "$stage/include/"
    # The class lists are shadcn's and sonner's, so no archive leaves without their notices: a missing file stops here.
    cp "$repo/src/osprey/packages/shadcn/LICENSE" "$repo/src/osprey/packages/shadcn/NOTICE.md" "$stage/"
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
    local link_lib="$tmp/lib/libshadcn.a"
    if [ "$target" = "windows-x64" ]; then
        ext=".dll"
        link_lib="$tmp/lib/libshadcn.lib"
        cp "$tmp/lib/libshadcn.dll" "$tmp/"
    fi
    clang -std=c11 -Wall -Wextra -Werror -I"$tmp/include" "$capi_dir/test.c" "$link_lib" \
        "${link_flags[@]}" -o "$tmp/consumer"
    "$tmp/consumer"
    if [ -f "$repo/src/osprey/examples/shadcn_guide/example.c" ]; then
        clang -std=c11 -Wall -Wextra -Werror -I"$tmp/include" "$repo/src/osprey/examples/shadcn_guide/example.c" "$link_lib" \
            "${link_flags[@]}" -o "$tmp/guide_example"
        local guide_out
        guide_out=$("$tmp/guide_example")
        printf '%s\n' "$guide_out" | grep -qx 'abi=1' || { echo "FAIL: C guide example missing abi=1: $guide_out" >&2; exit 1; }
        printf '%s\n' "$guide_out" | grep -q '^button-outline-sm-hover-focus={"version":1,"ok":{' || { echo "FAIL: C guide example unexpected style line: $guide_out" >&2; exit 1; }
        local doc code
        doc=$(cat "$repo/docs/guides/shadcn.md")
        for src in "$repo/src/osprey/examples/shadcn_guide/main.ospml" "$repo/src/osprey/examples/shadcn_guide/example.c"; do
            code=$(cat "$src")
            [[ "$doc" == *"$code"* ]] || { echo "FAIL: docs/guides/shadcn.md does not contain verbatim $src" >&2; exit 1; }
        done
    fi
    echo "cleanroom: built and verified C consumer + guide example + docs parity from $archive alone"
}

shadcn_inputs=(scripts/osprey-version scripts/shadcn-capi.sh src/osprey/packages/shadcn/LICENSE src/osprey/packages/shadcn/NOTICE.md src/osprey/packages/design/src src/osprey/packages/shadcn/src src/osprey/packages/shadcn/capi)

shadcn_changed() {
    local prev=${1:-}
    local git_repo="$repo"
    [ -d "$repo/.split/.git" ] && git_repo="$repo/.split"
    if [ -z "$prev" ] || ! git -C "$git_repo" rev-parse -q --verify "$prev^{commit}" >/dev/null; then
        return 0
    fi
    ! git -C "$git_repo" diff --quiet "$prev" HEAD -- "${shadcn_inputs[@]}"
}

carry_or_build() {
    local target=$1 pkg_out=$2 prev=${3:-} scripts="$repo/scripts"
    if shadcn_changed "$prev"; then
        build_target "$target"
        verify_header "$target"
        package_target "$target" "$pkg_out"
        return
    fi
    [ -f "$scripts/carried.sh" ] || scripts="$repo/.split/scripts"
    local fetched
    fetched=$(bash "$scripts/carried.sh" "$prev" "osprey-shadcn-capi-${prev#v}-$target.tar.gz" "$out_dir/carry-$target")
    mkdir -p "$pkg_out"
    cp "$fetched" "$pkg_out/osprey-shadcn-capi-$version-$target.tar.gz"
    echo "carried: libshadcn for $target, unchanged since $prev"
}

case "$cmd" in
    changed)
        shadcn_changed "${1:-}" && echo true || echo false
        ;;
    release)
        target=${1:-$(host_target)}
        pkg_out=${2:-"$out_dir/dist"}
        prev=${3:-}
        carry_or_build "$target" "$pkg_out" "$prev"
        ;;
    build)
        target=${1:-$(host_target)}
        build_target "$target"
        ;;
    test)
        target=$(host_target)
        targets=("$target")
        if [ "$target" = "macos" ]; then
            targets+=(ios ios-sim)
            ws=${OSPREY_WORKSPACE:-"$HOME/.cache/osprey-native/workspace"}
            ndk=${ANDROID_NDK_HOME:-$(ls -d "$HOME/Library/Android/sdk/ndk"/* 2>/dev/null | sort | tail -n 1 || true)}
            if [ -n "$ndk" ] && { [ -f "$repo/src/toolchain/compiler/bin/libosprey_runtime_android_arm64_arc.a" ] || [ -f "$ws/src/toolchain/compiler/bin/libosprey_runtime_android_arm64_arc.a" ]; }; then
                export ANDROID_NDK_HOME="$ndk"
                targets+=(android-arm64 android-x64)
            fi
        fi
        pids=()
        for one in "${targets[@]}"; do
            build_target "$one" &
            pids+=("$!")
        done
        for pid in "${pids[@]}"; do wait "$pid"; done
        for one in "${targets[@]}"; do verify_header "$one"; done
        link_and_run_c "$target"
        ;;
    header)
        target=$(host_target)
        build_target "$target"
        kept="$repo/.split/src/osprey/packages/shadcn/capi/libshadcn.h"
        [ -d "$repo/.split" ] || kept="$capi_dir/libshadcn.h"
        header_body "$out_dir/$target/libshadcn.h" > "$kept"
        ;;
    wasm)
        mkdir -p "$out_dir/wasm"
        "$bin" build "$wasm_dir" --target=wasm32 -o "$out_dir/wasm/shadcn.wasm"
        wasm-validate "$out_dir/wasm/shadcn.wasm" # WABT's: a system without it fails here.
        node "$wasm_dir/test.mjs" "$out_dir/wasm/shadcn.wasm"
        ;;
    parity)
        target=$(host_target)
        mkdir -p "$out_dir/wasm"
        build_target "$target" &
        pid_native=$!
        "$bin" build "$wasm_dir" --target=wasm32 -o "$out_dir/wasm/shadcn.wasm" &
        pid_wasm=$!
        wait "$pid_native"
        wait "$pid_wasm"
        link_and_run_c "$target"
        node "$capi_dir/parity.mjs" "$bin" "$capi_dir/batch" "$out_dir/$target/test_shadcn_capi" "$wasm_dir/test.mjs" "$out_dir/wasm/shadcn.wasm"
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
        echo "usage: $0 {build [target]|test|header|wasm|parity|package [target] [out-dir]}" >&2
        exit 2
        ;;
esac
