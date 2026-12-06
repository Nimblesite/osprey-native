---
layout: layouts/docs.njk
title: "Android views"
lead: "One Kotlin host packages any Osprey application: its archive linked beside a C bridge into one libosprey_host.so, drawn with the platform's own views. No Compose, no third-party dependency."
section: "Hosts & Shipping"
prevUrl: /docs/host-winui/
prevTitle: "WinUI: Windows"
nextUrl: /docs/host-web/
nextTitle: "Web: the browser host"
permalink: /docs/host-android/
---

This is the one Android host every Osprey Native application runs on, the Android twin of the SwiftUI host. An application is compiled to a static library that exports `osprey_main`, `osprey_host_abi_version` and the three boundary calls, linked beside `host/src/main/cpp/bridge.c` into one `libosprey_host.so`, and drawn with the platform's own Android views. Nothing in the host names an application: `build.sh` chooses it, and the package id and label come from the same call.

## The two commands

```sh
OSPREY_ANDROID_APP=<application folder> [OSPREY_ANDROID_ID=<package id>] \
    [OSPREY_ANDROID_NAME=<label>] bash src/toolchain/hosts/android/build.sh
bash src/toolchain/hosts/android/run.sh [--view-check]     # installs on OSPREY_ANDROID_SERIAL
```

With nothing set, the host builds and opens Tally. Inside the repository, `make -C src/toolchain/targets/android tally` and `make -C src/toolchain/targets/android/tests tally` wrap the two commands.

| Variable | Holds |
| --- | --- |
| `OSPREY_ANDROID_APP` | The application folder; Tally by default |
| `OSPREY_ANDROID_ID` | The package id, passed to Gradle as `osprey.id`; `org.ospreylang.tally` by default |
| `OSPREY_ANDROID_NAME` | The label, passed as `osprey.name`; `Tally` by default |
| `OSPREY_ANDROID_SERIAL` | The device or emulator to install on; `ANDROID_SERIAL`, or the one device `adb` lists |
| `OSPREY_ANDROID_REVERSE` | Space-separated port numbers to reverse with `adb reverse`, so a device reaches a development server on this machine |
| `OSPREY_ANDROID_SKIP_BUILD=1` | Install the APK already built instead of building again |

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> a terminal running <code>build.sh</code> for Tally: two clang link lines, Gradle's <code>assembleDebug</code>, and the line <code>Android APK: …/host-debug.apk</code></figcaption></figure>

## What build.sh builds

The script compiles the application twice, once per ABI, links each archive into the host's shared library, and lets Gradle package them.

```sh
for slice in arm64 x64; do
    if [[ "$slice" == arm64 ]]; then abi=arm64-v8a; triple=aarch64-linux-android26; else abi=x86_64; triple=x86_64-linux-android26; fi
    "$compiler" build "$app" --target="android-$slice" --memory=arc -o "$output/app.a"
    "$android_tools/clang" --target="$triple" -shared -fPIC -O2 -std=c11 \
        -D_FORTIFY_SOURCE=2 -fstack-protector-strong -Wall -Wextra -Werror \
        -Wl,--no-undefined -Wl,-z,max-page-size=16384 \
        -I"$output" -I"$repo/src/toolchain/compiler/runtime" \
        "$here/host/src/main/cpp/bridge.c" "$output/app.a" -lm -ldl -llog \
        -o "$native/libosprey_host.so"
    "$android_tools/llvm-strip" --strip-unneeded "$native/libosprey_host.so"
done
```

Three things in that link line are security choices. `-D_FORTIFY_SOURCE=2` and `-fstack-protector-strong` harden the C bridge. `-Wl,--no-undefined` refuses a library with a symbol nothing defines, so a missing boundary call fails the build, not the device. `-Wl,-z,max-page-size=16384` aligns the library to the 16 KB page size newer devices use. The application archive itself is compiled with ARC.

An application folder's `assets/` folder is copied into the APK as assets. Gradle then assembles the host module with the id and name passed as properties:

```sh
"$repo/scripts/mobile/gradlew" -p "$here" -Posprey.id="$id" -Posprey.name="$name" \
    --console=plain :host:assembleDebug
printf '\nAndroid APK: %s\n' "$here/host/build/outputs/apk/debug/host-debug.apk"
```

The build needs the Android SDK and NDK. `scripts/mobile/android-env.sh` locates them and the runtimes `make _runtime_android_arm64_arc _runtime_android_x64_arc` are built first.

## The Gradle project

Two files hold the whole configuration. The root `build.gradle` names the plugins; `host/build.gradle` is the application module, and every warning is an error:

```groovy
plugins { id 'com.android.application' }
android {
    namespace 'org.ospreylang.host'
    compileSdk 37
    ndkVersion '28.2.13676358'
    packaging { jniLibs { useLegacyPackaging true } }
    defaultConfig {
        applicationId providers.gradleProperty('osprey.id').get()
        minSdk 30
        targetSdk 37
        versionCode 1
        versionName '1.0'
        resValue 'string', 'osprey_name', providers.gradleProperty('osprey.name').get()
    }
    // Android lint checks everything, and every finding is an error.
    lint { checkAllWarnings true; warningsAsErrors true; abortOnError true; checkDependencies false }
    sourceSets.main.jniLibs.srcDirs = [rootProject.file('build/generated/jniLibs')]
}

// Every Kotlin warning is an error.
kotlin { compilerOptions { allWarningsAsErrors = true } }
```

The application id and label are Gradle properties, so one host packages any application. `gradle.properties` carries the defaults, `org.ospreylang.tally` and `Tally`, which `build.sh` overrides. `make _android-host` runs the strict part alone, the Kotlin compile and every lint check, and needs `ANDROID_HOME`:

```sh
scripts/mobile/gradlew -p src/toolchain/hosts/android --console=plain :host:compileDebugKotlin :host:lintDebug
```

The manifest asks for one permission, `INTERNET`, and declares one activity:

```xml
<activity android:name=".HostActivity" android:exported="true" android:windowSoftInputMode="adjustResize"
    android:configChanges="orientation|screenSize|keyboardHidden|screenLayout|smallestScreenSize">
    <intent-filter><action android:name="android.intent.action.MAIN" /><category android:name="android.intent.category.LAUNCHER" /></intent-filter>
</activity>
```

`configChanges` keeps the activity, and so the application's session, alive through rotation and keyboard changes: the host tells the application about the new appearance and size instead of restarting it. Backup is off, so the application's private store never leaves the device through it. The network security configuration permits cleartext to exactly two names, `127.0.0.1` and `localhost`, which is where `adb reverse` lands a development server; every other `http` ask must be HTTPS.

## The host, in Kotlin

`HostActivity` builds a page of the application's view over a diagnostic strip, starts the application with the platform name `android` and the app's files folder as home, and redraws on each frame:

```kotlin
override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    store = Store(adapters())
    if (intent.getBooleanExtra("view_check", false)) {
        ViewCheck.run(this, store)
        return
    }
    buildPage()
    store.onFrame = { redraw() }
    store.start(arguments(), dark(), "android", filesDir.path,
                java.util.TimeZone.getDefault().getOffset(System.currentTimeMillis()) / 1000L)
}

/** The launch arguments, as the application gathers them in order. */
private fun arguments(): List<String> = intent.getStringArrayListExtra("osprey_arguments") ?: emptyList()
```

Launch arguments ride the intent extra `osprey_arguments`, a string array, and reach the application in order through `osprey_app_argument`. The window draws edge to edge: the system bars and the keyboard pad the page, and the host's own canvas shows through the bars.

| File | Holds |
| --- | --- |
| `Bridge.kt`, `Store.kt` | The C boundary and the session: each call's frame leased, checked and kept as the last good one |
| `Rows.kt`, `Tree.kt` | Plain view rows and told component trees, checked row by row |
| `Plain.kt`, `Render*.kt` | The plain row renderer and the told component renderer: controls, framed, leaves, pages, status |
| `SceneView.kt`, `Scenes.kt` | Scene rows drawn on a canvas: rects, discs, strips, sprites, glyphs, lettering and paths |
| `Symbols.kt`, `Style.kt` | Symbols as the host's own monochrome vector drawables, tinted with the words they sit beside; the theme's tokens as colours |
| `Capabilities.kt`, `Adapters.kt`, `MeasureAdapter.kt` | The capability runner and its adapters |
| `ViewCheck.kt`, `JourneySteps.kt`, `Clock.kt`, `Events.kt` | The headless check, the self-test steps, the frame clock and the typed events |

A row keeps its view while its kind stays the same, and a told component node keeps its view across frames the same way, keyed by region key, position path and kind. So text fields hold their text, caret and focus across redraws.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> Android Studio's layout inspector over the Tally app: the <code>LinearLayout</code> page, the diagnostic <code>TextView</code> and the native <code>Button</code> and <code>EditText</code> views the told tree became</figcaption></figure>

## Component kinds drawn

Plain view rows: column, line, label, press, entry, gap, scroll, layer, toggle, picker with its options, rule, image, canvas with its scene, editor, menu and sheet. Scene rows: rects, discs, strips, sprites, glyphs, lettering and paths with fills, strokes, dashes, gradients and SVG arcs.

Told component kinds are read, checked and drawn as the SwiftUI host draws them, resolving the frame's `theme` record. The page is the theme's `background` token for the system appearance, text and tones come from the theme's tokens, buttons hug their labels, stacks lead their columns at the frame's gap or the theme's spacing step, multi-pane `split` and `aside` containers collapse to single-pane navigation on compact phone widths (< 600 dp) matching SwiftUI, and the root region is centred as SwiftUI centres one shorter than its window. The kinds: text, rich-text, label, icon, badge, pair, link, spacer, divider, progress, meter, segments, swatch, empty, image, scene, button, field, toggle, picker, disclosure, alert, editor, stack, framed, themed, slot, layer, section, screen, split, aside with its splitter, tabs, dialog, context-menu and rows.

### Kinds this host does not draw

Math nodes need a mathematics typesetter the platform's own views do not carry. Video needs a device-verified media pipeline. Board nodes need the stroke and lasso capture this host has not verified on a screen. Each is refused visibly where it would have been drawn, with the reason on the diagnostic strip. An option row means nothing outside its picker and draws nothing, as on every host.

<img src="/assets/images/issue-inbox-android.png" alt="Issue Inbox running natively on Android with Android views: a top app bar, a list of issue rows and a floating action button" width="1080" height="2400" loading="lazy">

## Capabilities

Each ask goes to one mechanical adapter that runs off the UI thread, is bounded by the limits Osprey named and can be cancelled by ticket. Adapters take the typed `Ask` the frame's ask rows became and answer with the result document the application reads; they decide nothing.

| Answered | How |
| --- | --- |
| `store-read`, `store-write`, `store-list`, `store-delete` | Over the app's private store in its files folder |
| `http` | Over `HttpURLConnection`, off the main thread |
| `read-texts` | For files this host itself imported |
| `measure-folders` | `MeasureAdapter.kt` walks each named folder's children to the bottom: allocated bytes as `st_blocks * 512`, a hard-linked file once per walk, links listed and never followed, the walk staying on its start volume, within an entry limit and a deadline. The result lands in the named slice |
| `choose-file` | Through the Storage Access Framework, completing with the bare path of the imported copy |
| `cancel` | Cancels the ticket's in-flight request |
| `animate` | Turns the choreographer frame clock on and off |
| `host-call`, `android` namespace | `open-url` hands an https page to the browser; `clipboard` reads or writes the person's clipboard |

Refused, with the typed refusal the SwiftUI host gives: every other capability. `run` and the process capabilities, because Android runs no child processes; `list-directories`; `read-plists`; `fingerprint`; `choose-folder` and `save-file`, because a storage-access tree is not a folder path an application could walk; `reveal`; `open-settings`; `recognise`; and host-calls outside the `android` namespace. Each refusal completes its ticket with the reason.

```kotlin
/** The `android` host-call namespace: `open-url` hands a page to the browser,
 * `clipboard` reads or writes the person's clipboard. */
if (ask.text(1) != "android") throw IOException("This host answers no ${ask.text(1)} host-calls")
done(when (ask.text(2)) {
    "open-url" -> openUrl(ask)
    "clipboard" -> clipboard(ask)
    else -> throw IOException("This host answers no ${ask.text(2)} host-call")
})
```

`open-url` opens an `https` address and refuses any other scheme.

## Checking it

`run.sh --view-check` runs the headless check instead of opening the application. It starts the activity with the `view_check` extra, requires a first frame with at least one row and nothing refused, presses the first actionable control (a plain row's action, or for a component frame the first told control with an `event` ordinal, a button before any other), and requires a second frame. The verdict is `OSPREY_ANDROID_VIEW_OK rows=<n>`, or the failure, written to the app's `files/view-check.txt` and to logcat under the tag `OspreyHost`.

```sh
bash src/toolchain/hosts/android/run.sh --view-check
# OSPREY_ANDROID_VIEW_OK rows=<n>

bash src/toolchain/hosts/android/run.sh --golden
# compares the settled screen, without its system bars, with goldens/android/<width>-ready.png
```

`--golden` opens the application in the day theme, closes any system dialog a cold emulator may show, waits until the app has focus and the screen has stopped changing, and compares the screenshot without its system bars with the application's `goldens/android/<width>-ready.png`, through ospreylang's `scripts/mobile/goldens.mjs`. A view check that times out prints logcat for `OspreyHost` and `AndroidRuntime` and exits 1.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> logcat in Android Studio filtered to <code>OspreyHost</code>, its line reading <code>OSPREY_ANDROID_VIEW_OK rows=…</code>, beside the emulator showing Tally</figcaption></figure>

<figure class="media-placeholder"><figcaption><strong>Film to come:</strong> <code>build.sh</code> linking both ABIs and installing on a Pixel, Tally opening, rotating with its count kept, and <code>--view-check</code> landing its verdict in logcat</figcaption></figure>

Next: [The browser host →](/docs/host-web/)
