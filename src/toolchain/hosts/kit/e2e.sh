#!/usr/bin/env bash
# What a developer does, against kits just built ([NATIVE-KIT-E2E]): with only the launcher, the
# compiler and a folder of kits, start a project for each host, build it, and run it where a
# host can run without a window. No path here reaches into a repository.
#   e2e.sh <osprey-native> <dist> <host>...
set -euo pipefail
launcher=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
dist=$(cd "$2" && pwd)
shift 2
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export OSPREY_NATIVE_HOME="$work/home" OSPREY_NATIVE_KITS="$dist"
cd "$work"
"$launcher" --version
"$launcher" hosts
for host in "$@"; do
    name="app$host"
    "$launcher" new "$name" --host "$host"
    (
        cd "$name"
        "$launcher" doctor
        case "$host" in
            gpui | ferroui)
                # The host starts with no window, loads the application's library and taps its button.
                "$launcher" run -- --smoke ;;
            web)
                "$launcher" build
                site=build/native/web/site
                grep -q '__OSPREY_APP_WASM__' "$site/host.js" && { echo "e2e: the page still holds its placeholder" >&2; exit 1; }
                grep -q "<title>$name</title>" "$site/index.html" ;;
            *)
                "$launcher" build ;;
        esac
    )
    echo "e2e: $host ok"
done
