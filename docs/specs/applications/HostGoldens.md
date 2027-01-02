# Golden rendering on every host [NATIVE-GOLDENS]

**Status:** partial. FerroUI (headless, Linux and macOS), WinUI (100 % and 150 %), SwiftUI (macOS 26, iOS),
Android and the browser (Linux and macOS) already hold goldens for some apps. No host holds them for every app,
and only the markup preview's and shadcn's record the environment they were rendered in ([NATIVE-GOLDENS-KEY]). [host-contract](../../plans/host-contract.md)
delivers the rest.

## Aim [NATIVE-GOLDENS-AIM]

Every host draws the same frame identically from one Osprey Native version to the next. Each app's self-test
captures its screens on **every** host (FerroUI, SwiftUI on macOS and iOS, Android, WinUI
and the browser), and CI holds every capture to a committed golden. More change than the suite allows is a
regression until a reviewed golden update says otherwise.

## Pixel perfect means one pinned environment [NATIVE-GOLDENS-ENV]

Text rendering, font files, hinting and rasterizers change between OS and UI toolkit versions. The same frame
therefore renders differently on macOS 15 and macOS 26 (Nimblesite/osprey#534, wieslawsoltes/FerroUI#2256), and
likewise across SwiftUI, WinUI, Android system images and browser releases. A golden can only be pixel perfect
for the environment that rendered it, so:

- **[NATIVE-GOLDENS-ENV-LINUX]** Hosts that can render on Linux (FerroUI headless, the browser) render
  their goldens in one **pinned Linux dev container**: an image fixed by digest, with its fonts, Mesa/llvmpipe
  and browser fixed with it. Developers and CI run that same container, so its goldens are exact on any machine.
- **[NATIVE-GOLDENS-ENV-PLATFORM]** Hosts bound to their vendor's OS (SwiftUI, iOS, WinUI, Android) render on
  pinned runner images: an explicit `macos-NN` / `windows-NNNN`, never `-latest`, an exact Xcode and simulator
  runtime, and an exact Android system image and emulator. Expect drift across macOS versions, SwiftUI
  versions, Windows builds and Android images. Each drift is recorded as a new golden set, never absorbed.

## Golden key [NATIVE-GOLDENS-KEY]

A golden's path names everything that changes its pixels:
`goldens/<host>/<environment>/<scale>/<screen>.png`, where `<environment>` is the container digest's short
name for Linux and the OS major version plus the toolkit or SDK version elsewhere (`macos-26-sdk-26`,
`windows-26100`, `android-36`). The comparison picks the set for the environment it runs in. **An environment
with no set fails**: it never falls back to another environment's set.

## Comparison [NATIVE-GOLDENS-COMPARE]

A golden test compares the new screenshot with the saved one. A stated percentage of the pixels may differ; above it the
test **fails**.

- **[NATIVE-GOLDENS-COMPARE-ONE]** One comparison serves every host and suite: the Rust crate
  `src/toolchain/hosts/goldens`. `osprey-native goldens <shots> <goldens> [--allow 0.1%] [--shade 4] [--of-ink] [--update]` runs it
  from any script; `uitest::Goldens` in `@osprey/uitest` runs it from an Osprey test; FerroUI's host links it. ❌ a second
  comparer in any language. WinUI (`goldens.ps1`), SwiftUI (`SelfTest.swift`), Android and iOS (ospreylang's
  `scripts/mobile/goldens.mjs`) and Talon's Playwright suite still carry their own.
- **[NATIVE-GOLDENS-COMPARE-ALLOWANCE]** `--allow` is the percentage of pixels that may differ, from 0 to below 100; 0.1
  when a suite states none. `--shade` is how far, of 255, a channel may move before its pixel counts; 4 when unstated. A
  suite states the smallest allowance that holds on its pinned environment, and raising one is a reviewed change. FerroUI's
  headless platform draws the same pixels every time, so its host allows 0.
- **[NATIVE-GOLDENS-COMPARE-INK]** `--of-ink` takes the percentage of the pixels either picture draws on (a channel more than
  `--shade` from the golden's first pixel, its ground), not of the whole frame: a sparse picture that lost what it draws
  then fails. The shadcn gallery holds every shown example to upstream's own pixels this way ([SHADCN-GALLERY-GOLDENS]).
- **[NATIVE-GOLDENS-COMPARE-FAILS]** These fail whatever the allowance: a shot with no golden, a golden with no shot, a
  changed size, a missing or damaged file, a folder with no shots, and a comparison that cannot run. SwiftUI's self-test
  takes every picture before it fails, so a new environment's set comes from the one run that refused it.
- A failure says the percentage, the pixel count, the furthest channel and the area that differs, and writes
  `<name>-diff.png` beside the shot, each differing pixel red and the rest faded. CI keeps both as artifacts.
- A percentage covers the whole picture, so one small control can vanish from a large one within it. Keep shots to one
  screen or component, and assert what the screen says by label as well ([UI-MACHINE-TEST]).

## Updating goldens [NATIVE-GOLDENS-UPDATE]

`OSPREY_UPDATE_GOLDENS=1` rewrites goldens for the environment it runs in. Each update lands in its own PR
that names the cause (an intended UI change, or a new environment: a runner image, OS, SDK or font bump) and
shows the diff images. A new environment adds a set beside the old one; the old set is deleted only when no
pinned runner uses it.

## Coverage [NATIVE-GOLDENS-COVERAGE]

Every app in [NATIVE-APPS-ALL] has goldens on every host that runs it, for every screen its self-test reaches,
at every scale the host supports (WinUI 100 % and 150 %, phones at their pinned device). A host conformance run
([NATIVE-HOSTS-CONFORMANCE]) fails any app and host pair without goldens.
