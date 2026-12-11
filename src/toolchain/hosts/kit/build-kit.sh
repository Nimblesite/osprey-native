#!/usr/bin/env bash
# Builds one host kit ([NATIVE-KIT-ARCHIVE]): the host as a developer receives it, with the
# kit.json `osprey-native` follows. Run in an Osprey workspace (scripts/workspace.sh).
#   build-kit.sh <host> <dist>     writes <dist>/osprey-host-<host>-<platform>.tar.gz
# <host> is gpui, ferroui, winui, web, swift or android. OSPREY_NATIVE_VERSION names the
# release (0.0.0-dev otherwise), OSPREY_BIN the compiler and OSPREY_PIN the compiler release the kit is
# pinned to ([NATIVE-KIT-PIN]; what the compiler reports otherwise). With KIT_CARRY_FROM naming the previous
# release, a kit whose inputs did not change since it (scripts/kits-changed.sh) is that release's archive with
# this version in its kit.json, not built again [CI-SPEED-RELEASE-CARRY].
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../../.." && pwd)
host=${1:?build-kit.sh <host> <dist>}
mkdir -p "${2:?build-kit.sh <host> <dist>}"
dist=$(cd "$2" && pwd)
version=${OSPREY_NATIVE_VERSION:-0.0.0-dev}
compiler=${OSPREY_BIN:-osprey}
osprey=${OSPREY_PIN:-$("$compiler" --version | sed -n '1s/^osprey //p')}
[ -n "$osprey" ] || { echo "build-kit.sh: $compiler --version names no version" >&2; exit 1; }
hosts="$root/src/toolchain/hosts"
runtime="$root/src/toolchain/compiler/runtime"
case "$(uname -s)" in
    Darwin) system=macos ;;
    Linux) system=linux ;;
    MINGW* | MSYS* | CYGWIN*) system=windows ;;
    *) echo "build-kit.sh: no kits are built on $(uname -s)" >&2; exit 2 ;;
esac
case "$(uname -m)" in
    arm64 | aarch64) machine=arm64 ;;
    *) machine=x64 ;;
esac
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT

# The Mac ARC runtime an application's library is linked with: beside the compiler, or OSPREY_RUNTIME_DIR.
runtime_archive() {
    local folder=${OSPREY_RUNTIME_DIR:-$(dirname "$(python3 -c 'import os,shutil,sys; print(os.path.realpath(shutil.which(sys.argv[1]) or sys.argv[1]))' "$compiler")")/../lib}
    cp "$folder/libosprey_runtime_macos_arc.a" "$1"
}

# A Rust host that loads the application: <crate folder> <binary> [cargo arguments]. OSPREY_KIT_CARGO_ARGS adds
# cargo arguments for a CI build that shares the unit tests' compiled crates (#38).
desktop() {
    local crate=$1 binary=$2 suffix='' target=${CARGO_TARGET_DIR:-$1/target} abi="$runtime/native_abi.h"
    if [ "$system" = windows ]; then
        suffix=.exe
        abi=$(cygpath -m "$abi")
    fi
    # The target folder is named: a workspace's cargo configuration may point a crate's build elsewhere.
    local extra
    read -ra extra <<< "${OSPREY_KIT_CARGO_ARGS:-}"
    (cd "$crate" && OSPREY_HOST_KIT=1 OSPREY_NATIVE_ABI="$abi" cargo build --release --target-dir "$target" "${@:3}" ${extra[@]+"${extra[@]}"})
    mkdir -p "$stage/bin"
    cp "$target/release/$binary$suffix" "$stage/bin/"
    [ "$system" = windows ] && return
    cp "$here/app_shim.c" "$stage/"
    if [ "$system" = macos ]; then mkdir -p "$stage/lib" && runtime_archive "$stage/lib/"; fi
}

case "$host" in
    web | android) platform=any ;;
    swift | ios) platform=macos ;;
    *) platform="$system-$machine" ;;
esac
archive="osprey-host-$host-$platform.tar.gz"

# [CI-SPEED-RELEASE-CARRY] The previous release's kit, restamped, when nothing it is built from changed.
carried() {
    local repo="$root/.split" from=$stage/carried
    [ -n "${KIT_CARRY_FROM:-}" ] || return 1
    [ -d "$repo/scripts" ] || repo=$root
    [ -z "$(bash "$repo/scripts/kits-changed.sh" "$KIT_CARRY_FROM" "$host")" ] || return 1
    mkdir -p "$from/kit"
    gh release download "$KIT_CARRY_FROM" --repo Nimblesite/osprey-native --pattern "$archive" --dir "$from" || {
        # Unchanged, so this job laid nothing to build it with: refuse rather than build without it.
        echo "build-kit.sh: $host is unchanged since $KIT_CARRY_FROM, whose release has no $archive to carry" >&2
        exit 1
    }
    tar -xzf "$from/$archive" -C "$from/kit"
    local kit_json="$from/kit/kit.json"
    [ "$system" != windows ] || kit_json=$(cygpath -m "$kit_json")
    python3 -c 'import json, sys
path, version = sys.argv[1:]
with open(path, encoding="utf-8") as fh: kit = json.load(fh)
kit["version"] = version
with open(path, "w", encoding="utf-8") as fh: json.dump(kit, fh)' "$kit_json" "$version"
    tar -czf "$dist/$archive" -C "$from/kit" .
    echo "build-kit.sh: $host carried over from $KIT_CARRY_FROM, unchanged since it" >&2
    echo "$dist/$archive"
}
if carried; then exit 0; fi

case "$host" in
    gpui)
        python3 "$hosts/gpui/dependencies.py"
        desktop "$hosts/gpui" osprey-gpui ;;
    ferroui)
        fetch_script="$root/.split/scripts/released-ferroui-capi.sh"
        [ -f "$fetch_script" ] || fetch_script="$root/scripts/released-ferroui-capi.sh"
        capi_prefix=${FERROUI_CAPI_PREFIX:-$(bash "$fetch_script")}
        capi_env="$capi_prefix"
        if [ "$system" = windows ]; then
            capi_env=$(cygpath -m "$capi_prefix")
            capi_prefix=$(cygpath -u "$capi_prefix")
        fi
        FERROUI_CAPI_PREFIX="$capi_env" desktop "$root/src/toolchain/hosts/ferroui" ferroui-osprey-native --features desktop
        case "$system" in
            macos)
                mkdir -p "$stage/lib"
                cp "$capi_prefix/lib/libferroui_capi.dylib" "$stage/lib/" ;;
            linux)
                mkdir -p "$stage/lib"
                cp "$capi_prefix/lib/libferroui_capi.so" "$stage/lib/" ;;
            windows)
                cp "$capi_prefix/lib/ferroui_capi.dll" "$stage/bin/" ;;
        esac ;;
    ferroui-capi)
        # [FERROUI-CAPI-HOST] FerroUI's C library alone: the host is Osprey source the launcher lays (`@capi`).
        [ "$system" != windows ] || { echo "build-kit.sh: the FerroUI C ABI kit is built on macOS and Linux" >&2; exit 2; }
        # This repository's scripts sit in .split when the workspace is laid over ospreylang (scripts/workspace.sh).
        fetch="$root/.split/scripts/released-ferroui-capi.sh"
        [ -f "$fetch" ] || fetch="$root/scripts/released-ferroui-capi.sh"
        prefix=${FERROUI_CAPI_PREFIX:-$(bash "$fetch")}
        mkdir -p "$stage/lib"
        cp "$prefix"/lib/libferroui_capi.* "$stage/lib/"
        cp "$prefix/LICENSE" "$stage/LICENSE-FerroUI"
        if [ "$system" = macos ]; then
            # Found through the loader path the kit sets, then signed again: arm64 refuses a changed, unsigned library.
            install_name_tool -id @rpath/libferroui_capi.dylib "$stage/lib/libferroui_capi.dylib" 2>/dev/null
            codesign --force --sign - "$stage/lib/libferroui_capi.dylib"
        fi ;;
    winui)
        dotnet publish "$hosts/winui/OspreyHost" -c Release --nologo -v quiet
        mkdir -p "$stage/host"
        cp -R "$hosts/winui/OspreyHost/bin/Release/"*/win-x64/publish/. "$stage/host/" ;;
    web)
        node "$hosts/web/scripts/build.mjs" --kit "$stage"
        rm -f "$stage/styles.cjs" ;;
    swift)
        cp -R "$hosts/swift/Package.swift" "$hosts/swift/Sources" "$hosts/swift/app-icon.sh" "$here/swift/build.sh" "$stage/"
        cp "$runtime/native_bridge.h" "$runtime/native_abi.h" "$stage/Sources/OspreyViewApp/include/" ;;
    ios)
        cp -R "$hosts/swift/Package.swift" "$hosts/swift/Sources" "$here/ios/build.sh" "$here/ios/run.sh" "$stage/"
        cp "$runtime/native_bridge.h" "$runtime/native_abi.h" "$stage/Sources/OspreyViewApp/include/" ;;
    android)
        cp -R "$hosts/android/host" "$hosts/android/build.gradle" "$hosts/android/settings.gradle" "$hosts/android/gradle.properties" "$stage/"
        cp "$here/android/build.sh" "$here/android/run.sh" "$root/scripts/mobile/gradlew" "$root/scripts/mobile/android-env.sh" "$stage/"
        mkdir -p "$stage/include" "$stage/runtime"
        cp "$runtime/native_bridge.h" "$runtime/native_abi.h" "$stage/include/"
        # The Android runtime archives no compiler release ships yet, built from this workspace's runtime.
        make -C "$root" _runtime_android_arm64_arc _runtime_android_x64_arc
        for slice in arm64 x64; do
            runtime_lib=$(find "$root/src/toolchain/compiler" -name "libosprey_runtime_android_${slice}_arc.a" -print -quit)
            [ -n "$runtime_lib" ] || { echo "build-kit.sh: no Android $slice runtime archive was built" >&2; exit 1; }
            cp "$runtime_lib" "$stage/runtime/"
        done ;;
    *) echo "build-kit.sh: unknown host $host" >&2; exit 2 ;;
esac
python3 "$here/manifest.py" "$host" "$platform" "$version" "$osprey" > "$stage/kit.json"
tar -czf "$dist/$archive" -C "$stage" .
echo "$dist/$archive"
