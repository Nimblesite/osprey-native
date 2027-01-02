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
# refused <what> <stderr pattern> <command>...: the command fails and its stderr matches.
refused() {
    local what=$1 pattern=$2
    shift 2
    if "$@" 2> refused.err; then echo "e2e: $what passed" >&2; exit 1; fi
    grep -Eq "$pattern" refused.err || { echo "e2e: $what: $(cat refused.err)" >&2; exit 1; }
}
# stays_open <app> <command>...: the command builds and starts the app, a path in the project's folder, which
# still runs five seconds after it started. The app is known by the program it runs, so neither the launcher nor
# the compiler that names it as its output is taken for it, and an app slow to build is waited for, not missed.
stays_open() {
    local app=$1 started running=""
    shift
    "$@" > ran.log 2>&1 &
    started=$!
    until running=$(pgrep -f "^[^ ]*/${PWD##*/}/$app( |\$)"); do
        kill -0 "$started" 2>/dev/null || { echo "e2e: $app never started: $(cat ran.log)" >&2; exit 1; }
        sleep 0.2
    done
    sleep 5
    kill "$running" 2>/dev/null || { echo "e2e: $app stopped: $(cat ran.log)" >&2; exit 1; }
    wait "$started" || true
}
# retry_registry <command>...: retries transient registry transport errors (http.transport) up to 4 times.
retry_registry() {
    local attempt=1 log="$work/registry.log"
    while true; do
        if "$@" 2>&1 | tee "$log"; then
            return 0
        fi
        if [ "$attempt" -ge 4 ] || ! grep -q "http\.transport" "$log"; then
            return 1
        fi
        echo "e2e: transient registry transport error (attempt $attempt/4), retrying in $((attempt * 3))s..." >&2
        sleep $((attempt * 3))
        attempt=$((attempt + 1))
    done
}
"$launcher" --version
"$launcher" hosts
for host in "$@"; do
    name="app$host"
    retry_registry "$launcher" new "$name" --host "$host"
    (
        cd "$name"
        "$launcher" doctor
        case "$host" in
            ferroui)
                # The host starts with no window, loads the application's library and taps its button.
                "$launcher" run -- --smoke
                # A recorded journey replays through the same boundary ([NATIVE-KIT-JOURNEY]): every
                # record's expectations hold, or the run fails naming the step that broke.
                cat > journey.jsonl <<'JOURNEY'
// The first frame: the count at zero, no diagnostics.
{"send":null,"expect":{"root":true,"text":{"contains":"Count 0"},"diagnostics":0}}
{"send":{"control":{"label":"Add"}},"expect":{"text":{"contains":"Count 1"},"diagnostics":0}}
{"send":{"control":{"label":"Add"}},"expect":{"root":true,"text":{"contains":"Count 2"}}}
{"send":{"frame":0.016},"expect":{"text":{"contains":"Count 2"},"diagnostics":0}}
{"send":{"control":{"label":"Add"}},"expect":{"text":{"contains":"Count 3"}}}
JOURNEY
                # --machine is the application's own argument; the host passes it through untouched.
                printf '{}\n' > machine.json
                passed=$("$launcher" run -- --smoke --machine "$PWD/machine.json" --journey "$PWD/journey.jsonl")
                [ "$(printf '%s\n' "$passed" | tail -1)" = "smoke ok (5 steps)" ] || { echo "e2e: $host journey: $passed" >&2; exit 1; }
                printf '%s\n' '{"send":null,"expect":{"text":{"contains":"Count 0"}}}' \
                    '{"send":{"control":{"label":"Add"}},"expect":{"text":{"contains":"Count 9"}}}' > broken.jsonl
                refused "$host broken journey" '^smoke failed: step 2: ' "$launcher" run -- --smoke --journey "$PWD/broken.jsonl"
                printf '%s\n' '// a comment' '{"send":' > malformed.jsonl
                refused "$host malformed journey" '^smoke failed: step 2: malformed line' "$launcher" run -- --smoke --journey "$PWD/malformed.jsonl"
                refused "$host missing journey" 'missing\.jsonl' "$launcher" run -- --smoke --journey "$PWD/missing.jsonl"
                # The machine self-test drives the probe by its accessible labels, with no display
                # ([UI-MACHINE-SELF-TEST]), and keeps each shot's accessibility tree.
                printf '%s\n' '{"steps":[{"wait":"Count 0"},{"shot":"1-started"},{"invoke":"Add"},{"wait":"Count 1"},' \
                    '{"invoke":"Add"},{"wait":"Count 2"},{"type":["Note","typed"]},{"shot":"2-counted"}]}' > self-test.json
                tested=$("$launcher" run -- --self-test "$PWD/self-test.json" "$PWD/records" --headless)
                # It plays in a real window on FerroUI's headless platform, with a PNG per shot.
                [ "$(printf '%s\n' "$tested" | tail -1)" = "self-test ok (8 steps, headless FerroUI window)" ] || { echo "e2e: $host self-test: $tested" >&2; exit 1; }
                for shot in 1-started 2-counted; do for ext in access.txt png; do [ -s "records/$shot.$ext" ] || { echo "e2e: $host self-test kept no $shot.$ext" >&2; ls records >&2; exit 1; }; done; done
                grep -q 'Count 2' records/2-counted.access.txt || { echo "e2e: $host shot 2: $(cat records/2-counted.access.txt)" >&2; exit 1; }
                printf '%s\n' '{"steps":[{"invoke":"Add"},{"wait":"Count 7"}]}' > unreachable.json
                refused "$host unreachable self-test" '^self-test failed: ' "$launcher" run -- --self-test "$PWD/unreachable.json" "$PWD/records" --headless
                # A shot of a window that is not open names what is ([UI-MACHINE-SELF-TEST], #65).
                printf '%s\n' '{"steps":[{"shot":["3-patch","Patch — glass"]}]}' > absent.json
                absent='no window is titled Patch — glass; only the main window is open'
                refused "$host absent window shot" "$absent" "$launcher" run -- --self-test "$PWD/absent.json" "$PWD/records" --headless
                if [ "$(uname -s)" = Darwin ]; then
                    # A macOS bundle of the kit's host and the application's library, its name,
                    # id, icon and machine file baked in ([NATIVE-KIT-BUNDLE]); the last line is its path.
                    python3 -c 'import base64,sys; sys.stdout.buffer.write(base64.b64decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFBQIAX8jx0gAAAABJRU5ErkJggg=="))' > icon.png
                    printf '    <key>LSUIElement</key><true/>\n' > extra.plist
                    bundled=$(OSPREY_FERROUI_TITLE='Probe "one" $HOME' "$launcher" run -- --bundle "$PWD/out" "Probe App" org.example.probe "$PWD/icon.png" "$PWD/machine.json" "$PWD/extra.plist" | tail -1)
                    [ "$bundled" = "$PWD/out/Probe App.app" ] || { echo "e2e: bundle printed $bundled" >&2; exit 1; }
                    contents="$bundled/Contents"
                    for file in "MacOS/Probe App" MacOS/ferroui-osprey-native MacOS/libferroui_capi.dylib MacOS/libOspreyApp.dylib "Resources/Probe App.icns" Info.plist; do
                        [ -s "$contents/$file" ] || { echo "e2e: the bundle has no $file" >&2; exit 1; }
                    done
                    [ -x "$contents/MacOS/Probe App" ] || { echo "e2e: the bundle's launcher is not executable" >&2; exit 1; }
                    grep -qF 'export OSPREY_FERROUI_TITLE="Probe \"one\" \$HOME"' "$contents/MacOS/Probe App" || { echo "e2e: launcher: $(cat "$contents/MacOS/Probe App")" >&2; exit 1; }
                    # Relocatable: the machine travels in Resources and the launcher names no path outside the bundle.
                    cmp -s machine.json "$contents/Resources/machine.json" || { echo "e2e: the bundle carries no machine file" >&2; exit 1; }
                    grep -qF -- '--machine "$here/../Resources/machine.json"' "$contents/MacOS/Probe App" || { echo "e2e: the launcher names no bundled machine file" >&2; exit 1; }
                    if grep -qF "$PWD" "$contents/MacOS/Probe App"; then echo "e2e: the launcher names the build folder: $(cat "$contents/MacOS/Probe App")" >&2; exit 1; fi
                    # Moved elsewhere, the bundle still loads its own library and replays the journey; its
                    # osprey-arguments.json is read, so a malformed one is refused.
                    mkdir moved && mv "$bundled" moved/
                    moved="$PWD/moved/Probe App.app/Contents/MacOS"
                    passed=$(env -u OSPREY_NATIVE_APP "$moved/Probe App" --smoke --journey "$PWD/journey.jsonl")
                    [ "$(printf '%s\n' "$passed" | tail -1)" = "smoke ok (5 steps)" ] || { echo "e2e: the moved bundle: $passed" >&2; exit 1; }
                    printf '[1]\n' > "$moved/osprey-arguments.json"
                    refused "a bundle with malformed osprey-arguments.json" 'Invalid application arguments' env -u OSPREY_NATIVE_APP "$moved/Probe App" --smoke --journey "$PWD/journey.jsonl"
                    rm "$moved/osprey-arguments.json"
                    contents="$PWD/moved/Probe App.app/Contents"
                    plutil -lint "$contents/Info.plist" >/dev/null
                    [ "$(plutil -extract CFBundleIdentifier raw "$contents/Info.plist")" = org.example.probe ]
                    [ "$(plutil -extract LSUIElement raw "$contents/Info.plist")" = true ]
                    refused "a bundle named ../escape" 'bundle name starts with a letter' "$launcher" run -- --bundle "$PWD/out" ../escape org.example.probe "$PWD/icon.png" "$PWD/machine.json"
                    [ ! -e "$PWD/escape.app" ] || { echo "e2e: a bundle escaped its folder" >&2; exit 1; }
                    refused "a bundle without its machine file argument" '^bundle failed: expected ' "$launcher" run -- --bundle "$PWD/out" Probe org.example.probe "$PWD/icon.png"
                    refused "a bundle with no icon" 'icon is missing' "$launcher" run -- --bundle "$PWD/out" Probe org.example.probe "$PWD/none.png" "$PWD/machine.json"
                fi
                if [ "$host" = ferroui ]; then
                    # An open detached window is shot by its title, redrawn as the application changes, and a wrong
                    # title names the open one ([UI-MACHINE-SELF-TEST], #65).
                    sed 's/changed, noteView)\]/changed, noteView), Keyed::region (frames, "window:1:Patch — glow", changed, \\() => Ui::text "Detached ${tallied ()}")]/' src/probe.ospml > probe.next
                    mv probe.next src/probe.ospml
                    printf '%s\n' '{"steps":[{"wait":"Detached 0"},{"shot":"4-main"},{"shot":["5-patch","Patch — glow"]},' \
                        '{"invoke":"Add"},{"wait":"Detached 1"},{"shot":["6-patch","Patch — glow"]}]}' > detached.json
                    "$launcher" run -- --self-test "$PWD/detached.json" "$PWD/records" --headless
                    for pair in "4-main 5-patch" "5-patch 6-patch"; do
                        if cmp "records/${pair% *}.png" "records/${pair#* }.png" > /dev/null; then echo "e2e: $host drew $pair alike" >&2; exit 1; fi
                    done
                    refused "$host absent window beside an open one" 'no window is titled Patch — glass; the open one is Patch — glow' "$launcher" run -- --self-test "$PWD/absent.json" "$PWD/records" --headless
                fi ;;
            ferroui-capi)
                # [FERROUI-CAPI-HOST] The application is compiled with the host the launcher laid, linked to the
                # kit's FerroUI library; started, it is still running with its window five seconds later.
                "$launcher" build
                [ -x "build/native/ferroui-capi/$name" ] || { echo "e2e: $host built no $name" >&2; exit 1; }
                for source in host nodes ferro; do [ -s ".osprey/ferroui-capi/$source.ospml" ] || { echo "e2e: $host laid no $source.ospml" >&2; exit 1; }; done
                # A file an older release laid, and a project that depends on the package the launcher lays, would each
                # declare the C ABI twice: both still compile, and every other package is kept (#169).
                cp .osprey/ferroui-capi/abi_01.osp .osprey/ferroui-capi/older_release.osp
                printf '%s\n' '/^\[dependencies\]/a\' '"@osprey/ferroui" = { epoch = 2, min_release = 1, capabilities = ["io/native"] }' > depend.sed
                sed -f depend.sed osprey.toml > depending.toml && mv depending.toml osprey.toml
                retry_registry "${OSPREY_PKG:-osprey-pkg}" lock
                "$launcher" build
                grep -q '@osprey/ferroui/' .osprey/build/osprey.toml || { echo "e2e: $host project does not depend on @osprey/ferroui" >&2; exit 1; }
                grep -q '@osprey/native/' .osprey/ferroui-capi/osprey.toml || { echo "e2e: $host dropped @osprey/native" >&2; exit 1; }
                stays_open "build/native/ferroui-capi/$name" "$launcher" run ;;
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
