---
layout: layouts/docs.njk
title: "SwiftUI: macOS and iOS"
lead: "One Swift package links an application's C-ABI archive, leases each frame, checks every row and draws it with SwiftUI and SF Symbols on the Mac, and with the same library on an iPhone or iPad."
section: "Hosts & Shipping"
prevUrl: /docs/host-ferroui/
prevTitle: "FerroUI: the GPU desktop host"
nextUrl: /docs/host-winui/
nextTitle: "WinUI: Windows"
permalink: /docs/host-swiftui/
---

The SwiftUI host holds no application logic. It links an application's archive, leases the frame the application writes into shared memory, checks every row and draws it in place. No JSON crosses, nothing is parsed or copied, and the host has no colour, font or padding of its own. The same one library hosts iOS: there is no second package and no copied file.

## The package

`Package.swift` builds four targets in Swift 6 language mode with every warning an error. The application is a C target, linked in:

```swift
let package = Package(
    name: "OspreyHost",
    platforms: [.macOS(.v15), .iOS(.v18)],
    products: [
        .library(name: "OspreyShared", targets: ["OspreyShared"]),
        .executable(name: "OspreyViewHost", targets: ["OspreyViewHost"]),
        .executable(name: "OspreyViewHostIOS", targets: ["OspreyViewHostIOS"]),
    ],
    targets: [
        .target(
            name: "OspreyViewApp",
            path: "Sources/OspreyViewApp",
            linkerSettings: [.unsafeFlags(["-L", applicationArchive]), .linkedLibrary("OspreyApp")]
        ),
        // Films play through AVKit's player view, which nothing loads unless it is linked.
        .target(name: "OspreyShared", dependencies: ["OspreyViewApp"], swiftSettings: strict, linkerSettings: [.linkedFramework("AVKit")]),
        .executableTarget(name: "OspreyViewHost", dependencies: ["OspreyShared", "OspreyViewApp"], swiftSettings: strict),
        .executableTarget(name: "OspreyViewHostIOS", dependencies: ["OspreyShared", "OspreyViewApp"], swiftSettings: strict),
        // …and the OspreySharedTests test target
    ],
    swiftLanguageModes: [.v6]
)
```

| Target | Holds |
| --- | --- |
| `OspreyViewApp` | The application's archive and generated header. `OSPREY_APP_ARCHIVE` names the folder; `build/app` on the Mac |
| `OspreyShared` | `SharedBridge` leases a frame, `SharedRows` checks it row by row, `SharedView` and `Nodes/` draw it, and the capability adapters answer its asks |
| `OspreyViewHost` | The Mac entry: a SwiftUI `App` whose `RootView` shows the root region |
| `OspreyViewHostIOS` | The iOS entry, which links the same `OspreyShared` library against the iOS SDK |

`swift build` alone cannot build the host, because the application is linked in. Build it through the scripts, which compile the application first.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> Xcode's project navigator over the <code>OspreyHost</code> package: OspreyViewApp, OspreyShared, OspreyViewHost, OspreyViewHostIOS and OspreySharedTests</figcaption></figure>

## macOS: view.sh and run.sh

`view.sh` is the quick loop. It compiles the application with `--target=macos --memory=arc`, builds the package and runs `OspreyViewHost` directly. `run.sh` compiles the same archive, links the same host and assembles an ad-hoc signed development bundle, which it opens.

```sh
src/toolchain/hosts/swift/view.sh                                   # Tally, in a window
src/toolchain/hosts/swift/view.sh --view-check                       # the same journey, headless
OSPREY_SWIFT_APP=$PWD/my-app src/toolchain/hosts/swift/view.sh      # another application

OSPREY_SWIFT_APP=$PWD/my-app OSPREY_SWIFT_NAME="My App" OSPREY_SWIFT_BUNDLE_ID=org.example.myapp \
  src/toolchain/hosts/swift/run.sh -- /path/to/project              # a signed development bundle
OSPREY_SWIFT_APP=$PWD/my-app src/toolchain/hosts/swift/run.sh --build   # stop after assembling; prints the bundle's path
```

| Variable | Holds |
| --- | --- |
| `OSPREY_SWIFT_APP` | The application folder. `view.sh` defaults to Tally; `run.sh` requires it |
| `OSPREY_SWIFT_NAME` | The bundle's name; the folder's name otherwise |
| `OSPREY_SWIFT_BUNDLE_ID` | The bundle identifier; `org.ospreylang.<name>` otherwise |
| `OSPREY_BIN` | Another compiler |

Both scripts check the archive before linking it. The application must export five symbols, each found by `nm`:

```sh
for symbol in osprey_main osprey_app_argument osprey_app_open osprey_app_event osprey_host_abi_version; do
    grep -q " T _$symbol\$" <<<"$symbols" || { echo "The application does not export $symbol" >&2; exit 1; }
done
```

The arguments after `--` reach the application, in order, through `osprey_app_argument` before it opens. The window opens at 1320 by 860 with a hidden title bar, and no smaller than 860 by 560.

### What the bundle holds

`run.sh` writes `build/<Name>.app`:

```xml
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>$identifier</string>
<key>CFBundleName</key><string>$name</string>
<key>CFBundleExecutable</key><string>$name</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1</string>
<key>LSMinimumSystemVersion</key><string>15.0</string>
<key>NSHighResolutionCapable</key><true/>
<key>CFBundleIconFile</key><string>AppIcon</string>
<key>NSAppTransportSecurity</key><dict><key>NSAllowsLocalNetworking</key><true/></dict>
</dict></plist>
```

An application folder contributes two optional files. `icon.png`, 1024 pixels square, becomes `AppIcon.icns` in every size a Mac asks for, through `app-icon.sh`. An `assets/` folder is copied into `Contents/Resources/` whole: the typefaces a frame names, the `symbols.json` registry and the symbol artwork it points to. The bundle is signed ad hoc with `codesign --force --sign -`, so it opens on the Mac that built it.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the development bundle in Finder, <code>build/My App.app</code>, with its icon, beside the terminal that printed its path</figcaption></figure>

## iOS: ios.sh

The same library hosts iOS. `ios.sh` compiles the application for `ios-sim`, or `ios` for an unsigned device build, against the ARC runtime, links `OspreyShared` through the `OspreyViewHostIOS` entry and assembles `<Name>.app`:

```sh
src/toolchain/hosts/swift/ios.sh                                  # Tally, built for the simulator; prints the bundle
src/toolchain/hosts/swift/ios.sh ios-sim --view-check            # the headless journey; prints OSPREY_IOS_VIEW_OK
src/toolchain/hosts/swift/ios.sh ios-sim --launch                # install and open it in the Simulator
src/toolchain/hosts/swift/ios.sh ios-sim --golden                # compare the screen with goldens/ios/<width>-ready.png
src/toolchain/hosts/swift/ios.sh ios-sim --journey               # play self-test.json; compare each shot with goldens/ios

OSPREY_SWIFT_APP=$PWD/my-app OSPREY_IOS_NAME="My App" OSPREY_IOS_ID=org.example.myapp \
  src/toolchain/hosts/swift/ios.sh ios-sim --launch --journey
```

| Variable | Holds |
| --- | --- |
| `OSPREY_SWIFT_APP` | The application folder; Tally by default |
| `OSPREY_IOS_NAME` | The bundle's name; the folder's name otherwise |
| `OSPREY_IOS_ID` | The bundle identifier; `org.ospreylang.<name>` otherwise |
| `OSPREY_IOS_SIMULATOR` | The device every simulator action runs on; the first available iPhone otherwise |

Several actions run in order on one build. The device is the one `OSPREY_IOS_SIMULATOR` names or the first iPhone `simctl` lists; the script boots it, installs the bundle and runs each action in turn. A device build signs with `OSPREY_IOS_SIGN_IDENTITY` (or the first `Apple Development` identity in the keychain, with optional `OSPREY_IOS_PROVISIONING_PROFILE`), printing the bundle's path either way if no signing identity is installed.

### What differs on iOS

<ul class="prose-list">
  <li><strong>The launch context</strong> carries platform `ios` and the app's Documents folder as home.</li>
  <li><strong>Compiled out:</strong> process execution, folder choosing, saving, property-list reads, fingerprints and text recognition. A frame that asks for one of them gets the same typed error an unknown capability gets.</li>
  <li><strong><code>choose-file</code></strong> opens the system document picker instead of a panel.</li>
  <li><strong>Motion and appearance</strong> follow the system; the host tells the application when the appearance changes and never picks a colour itself.</li>
</ul>

The bundle's `Info.plist` names iOS 18 as its minimum, supports iPhone and iPad, portrait and landscape, and enables file sharing so a person can reach the app's Documents in Finder.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> Simulator with the Tally app open beside the terminal's <code>OSPREY_IOS_VIEW_OK</code> line from <code>ios.sh ios-sim --view-check</code></figcaption></figure>

## The boundary the application exports

Every application exports exactly three calls beside `osprey_main`:

```c
int64 osprey_app_argument(const char *text);                       // one launch argument, in order, before open
int64 osprey_app_open(int64 now, int64 offset, const char *platform, const char *home, bool dark);
int64 osprey_app_event(int64 now, int64 kind, int64 ordinal, const char *words, const char *detail,
                       double x, double y, bool down, bool shift);
```

Every call, including a refused event that answers 1, writes a whole frame, and the host always commits it and shows it. A frame is one branch chunk with four sealed leaf runs, which `SharedBridge` leases and `SharedRows` checks exactly as the FerroUI host's `rows.rs` does: every kind, code, parent, count, colour, extent and text range must be known and in bounds, every float finite, every text UTF-8. A frame that fails any check is refused whole, the last good view stays, and the reason goes on the host's diagnostic strip.

| Run | Rows | Drawn by |
| --- | --- | --- |
| Scene rows (`OspNativeShape`, 88 bytes) | A canvas's scene: rects, discs, strips, sprites, glyphs, lettering, paths, atlas entries, accessible elements | `SharedScene` and `SharedScenePaint` |
| View rows (`OspNativeView`, 152 bytes) | 17 control kinds, from `column` to `sheet`, each with its look, fit, flags, words and hint | `SharedView` and `SharedLeaf`, through `SharedLook` |
| Text | The UTF-8 bytes every row's offsets name | Read in place |
| Ask rows (`OspNativeAsk`, 32 bytes) | Capability requests (code 1 to 25), slice writes (100) and diagnostics (101) | `SharedStore` |

A control's hint names its icon (a label's or press's), its prompt (a field's) or its key (an option's). The host sends typed events back: pointer, key and view measurements over a canvas, `control` values from controls, `appearance` when dark mode changes, `frame` from a display link that an `animate` ask turns on, and `phase "active"` after open.

## Asks

A field-0 ask row starts a request: its number is the capability's code, the capability's position in `capability.ospml`, and its text the ticket. The rows after it are that capability's arguments by position. Code 100 is a slice write, which the host stores for the application's `native_slice` import. Code 101 is a diagnostic: why the application refused an event, shown on the diagnostic strip.

| Answered | Adapter |
| --- | --- |
| `run`, `process-start`, `process-write`, `process-read`, `process-stop` | `ProcessAdapter.swift`: one-shot and long-lived child processes, bounded and cancellable |
| `http` | `NetworkAdapter.swift`: HTTPS or loopback HTTP, no redirects, streamed limit |
| `store-read`, `store-write`, `store-list`, `store-delete` | `StoreAdapter.swift`: the app-private store, pinned descriptor traversal |
| `choose-file`, `choose-folder`, `save-file` | `DocumentAdapter.swift`: the system panels, completing with the bare path, `""` when cancelled |
| `reveal` | `RevealAdapter.swift`: reveals a validated absolute path in Finder on macOS |
| `host-call` (`apple` namespace) | `HostCallAdapter.swift`: `open-url` (HTTPS only) and `clipboard` read/write on macOS |
| `measure-folders` | `MeasureAdapter.swift`: folders walked to the bottom on their own volume, links never followed |
| `animate` | `SharedStore` itself: the display-link frame clock |
| `cancel` | `CapabilityRunner`: cancels the ticket's in-flight request |

Every other capability completes with an error naming it, on the diagnostic strip.

<figure class="video-card">
  <video controls preload="metadata" poster="/assets/videos/osprey-swift-interop-poster.jpg">
    <source src="/assets/videos/osprey-swift-interop.mp4" type="video/mp4">
    <track src="/assets/videos/osprey-swift-interop.en.vtt" kind="captions" srclang="en" label="English" default>
    <track src="/assets/videos/osprey-swift-interop.chapters.vtt" kind="chapters" srclang="en" label="Chapters">
  </video>
  <figcaption><strong>Osprey and Swift, on the Storage app</strong><span>A borrowed film from ospreylang. Osprey owns the screens and the rules; Swift owns the window, the picker and the walk over the disk. This host carries the screens as a shared frame instead of opaque text, but the split of work is the same. The chapters jump to the header, the two directions of call, and one target for three SDKs.</span></figcaption>
</figure>

## Checking it

`view.sh --view-check` drives Tally's journey with no window: three taps, a rename, a restyle and a refused event, with every fact read back out of the checked frame. It prints `PASSED`, or `FAILED: <why>` and exits 1. `OSPREY_SWIFT_APP` names another application folder.

A scripted self-test plays an application's `self-test.json` against the real window. The [self-tests and goldens](/docs/self-tests-and-goldens/) page lists the steps every host shares; these flags are this host's own:

```sh
host="$(swift build --package-path src/toolchain/hosts/swift -c release --show-bin-path)/OspreyViewHost"
"$host" --resources my-app --self-test my-app/self-test.json shots
"$host" --resources my-app --self-test my-app/self-test.json shots --headless
"$host" --resources my-app --self-test my-app/self-test.json shots --goldens my-app/goldens/swiftui/macos-26-sdk-26/2x
"$host" --resources my-app --self-test my-app/self-test.json shots --goldens my-app/goldens/swiftui/macos-26-sdk-26/2x --update-goldens
```

A self-test can stand in for what no script can reach: `--http-double <replies.json>` answers `http` from a file of replies in order and records each request beside the shots, `--folder-double <folder>` answers the folder picker, `--store <folder>` gives the run a store of its own, and `--patience <seconds>` sets how long a step may wait, 60 by default. The [self-tests and goldens](/docs/self-tests-and-goldens/) page shows the file a double reads.

`swift test` runs the adapter suite in `Tests/OspreySharedTests`, which needs the archive `view.sh` builds. `make _swift-host` runs it with coverage, then the launcher's packaging test:

```sh
make _swift-host
# which runs, in part:
swift test --package-path src/toolchain/hosts/swift --enable-code-coverage --skip WorkbenchLayout
python3 src/toolchain/hosts/swift/Tests/run_test.py
```

<img src="/assets/images/storage-macos.png" alt="The Storage app on macOS with SwiftUI: a sidebar of folders ranked by size, a detail pane and a toolbar with native controls" width="1200" height="760" loading="lazy">

<img src="/assets/images/issue-inbox-ios.png" alt="Issue Inbox running natively on iOS with SwiftUI: a navigation bar, a search field and a list of issue rows" width="1179" height="2556" loading="lazy">

<div class="prose-callout">
  <p><strong>Two fonts the host insists on.</strong> Mathematics is laid out with bundled STIX Two Math, and a build that cannot register it refuses startup rather than drawing a guess. Films carry their own captions: the host reads bounded WebVTT tracks and reports a missing or malformed track visibly, never playing silently without one.</p>
</div>

<figure class="media-placeholder"><figcaption><strong>Film to come:</strong> <code>run.sh</code> assembling a signed bundle, <code>ios.sh --launch</code> opening the same application in the Simulator, and a <code>--journey</code> run landing <code>OSPREY_IOS_SELF_TEST_OK</code></figcaption></figure>

Next: [WinUI on Windows →](/docs/host-winui/)
