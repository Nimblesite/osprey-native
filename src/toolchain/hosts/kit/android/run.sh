#!/usr/bin/env bash
# The Android kit's launch ([NATIVE-KIT-SOURCE]): installs the APK `build.sh` assembled on the one
# connected device, or the one OSPREY_ANDROID_SERIAL names, and opens the application.
#   run.sh <build folder> <name>
set -euo pipefail
kit=$(cd "$(dirname "$0")" && pwd)
build=$1 name=$2
source "$kit/android-env.sh"
adb="$android_sdk/platform-tools/adb"
serial=${OSPREY_ANDROID_SERIAL:-${ANDROID_SERIAL:-}}
if [[ -z "$serial" ]]; then
    serial=$("$adb" devices | awk 'NR>1 && $2=="device" {print $1}')
    [[ -n "$serial" && "$serial" != *$'\n'* ]] || { echo 'Connect one Android device or set OSPREY_ANDROID_SERIAL (emulator: launch an AVD in Android Studio).' >&2; exit 1; }
fi
id="org.ospreylang.$name"
"$adb" -s "$serial" install -r "$build/$name.apk"
"$adb" -s "$serial" shell am force-stop "$id"
"$adb" -s "$serial" shell am start -W -n "$id/org.ospreylang.host.HostActivity"
printf '\nRunning %s on %s\n' "$id" "$serial"
