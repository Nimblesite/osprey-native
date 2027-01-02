#!/usr/bin/env bash
# The iOS SwiftUI kit's build step ([NATIVE-KIT-SOURCE]): compiles the application as an iOS ARC
# archive, builds OspreyViewHostIOS around it with the developer's own Xcode/Swift toolchain and
# assembles a signed .app bundle for the simulator (default) or a device (OSPREY_IOS_TARGET=ios).
#   build.sh <osprey> <project> <build folder> <name> <derived project>
set -euo pipefail
kit=$(cd "$(dirname "$0")" && pwd)
compiler=$1 project=$2 build=$3 name=$4 derived=$5
target=${OSPREY_IOS_TARGET:-ios-sim}
case "$target" in
    ios-sim) sdk=iphonesimulator; triple=arm64-apple-ios18.0-simulator ;;
    ios) sdk=iphoneos; triple=arm64-apple-ios18.0 ;;
    *) echo "ios/build.sh: OSPREY_IOS_TARGET must be ios-sim or ios, got $target" >&2; exit 2 ;;
esac
host="$build/host"
mkdir -p "$build/app" "$host"
"$compiler" build "$derived" --target="$target" --memory=arc --quiet --no-warnings -o "$build/app/libOspreyApp.a"
# Its sources are laid afresh: SwiftPM would compile one an older kit left behind.
rm -rf "$host/Sources"
cp -R "$kit/Package.swift" "$kit/Sources" "$host/"
cp "$build/app/libOspreyApp.h" "$host/Sources/OspreyViewApp/include/libOspreyApp.h"
export OSPREY_APP_ARCHIVE="$build/app" OSPREY_HOST_KIT=1
sdk_path=$(xcrun --sdk "$sdk" --show-sdk-path)
args=(--package-path "$host" -c release --triple "$triple" --sdk "$sdk_path" --product OspreyViewHostIOS)
xcrun swift build "${args[@]}"
binary="$(xcrun swift build "${args[@]}" --show-bin-path)/OspreyViewHostIOS"
bundle="$build/$name.app"
rm -rf "$bundle"
mkdir -p "$bundle"
cp -p "$binary" "$bundle/OspreyViewHostIOS"
if [ -d "$project/assets" ]; then cp -R "$project/assets/." "$bundle/"; fi
identifier=${OSPREY_IOS_ID:-org.ospreylang.$name}
cat > "$bundle/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>OspreyViewHostIOS</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
<key>CFBundleShortVersionString</key><string>0.1</string>
<key>MinimumOSVersion</key><string>18.0</string>
<key>LSRequiresIPhoneOS</key><true/>
<key>UILaunchScreen</key><dict/>
<key>UIApplicationSceneManifest</key><dict><key>UIApplicationSupportsMultipleScenes</key><false/></dict>
<key>UIDeviceFamily</key><array><integer>1</integer><integer>2</integer></array>
</dict></plist>
PLIST
plutil -insert CFBundleIdentifier -string "$identifier" "$bundle/Info.plist"
plutil -insert CFBundleName -string "$name" "$bundle/Info.plist"
if [ "$target" = ios-sim ]; then
    codesign --force --sign - "$bundle" >/dev/null
else
    if [ -n "${OSPREY_IOS_PROVISIONING_PROFILE:-}" ]; then cp "$OSPREY_IOS_PROVISIONING_PROFILE" "$bundle/embedded.mobileprovision"; fi
    identity=${OSPREY_IOS_SIGN_IDENTITY:-$(security find-identity -v -p codesigning 2>/dev/null | sed -n 's/.*"\(Apple Development: [^"]*\)".*/\1/p' | head -n 1 || true)}
    if [ -n "$identity" ]; then codesign --force --sign "$identity" --timestamp=none "$bundle" >/dev/null; fi
fi
