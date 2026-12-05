#!/usr/bin/env bash
# The Android kit's build step ([NATIVE-KIT-SOURCE]): compiles the application for both Android
# slices, links each into the host's shared library with the developer's own NDK and assembles
# the debug APK with Gradle. `osprey-native` calls it as kit.json says:
#   build.sh <osprey> <project> <build folder> <name> <derived project>
set -euo pipefail
kit=$(cd "$(dirname "$0")" && pwd)
compiler=$1 project=$2 build=$3 name=$4 derived=$5
source "$kit/android-env.sh"
# The host is built in the project's build folder, so the kit stays as it was fetched.
host="$build/host"
rm -rf "$host"
mkdir -p "$host" "$build/work"
cp -R "$kit/host" "$kit/build.gradle" "$kit/settings.gradle" "$kit/gradle.properties" "$host/"
# The compiler finds a runtime archive in `bin` under the folder it runs in; the kit carries the
# Android ones, built from the compiler release the kit is pinned to ([NATIVE-KIT-PIN]).
ln -sfn "$kit/runtime" "$build/work/bin"
for slice in arm64 x64; do
    if [[ "$slice" == arm64 ]]; then abi=arm64-v8a; triple=aarch64-linux-android26; else abi=x86_64; triple=x86_64-linux-android26; fi
    output="$build/native/$abi"
    native="$host/build/generated/jniLibs/$abi"
    mkdir -p "$output" "$native"
    (cd "$build/work" && "$compiler" build "$derived" --target="android-$slice" --memory=arc --no-warnings -o "$output/app.a")
    "$android_tools/clang" --target="$triple" -shared -fPIC -O2 -std=c11 \
        -D_FORTIFY_SOURCE=2 -fstack-protector-strong -Wall -Wextra -Werror \
        -Wl,--no-undefined -Wl,-z,max-page-size=16384 \
        -I"$output" -I"$kit/include" \
        "$host/host/src/main/cpp/bridge.c" "$output/app.a" -lm -ldl -llog \
        -o "$native/libosprey_host.so"
    "$android_tools/llvm-strip" --strip-unneeded "$native/libosprey_host.so"
done
assets="$host/host/src/main/assets"
rm -rf "$assets"
mkdir -p "$assets"
if [[ -d "$project/assets" ]]; then cp -R "$project/assets/." "$assets/"; fi
bash "$kit/gradlew" -p "$host" -Posprey.id="org.ospreylang.$name" -Posprey.name="$name" --console=plain :host:assembleDebug
cp "$host/host/build/outputs/apk/debug/host-debug.apk" "$build/$name.apk"
printf 'Android APK: %s\n' "$build/$name.apk"
