#!/usr/bin/env bash
# The host's own JNI bridge, linked with an application for this computer's JVM, so the suites under
# host/src/test drive the real application through the same bridge.c an APK carries [NATIVE-SHM-VIEW].
# Each application's bridge lands in build/jvm/<name>, where `gradlew -Posprey.jvm=<name>` runs its suites: its folder's
# name, or OSPREY_ANDROID_NAME for an application built from an `app` folder inside its package.
#   [OSPREY_ANDROID_APP=<application folder>] [OSPREY_ANDROID_NAME=<name>] [OSPREY_BIN=<osprey>] jvm-bridge.sh   # Tally by default
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../../../.." && pwd)
app=${OSPREY_ANDROID_APP:-"$repo/src/osprey/examples/tally"}
compiler=${OSPREY_BIN:-"$repo/target/release/osprey"}
java=${JAVA_HOME:?jvm-bridge.sh: set JAVA_HOME to the JDK whose jni.h the bridge compiles against}
case "$(uname -s)-$(uname -m)" in
    Darwin-*) target=macos; system=darwin; library=libosprey_host.dylib ;;
    Linux-x86_64) target=linux-x64; system=linux; library=libosprey_host.so ;;
    Linux-aarch64 | Linux-arm64) target=linux-arm64; system=linux; library=libosprey_host.so ;;
    *) echo "jvm-bridge.sh: no Osprey desktop target for $(uname -s) $(uname -m)" >&2; exit 2 ;;
esac
out="$here/build/jvm/${OSPREY_ANDROID_NAME:-$(basename "$app")}"
mkdir -p "$out"
"$compiler" build "$app" --target="$target" --no-warnings -o "$out/app.a"
# glibc hides strdup and arc4random_buf under strict C11, where bionic and macOS show them.
cc -shared -fPIC -O2 -std=c11 -D_DEFAULT_SOURCE -D_FORTIFY_SOURCE=2 -fstack-protector-strong -Wall -Wextra -Werror \
    -I"$out" -I"$repo/src/toolchain/compiler/runtime" -I"$java/include" -I"$java/include/$system" \
    "$here/host/src/main/cpp/bridge.c" "$out/app.a" -lm -o "$out/$library"
