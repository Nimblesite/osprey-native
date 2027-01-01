---
layout: layouts/docs.njk
title: "Self-tests and goldens"
lead: "One script beside each application, naming only what a screen reader announces, drives the real window on every host. Each shot keeps a picture and the accessibility tree; goldens compare the picture, per display scale."
section: "Hosts & Shipping"
prevUrl: /docs/host-web/
prevTitle: "Web: the browser host"
permalink: /docs/self-tests-and-goldens/
---

Every application folder can hold a `self-test.json`. Its steps name only what a person reads and a screen reader announces: a button's label, the words a screen shows, a row's text. Because a script names nothing about pixels or positions, the same file drives the FerroUI host, the WinUI host, the GPUI host's real window and C boundary alone, the macOS window, and the app running on an iOS simulator. Each `shot` step keeps a picture of the window and the accessibility tree beside it, and the goldens compare the picture with the one committed beside the application.

<figure class="video-card">
  <video controls preload="metadata" poster="/assets/videos/osprey-ui-testing-by-label-poster.jpg">
    <source src="/assets/videos/osprey-ui-testing-by-label.mp4" type="video/mp4">
    <track src="/assets/videos/osprey-ui-testing-by-label.en.vtt" kind="captions" srclang="en" label="English" default>
  </video>
  <figcaption><strong>Test by label, not by pixels</strong><span>A borrowed film from ospreylang. A control's role and label survive a redesign that moves it; a pixel guess does not. The film walks the tree a screen reader reads, acts on a control by label, and shows that a failing test prints exactly that tree.</span></figcaption>
</figure>

## A script

A script is a list of steps, and a step is one verb with its words:

```json
{
  "steps": [
    { "wait": "Count 0" },
    { "wait": "Load" },
    { "shot": "1-started" },
    { "invoke": "Add" },
    { "wait": "Count 1" },
    { "invoke": "Add" },
    { "wait": "Count 2" },
    { "type": ["Note", "kept in the sandbox's store"] },
    { "shot": "2-counted-and-typed" },
    { "invoke": "Load" },
    { "wait": "Count 2" },
    { "shot": "3-loaded" }
  ]
}
```

That is the probe's whole script, `src/toolchain/hosts/ferroui/probe/self-test.json`. It waits until the screen shows `Count 0` and a control named `Load`, takes a picture, presses `Add` twice and waits for the count to follow each time, types into the field named `Note`, takes a second picture, presses `Load`, waits, and takes a third. The probe asks for a store read on `Load`, so the last two shots show the note replaced by the read's outcome.

### The steps

These steps name words, so every host that plays a script reads them the same way:

| Step | Words | Does |
| --- | --- | --- |
| `wait` | the words | Waits until the screen shows them |
| `gone` | the words | Waits until the screen no longer shows them |
| `invoke` | a label | Presses the control that label names: a button, a context-menu command, a disclosure |
| `toggle` | a label | Flips the switch that label names |
| `type` | a label, the text | Enters the text into the field (or canvas scene text entry) that label names |
| `choose` | a row, or a picker and a row | Picks a row or a picker item by its text or key |
| `sleep` | seconds | Waits |
| `shot` | a name, or a name and a window title | Keeps a picture of the main window (or, headless in FerroUI, of the open window with that title, such as `["2-patch", "Patch — glow"]`) and the accessibility tree, both under that name; a title no open window has fails, naming the open one |

The desktop hosts add steps for scenes and for time:

| Step | Words | Does | Hosts |
| --- | --- | --- | --- |
| `key` | a key | Presses and releases a key in the scene | FerroUI, GPUI, WinUI |
| `frames` | a count | Lets that many display frames run | FerroUI, GPUI, WinUI |
| `set` | a label, a value | Puts the slider that label names to a value | FerroUI, GPUI, WinUI |
| `drag` | a label, dx, dy | Moves a movable scene element by a distance in scene units | FerroUI, GPUI, WinUI |
| `context` | a label | Right-clicks a scene element or runs its context command | FerroUI, GPUI |
| `resize` | a width | Resizes an aside's splitter | macOS |
| `panel` | `cancel` | Dismisses an open panel | macOS |
| `select`, `selected`, `selected-contains`, `copy`, `paste-image`, `select-all` | words | Select text across a frame's selection group, then check, copy or paste it | macOS |
| `click`, `press` | a word, a key | Click a word or press a key through the window's real events | macOS |

A host that meets a step it does not know fails the run and says so.

A label is matched in full first, then as the first control whose label holds the words. A choice is matched exactly before by substring, so `High` picks the effort picker's `High` before a model named `Highspeed`. A closed disclosure's children are not on show, and a tab bar shows every tab's name but only the chosen tab's page.

## What a shot keeps

Every `shot` writes two records into the shots folder: a PNG of the window and `<name>.access.txt`, the accessibility tree as an agent reads it. The tree is one line per thing that can act, in drawing order, with the words on show between them:

```text
text "Count 2"
button "Add"
field "Note"
button "Load"
```

A control a frame disabled reads `disabled` after its label. A failure prints the same tree after the reason, so an agent reading the log sees what it may act on:

```text
step 5 invoke Add: nothing offers "Add"
the accessibility tree offers:
text "Count 2"
button "Add" disabled
field "Note"
button "Load"
diagnostics: []
```

Any diagnostic the application reports fails the run, even when every step passed. A diagnostic is why the application refused an event, and a self-test never passes over a refusal.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> a shots folder with <code>1-started.png</code>, <code>2-counted-and-typed.png</code>, <code>3-loaded.png</code> and their three <code>.access.txt</code> files, the pictures showing Count 0, Count 2 with the typed note, and the loaded note</figcaption></figure>

## With a window, and without

The same script runs two ways.

<ul class="prose-list">
  <li><strong>Windowed</strong>, the host opens its real window, drives the real controls and waits for a rendered frame before each shot. Each step waits up to its patience before it fails: 60 seconds on the GPUI and macOS hosts, 30 on iOS and 90 on WinUI. The GPUI host looks every 50 milliseconds and the WinUI host every 100.</li>
  <li><strong>Headless</strong>, nothing appears on screen. A <code>wait</code> sends display frames until the words appear, up to 600 frames; on FerroUI, frames tick in real time and those sent while a process the app ran is still running don't count, up to five minutes, so live playback can finish. The GPUI host plays the script against the C boundary alone, so each <code>shot</code> keeps the accessibility tree only. The FerroUI host opens its real window on FerroUI's headless platform, which draws on the CPU with the embedded Inter font and needs no display, so each <code>shot</code> keeps a PNG too.</li>
</ul>

```sh
# GPUI: the same script, both ways
src/toolchain/hosts/gpui/run.sh --self-test src/toolchain/hosts/ferroui/probe/self-test.json target/gpui-self-test
src/toolchain/hosts/gpui/run.sh --self-test src/toolchain/hosts/ferroui/probe/self-test.json target/gpui-self-test --headless
# self-test ok (12 steps, in a window)
# self-test ok (12 steps, no window)

make _gpui-self-test     # every desktop app's headless self-test in the GPUI host
```

A windowed shot waits for a real frame: the host asks the window to refresh and keeps the picture only after the next display frame arrives. The desktop must be unlocked and rendering, because a stale initial picture or a text assertion alone does not verify the window. The GPUI host also refuses a shot that is empty or blank, where every pixel is the same colour.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the probe's three shots side by side on macOS in the GPUI host, light theme, after the windowed self-test</figcaption></figure>

## A steady clock on WinUI

WinUI draws a window off screen with `--headless`, never activating it, so a test runs without anything appearing or taking focus. Under `--self-test` the clock is steady: a `frames` step lets exactly that many 1/60-second frames run and the scene stands still otherwise, so the same script takes the same pictures on every run.

```powershell
./self-test.ps1 -Exe OspreyHost/bin/Release/net10.0-windows10.0.26100.0/win-x64/publish/OspreyHost.exe `
    -Dll <app>/build/app.dll -Script <app>/self-test.json -Shots shots -Headless
```

The harness brings the window to the front the way test tools do: a mouse move of no distance lifts the foreground lock without a keyboard cue, which would draw focus rings in the pictures. Its time budget is derived from the journey, never a fixed clock: each step owns its full patience plus each picture's settle time, so the outer limit can never fire before a step's own patience does. When the host fails, the harness prints the trail it left, keeps a picture of the desktop and, given the folder Windows Error Reporting writes to, the debugger's analysis of each crash dump.

A WinUI self-test writes more than the shared records:

| File | Contents |
| --- | --- |
| `<name>-content.png` | The window's content, drawn without the desktop behind it; the picture the goldens compare |
| `<name>-screen.png` | The window's client area as the screen shows it; kept only when the window is on screen |
| `<name>.access.txt` | The accessibility tree |
| `scale.txt` | The display's scale in percent, which selects the goldens |
| `self-test.txt` | The trail of every step and the verdict, `PASS` or `FAIL <why>` |
| `progress.txt` | The trail as it is written, for a harness to read while the run is still going |

## Goldens

A golden is a saved screenshot. The test takes a new one and compares the two: a percentage of the pixels you choose may differ, and above it the test fails. `osprey-native goldens` compares two pictures, or two folders of them:

```sh
osprey-native goldens target/shots tests/goldens --allow 0.1%
osprey-native goldens target/shots tests/goldens --update   # save these shots as the goldens
```

A failure says what share of the pixels changed and where, and leaves `<name>-diff.png` beside the shot with each changed pixel in red. A shot with no golden, a golden with no shot, a changed size and a damaged file always fail. From an Osprey test, `uitest::Goldens` runs the same comparison:

```ospml
shelf = Goldens::shelf ("target/shots", "tests/goldens")

test ("checkout looks as it did", \() => expect (Goldens::held (shelf, "checkout"), ""))
```

Text rendering, font files, hinting and rasterizers change between OS and UI toolkit versions: the same frame draws differently on macOS 15 and macOS 26, and likewise across SwiftUI versions, Windows builds, Android system images and browser releases. A golden is therefore pixel-identical only inside one pinned environment, never across every machine.

<ul class="prose-list">
  <li><strong>One pinned Linux container:</strong> hosts that render on Linux (FerroUI headless, GPUI and the browser) share one container image pinned by digest, with its fonts, Mesa/llvmpipe and browser fixed together. Developers and CI run that same container, so a suite can allow little or no difference on any machine.</li>
  <li><strong>Pinned vendor runners:</strong> hosts bound to their vendor's OS (SwiftUI on macOS and iOS, WinUI and Android) run on explicit OS and SDK versions (<code>macos-NN</code>, <code>windows-NNNN</code>, exact Xcode and simulator runtime, exact Android system image — never <code>-latest</code>). Expect drift across macOS, SwiftUI, Windows and Android releases; each new environment records its own golden set via <code>OSPREY_UPDATE_GOLDENS=1</code> in a reviewed update instead of absorbing drift into an older set.</li>
  <li><strong>Environment key:</strong> the target layout keys every golden by everything that changes its pixels, <code>goldens/&lt;host&gt;/&lt;environment&gt;/&lt;scale&gt;/&lt;screen&gt;.png</code> (for example <code>macos-26-swiftui-7</code>, <code>windows-26100</code> or <code>android-36</code>). An environment with no golden set fails explicitly rather than falling back to another environment's set.</li>
</ul>

Current per-host sets live beside each application, per platform and, on Windows, per display scale:

```text
<app>/goldens/ios/<width>-<shot>.png        # iOS, by simulator width
<app>/goldens/ios/<width>-ready.png         # the app opened and settled, for --golden
<app>/goldens/android/<width>-ready.png     # Android, for run.sh --golden
<app>/goldens/windows/<percent>/<shot>.png  # WinUI, per display scale
src/toolchain/hosts/ferroui/probe/goldens/windows/100/1-started.png
src/toolchain/hosts/ferroui/probe/goldens/windows/150/3-loaded.png
```

The `--golden` comparisons take the screen without its system bars, so the picture is the application alone. The mobile comparison is ospreylang's `scripts/mobile/goldens.mjs`, which `ios.sh --journey` runs once per shot and `run.sh --golden` runs once for the settled screen.

### How WinUI compares

`goldens.ps1` compares each picture of the window's content with the golden of the same name, allowing any pixel to land one pixel over, because WinUI's rounding of layout can move text and edges by one pixel between runs. A pixel differs when any channel is off by more than the tolerance, 24. A picture fails when more than a fraction of its pixels, 0.002, differ, or when its size differs; a diff picture is then written beside it with each differing pixel painted red. A shot with no golden fails too.

```powershell
./goldens.ps1 -Shots target/winui-shots/probe -Goldens src/toolchain/hosts/ferroui/probe/goldens/windows
# 1-started: <n> of <total> pixels differ (<percent>)
# 2-counted-and-typed: <n> of <total> pixels differ (<percent>)
# 3-loaded: <n> of <total> pixels differ (<percent>)
# PASS 3 goldens

./goldens.ps1 -Shots target/winui-shots/probe -Goldens src/toolchain/hosts/ferroui/probe/goldens/windows -Update
# updated 3 goldens in <Goldens>\<percent>
```

The screen picture is held to the same golden, drawn over the backdrop, every pixel. Where the content is clear the screen shows the Mica backdrop, which follows the wallpaper, so the backdrop is taken from the screen itself: the screen's mean colour where the golden is clear. The two are lined up within a few pixels, since the content's picture can reach a little past the area it is laid out in. So what a person sees is checked too.

A `live.json` beside a scale's goldens lists `[x, y, width, height]` rectangles of the golden that show the machine rather than the app, such as how full its disk is. Those pixels are not compared, and `-Update` keeps the file.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> a <code>2-counted-and-typed-diff.png</code> beside its shot and golden: the differing pixels red, the rest faded, the note field's text one pixel over</figcaption></figure>

### How FerroUI compares

FerroUI's headless platform draws the same frame as the same bytes inside a given environment, so its goldens are compared pixel for pixel: one differing pixel, a different size or a missing golden fails the run, and a failing shot leaves `<name>-diff.png` beside it with each differing pixel red and the rest faded. Each OS — and on macOS, each major version — keeps its own goldens (`goldens/ferroui/<os>`), because macOS rasterises glyphs with CoreText (which varies across macOS versions) and Linux with FreeType, so their text edges differ by a few pixels.

```sh
osprey-native run -- --self-test self-test.json shots --headless --goldens goldens/ferroui/macos
# 1-started: all 960000 pixels match
# self-test ok (12 steps, headless FerroUI window)

osprey-native run -- --self-test self-test.json shots --headless --goldens goldens/ferroui/macos --update-goldens
make -f scripts/make/osprey-native.mk ferroui-self-test   # the probe, held to src/toolchain/hosts/ferroui/probe/goldens/ferroui/<os>
```

<div class="prose-callout">
  <p><strong>GPUI keeps pictures but does not yet compare them.</strong> Its self-test writes a PNG and an accessibility snapshot under <code>target/gpui-self-test/</code>, refuses a blank picture, and holds every text assertion to the words on screen. Comparing those pictures with committed goldens is work still to do.</p>
</div>

## Stand-ins for what no script can reach

A script can press a button, but it cannot answer a model server or pick a folder. A self-test can install doubles for those, and each run gets a store of its own:

| Host | Flag | Stands in for |
| --- | --- | --- |
| macOS | `--http-double <replies.json>` | `http`: a file of replies answered in order, with each request recorded beside the shots |
| macOS | `--folder-double <folder>` | `choose-folder`: one folder |
| macOS | `--store <folder>` | The person's store |
| WinUI | `--http-double <replies.json>`, `--folder-double <folder>`, `--store <folder>` | The same three |
| WinUI | `--patience <seconds>` | How long a step may wait, 90 by default |

A replies file holds a list of replies, each with a status and a body, and may hold a model list a provider serves:

```json
{ "models": { "deepseek-chat": {} },
  "replies": [ { "status": 200, "body": "{\"text\":\"Hello\"}", "delayMs": 0 } ] }
```

A double answers only an authorized `POST`, in order, and records where each request went and what it carried, never the key. A request to a server on this machine is real in a doubled run: only the model is the double.

On Windows, `app.ps1 -App <app> -Test` runs the self-test inside the app's sandbox through its execution alias. The sandbox may write only its own LocalState, so the pictures are taken there and copied out before `goldens.ps1` compares them. A fixture the script opens, such as Storage's folder tree, is built in LocalState too, the one folder the sandbox may always read. `-Update` rewrites the goldens from that run's pictures.

## Headless checks, before any script

Each host also has a short check that needs no script at all. It opens an application with no person present and reads the first frames back out of the checked boundary.

| Host | Command | Requires | Prints |
| --- | --- | --- | --- |
| GPUI | `run.sh --smoke` | The probe, or `OSPREY_GPUI_APP` with a `smoke.jsonl` | Start, one tap on `Add` by its words, then `Count 1`; `smoke ok` |
| macOS | `view.sh --view-check` | Tally, or `OSPREY_SWIFT_APP` | Three taps, a rename, a restyle and a refused event, read from the frame; `PASSED` or `FAILED: <why>` |
| macOS | `OspreyViewHost --open-check` | Any application | Opens, draws a checked frame with controls, reports nothing wrong; `PASSED: <n> controls` |
| iOS | `ios.sh ios-sim --view-check` | A simulator | The same journey on the device; `OSPREY_IOS_VIEW_OK`, also written to `Documents/view-check.txt` |
| Android | `run.sh --view-check` | A device or emulator | A first frame with at least one row and nothing refused, then a second frame after the first actionable control; `OSPREY_ANDROID_VIEW_OK rows=<n>` |

A smoke run can also replay a recorded script, one JSON object a line, each a typed event and what to expect of the frame it draws:

```json
{"send": null, "expect": {"root": true}}
{"send": {"control": {"label": "Add", "words": ""}}, "expect": {"text": {"contains": "Count 1"}}}
{"send": {"frame": 0.0166}, "expect": {"primitives": 120}}
{"send": {"completed": {"ticket": "load:1", "reason": "no such store entry memo.txt"}}, "expect": {"diagnostics": 0}}
```

`send` may be a `control`, a `pointer` over the first scene, a `key`, the scene `viewed` at a size, a `frame`, a `phase`, an `appearance` change or a `completed` ticket; `expect` may require a root, a number of scene primitives, the capability names requested in order, a substring among the words shown, and the exact number of diagnostics. By default the run answers a `run` ask with a simulated receipt; `--live-processes` runs it through the real process adapter instead, which is how a headless journey scans real plugin binaries.

## The package's own suite, with no host

Below every host, the `@osprey/native` suite drives the probe through the same calls a host makes, with every frame dropped. `Probes` wraps the real `Surfaces::open` and `Hosting::event`, so a test is a host in miniature:

```ospml
first = Probes::started ()                       // open on a Linux host at clock 1
second = Probes::posted (first, 2, "hello")      // control 2 delivers "hello"
expect (Probes::written second, "echo=hello")    // the step wrote a host-held slice
night = Probes::sent (first, touchOf (Hosting::appearance, 0, "", true))
expect (night.surfaceDark, true)                 // an appearance change redraws dark
```

```sh
make test        # the canary: the @osprey/native suite
make ci          # the compiler, the canary, the Rust hosts, the SwiftUI host on a Mac, the web host, the website
```

`make ci` is the whole ladder: every app and host suite, each self-test above, and the website's journeys, in one run.

<figure class="media-placeholder"><figcaption><strong>Film to come:</strong> the probe's script played once on each host in turn, GPUI windowed, GPUI headless, WinUI off screen at 150 percent, macOS, and the iOS simulator, every run ending <code>ok (12 steps)</code> and three matching goldens</figcaption></figure>
