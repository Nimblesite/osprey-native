#!/usr/bin/env bash
# The SwiftUI kit's build step ([NATIVE-KIT-SOURCE]): compiles the application as the Mac's C ABI
# archive, builds the host around it with the developer's own Swift toolchain and assembles an
# ad-hoc signed development bundle. `osprey-native` calls it as kit.json says:
#   build.sh <osprey> <project> <build folder> <name> <derived project>
set -euo pipefail
kit=$(cd "$(dirname "$0")" && pwd)
compiler=$1 project=$2 build=$3 name=$4 derived=$5
host="$build/host"
mkdir -p "$build/app" "$host"
"$compiler" "$derived" --compile --target=macos --memory=arc --quiet --no-warnings -o "$build/app/libOspreyApp.a"
# The host is built in the project's build folder, so the kit stays as it was fetched.
# Its sources are laid afresh: SwiftPM would compile one an older kit left behind.
rm -rf "$host/Sources"
cp -R "$kit/Package.swift" "$kit/Sources" "$host/"
cp "$build/app/libOspreyApp.h" "$host/Sources/OspreyViewApp/include/libOspreyApp.h"
export OSPREY_APP_ARCHIVE="$build/app" OSPREY_HOST_KIT=1
swift build --package-path "$host" -c release --product OspreyViewHost
binary="$(swift build --package-path "$host" -c release --show-bin-path)/OspreyViewHost"
bundle="$build/$name.app"
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
cp "$binary" "$bundle/Contents/MacOS/$name"
if [ -d "$project/assets" ]; then cp -R "$project/assets/." "$bundle/Contents/Resources/"; fi
if [ -f "$project/icon.png" ]; then bash "$kit/app-icon.sh" "$project/icon.png" "$bundle/Contents/Resources/AppIcon.icns"; fi
cat > "$bundle/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>org.ospreylang.$name</string>
<key>CFBundleName</key><string>$name</string>
<key>CFBundleExecutable</key><string>$name</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1</string>
<key>LSMinimumSystemVersion</key><string>15.0</string>
<key>NSHighResolutionCapable</key><true/>
<key>CFBundleIconFile</key><string>AppIcon</string>
<key>NSAppTransportSecurity</key><dict><key>NSAllowsLocalNetworking</key><true/></dict>
</dict></plist>
PLIST
codesign --force --sign - "$bundle"
