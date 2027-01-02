#!/usr/bin/env bash
# Compiles and opens the @osprey/markup .screen examples in real native macOS SwiftUI controls
# (zero canvas) via OspreyViewHost.
# Usage:
#   bash src/osprey/packages/markup/examples/run.sh                    # open native SwiftUI .app window
#   bash src/osprey/packages/markup/examples/run.sh --test             # headless self-test vs goldens
#   bash src/osprey/packages/markup/examples/run.sh --update-goldens   # capture/refresh this system's goldens
set -euo pipefail
examples=$(cd "$(dirname "$0")" && pwd)
app="$examples/native_preview"
workspace="${OSPREY_NATIVE_WORKSPACE:-$HOME/.cache/osprey-native/workspace}"
swift_dir="$workspace/src/toolchain/hosts/swift"
run_sh="$swift_dir/run.sh"
view_sh="$swift_dir/view.sh"

if [ ! -f "$run_sh" ] || [ ! -f "$view_sh" ]; then
    echo "Run 'make _workspace' once first so $swift_dir exists." >&2
    exit 1
fi

# The system draws the title bar and the text, by its version, the SDK the host is built with and the screen's scale:
# each has its own goldens, and a system without any fails [NATIVE-GOLDENS-KEY].
major() { "$@" | cut -d. -f1; }
scale=$(osascript -l JavaScript -e 'ObjC.import("AppKit"); $.NSScreen.screens.objectAtIndex(0).backingScaleFactor')
goldens="$app/goldens/swiftui/macos-$(major sw_vers -productVersion)-sdk-$(major xcrun --show-sdk-version)/${scale}x"

export OSPREY_SWIFT_APP="$app"
export OSPREY_SWIFT_NAME="OspreyMarkupPreview"
export OSPREY_SWIFT_BUNDLE_ID="org.ospreylang.markup-preview"
case "${1:-}" in
    --test)
        shots="${OSPREY_MARKUP_SHOTS:-/tmp/osprey-markup-shots}"
        rm -rf "$shots"
        exec bash "$view_sh" --self-test "$app/self-test.json" "$shots" --headless --goldens "$goldens" --examples "$examples"
        ;;
    --update-goldens)
        shots="${OSPREY_MARKUP_SHOTS:-/tmp/osprey-markup-shots}"
        rm -rf "$shots"
        mkdir -p "$goldens"
        exec bash "$view_sh" --self-test "$app/self-test.json" "$shots" --headless --goldens "$goldens" --update-goldens --examples "$examples"
        ;;
    *)
        exec bash "$run_sh" -- --examples "$examples" "$@"
        ;;
esac
