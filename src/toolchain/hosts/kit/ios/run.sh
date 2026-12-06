#!/usr/bin/env bash
# The iOS SwiftUI kit's launch step ([NATIVE-KIT-SOURCE]): boots an available iPhone simulator,
# installs the built .app bundle and launches it.
#   run.sh <build folder> <name> [app arguments...]
set -euo pipefail
build=$1 name=$2
shift 2
bundle="$build/$name.app"
identifier=${OSPREY_IOS_ID:-org.ospreylang.$name}
device=${OSPREY_IOS_SIMULATOR:-$(xcrun simctl list devices available --json | python3 -c '
import json, sys
data = json.load(sys.stdin).get("devices", {})
for group in data.values():
    for d in group:
        if "iphone" in d.get("name", "").lower():
            print(d["udid"])
            sys.exit(0)
')}
[ -n "$device" ] || { echo "ios/run.sh: no available iPhone simulator found; set OSPREY_IOS_SIMULATOR" >&2; exit 1; }
xcrun simctl boot "$device" 2>/dev/null || true
xcrun simctl bootstatus "$device" -b >/dev/null
xcrun simctl install "$device" "$bundle"
open -a Simulator
xcrun simctl launch "$device" "$identifier" "$@"
