# Golden rendering on every host [NATIVE-GOLDENS]

**Status:** partial. FerroUI (headless, Linux and macOS), WinUI (100 % and 150 %), SwiftUI (macOS 26, iOS),
Android and the browser (Linux and macOS) already hold goldens for some apps. No host holds them for every app,
and no golden yet records the environment it was rendered in. [host-goldens](../../plans/host-goldens.md)
delivers the rest.

## Aim [NATIVE-GOLDENS-AIM]

Every host draws the same frame identically from one Osprey Native version to the next. Each app's self-test
captures its screens on **every** host (FerroUI, GPUI while it lives, SwiftUI on macOS and iOS, Android, WinUI
and the browser), and CI compares every capture byte for byte with a committed golden. A pixel that changes
between versions is a regression until a reviewed golden update says otherwise.

## Pixel perfect means one pinned environment [NATIVE-GOLDENS-ENV]

Text rendering, font files, hinting and rasterizers change between OS and UI toolkit versions. The same frame
therefore renders differently on macOS 15 and macOS 26 (Nimblesite/osprey#534, wieslawsoltes/FerroUI#2256), and
likewise across SwiftUI, WinUI, Android system images and browser releases. A golden can only be pixel perfect
for the environment that rendered it, so:

- **[NATIVE-GOLDENS-ENV-LINUX]** Hosts that can render on Linux (FerroUI headless, GPUI, the browser) render
  their goldens in one **pinned Linux dev container**: an image fixed by digest, with its fonts, Mesa/llvmpipe
  and browser fixed with it. Developers and CI run that same container, so its goldens are exact on any machine.
- **[NATIVE-GOLDENS-ENV-PLATFORM]** Hosts bound to their vendor's OS (SwiftUI, iOS, WinUI, Android) render on
  pinned runner images: an explicit `macos-NN` / `windows-NNNN`, never `-latest`, an exact Xcode and simulator
  runtime, and an exact Android system image and emulator. Expect drift across macOS versions, SwiftUI
  versions, Windows builds and Android images. Each drift is recorded as a new golden set, never absorbed.

## Golden key [NATIVE-GOLDENS-KEY]

A golden's path names everything that changes its pixels:
`goldens/<host>/<environment>/<scale>/<screen>.png`, where `<environment>` is the container digest's short
name for Linux and the OS major version plus the toolkit or SDK version elsewhere (`macos-26-swiftui-7`,
`windows-26100`, `android-36`). The comparison picks the set for the environment it runs in. **An environment
with no set fails**: it never falls back to another environment's set.

## Comparison [NATIVE-GOLDENS-COMPARE]

- **Exact** by default: equal decoded pixels. ❌ tolerance on the pinned Linux container.
- **[NATIVE-GOLDENS-COMPARE-TOLERANCE]** A vendor-bound host may declare a per-host tolerance in one checked-in
  file (maximum changed pixels and channel delta). A tolerance can only shrink; raising it is a reviewed spec change.
- A failure writes the actual image and a diff image beside the golden, as CI artifacts.

## Updating goldens [NATIVE-GOLDENS-UPDATE]

`OSPREY_UPDATE_GOLDENS=1` rewrites goldens for the environment it runs in. Each update lands in its own PR
that names the cause (an intended UI change, or a new environment: a runner image, OS, SDK or font bump) and
shows the diff images. A new environment adds a set beside the old one; the old set is deleted only when no
pinned runner uses it.

## Coverage [NATIVE-GOLDENS-COVERAGE]

Every app in [NATIVE-APPS-ALL] has goldens on every host that runs it, for every screen its self-test reaches,
at every scale the host supports (WinUI 100 % and 150 %, phones at their pinned device). A host conformance run
([NATIVE-HOSTS-CONFORMANCE]) fails any app and host pair without goldens.
