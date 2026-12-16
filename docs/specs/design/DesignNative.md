# Design systems on Osprey Native [DESIGN-NATIVE]

**Status:** proposed. Plans: [design-native-styled](../../plans/design-native-styled.md), then [design-components](../../plans/design-components.md). Both follow the [core](DesignCore.md). Overview: [design systems](README.md). Questions: [review](../../reports/design-system-review.md).

`@osprey/design-native` is the thin adapter from any design system's output to Osprey Native views. Most of the work is five additions to Osprey Native, each independent of shadcn. Components need a few more: [Q-MISSING-EXTENSIONS](../../reports/design-system-review.md#q-missing-extensions).

## What exists today [DESIGN-NATIVE-TODAY]

Osprey Native has the right structure but not enough styling. FerroUI's own C ABI already has most of the missing desktop features. Read at `d10d423` and ospreylang v0.43.0.

| Feature | Osprey Native today | shadcn needs |
| --- | --- | --- |
| Theme colours | Solid `#RRGGBB` only, light and dark ([`theme.ospml`](../../../src/osprey/packages/native/src/theme.ospml)) | Alpha |
| Fills | One colour token per frame ([`presentation.ospml`](../../../src/osprey/packages/native/src/presentation.ospml)) | Alpha and gradients |
| Shadows | One preset, `floating` | Several layers with offset, blur, spread and colour |
| Borders and corners | One-point line; one radius for all corners | Width, sides and per-corner radius |
| Hover, pressed, focus | Fixed by each host | Chosen by the component variant |
| Buttons | Four roles: prominent, plain, destructive, filled ([`node.ospml`](../../../src/osprey/packages/native/src/node.ospml)) | Full style per variant and size |
| Popover, tooltip, table | No node for them | Anchored overlays and column layout |

- **FerroUI host:** a frame applies padding, size, growth and text size. It ignores fill, radius, border and shadow ([`view_layout.rs`](../../../src/toolchain/hosts/ferroui/view_layout.rs)).
- **Web host:** a frame already draws fill, border, radius and the `floating` shadow. It throws on any other shadow name ([`frame.ts`](https://github.com/Nimblesite/osprey/blob/v0.43.0/src/toolchain/vscode-extension/client/src/osprey-ui/frame.ts)).
- **FerroUI C ABI host:** it ignores frame styles completely. Treat it as a later target ([`nodes.ospml`](../../../src/osprey/packages/ferroui_native/src/nodes.ospml), [Q-FERROUI-HOST](../../reports/design-system-review.md#q-ferroui-host)).
- **SwiftUI and Android** start closer to the goal than the FerroUI host:

| Feature | SwiftUI today | Android today | To add |
| --- | --- | --- | --- |
| Fill, one-point line, radius | Drawn ([`Render.swift`](../../../src/toolchain/hosts/swift/Sources/OspreyShared/Nodes/Render.swift)) | Drawn ([`RenderFramed.kt`](../../../src/toolchain/hosts/android/host/src/main/java/org/ospreylang/host/RenderFramed.kt)) | Alpha, gradients, side widths, four radii |
| Shadow | `floating` only | None | Layers with spread and colour |
| State styles | Host default | Host default | Pressed, focus, selected, invalid, disabled |
| Anchored overlay | None | None | Popover, menu and tooltip placement |

FerroUI's C ABI already exposes box shadows, blur, gradients, style classes, pseudo-classes and popup types ([`abi.osp`](https://github.com/Nimblesite/osprey/blob/v0.43.0/src/osprey/packages/ferroui/src/abi.osp)).

## `Styled` node [DESIGN-NATIVE-STYLED]

A `Styled` component node carries a `BoxStyle` and its state styles around one child.

- Around a button, field, toggle or picker, the style applies to the control itself.
- Around anything else, it draws a box.
- `FrameStyle` stays unchanged, so existing apps look the same.
- It is a new node kind, not extra `FrameStyle` fields. Hosts already refuse unknown kinds, while an ignored field would fail silently.
- Component nodes cross the bridge as named records, so this should not change the row layouts in `native.td`. Confirm this with the ABI fingerprint test ([bridge spec](../applications/0053-NativeSharedViews.md)).

A control with several visible parts needs more than one style: [Q-STYLED-PARTS](../../reports/design-system-review.md#q-styled-parts).

## Alpha in theme colours [DESIGN-NATIVE-ALPHA]

Theme tokens accept `#RRGGBBAA` as well as `#RRGGBB`. Contrast checks must blend a translucent colour over its background first. Hosts that do not know the form drop it silently today: [Q-ALPHA-SILENT](../../reports/design-system-review.md#q-alpha-silent).

## State tracking [DESIGN-NATIVE-STATES]

Each host tracks hover, pressed and focus-visible locally and applies the matching style. Selected, open, invalid and disabled come from the app.

## `Anchored` overlay node [DESIGN-NATIVE-ANCHORED]

The node has a trigger, content, side, alignment, offset, open flag and dismiss message. The host places the content above other views, flips it at window edges, closes it on Escape or an outside press, and returns focus to the trigger. Tooltips use the same node without taking focus. Who opens a tooltip is open: [Q-TOOLTIP-STATE](../../reports/design-system-review.md#q-tooltip-state).

## `Grid` node [DESIGN-NATIVE-GRID]

The node has fixed, natural and shared column widths, plus optional table semantics for header, row and cell.

## Host mapping [DESIGN-NATIVE-MAPPING]

| Feature | Web host | FerroUI host |
| --- | --- | --- |
| Solid and gradient fills | CSS `background` | Solid or gradient brush |
| Shadows | CSS `box-shadow` | `BoxShadow`, or `ferro_draw_shadow` |
| Border and corners | CSS border and radius | `Border` control |
| Focus ring | CSS outline or shadow | Extra shadow or outer border |
| State styles | Generated CSS classes | Styles that select pseudo-classes |
| Overlay | Element above the page with computed placement | `Popup` or `Flyout` |
| Motion | CSS transitions | FerroUI transitions |

The FerroUI column names features present in its C ABI. Confirm that each works through the frame API the host uses. The research doc has no SwiftUI or Android column: [Q-PHONE-SHADOWS](../../reports/design-system-review.md#q-phone-shadows).

The web renderer must build CSS only from checked numbers and colours. It must never insert app text into a style.

## Where the changes go [DESIGN-NATIVE-OWNERS]

| Change | Repository |
| --- | --- |
| `Styled`, `Anchored`, `Grid`, theme alpha | `Nimblesite/osprey-native`, in `@osprey/native` |
| FerroUI drawing | `Nimblesite/osprey-native`, in `src/toolchain/hosts/ferroui` |
| Shared web renderer | `Nimblesite/osprey`, in the VS Code extension's `osprey-ui` folder |
| Missing C ABI features | `wieslawsoltes/FerroUI` |

This repository's [rules](../../../AGENTS.md) forbid editing ospreylang files from here. Web renderer changes need their own pull request and an ospreylang release. Then update `scripts/osprey-version`. ospreylang is also refusing new features: [Q-WEB-RENDERER](../../reports/design-system-review.md#q-web-renderer).

## Web target, required [DESIGN-NATIVE-WEB]

The web build runs the app's own Osprey code as a wasm32 module. The browser host reads its frames from WebAssembly memory and draws them as HTML and CSS ([bridge](https://ospreynative.dev/docs/bridge/), [web host](https://ospreynative.dev/docs/host-web/)).

The [shadcn gallery](Shadcn.md#gallery-shadcn-gallery) uses FerroUI WebAssembly to render the Osprey app's scene frames on its canvas. The rest of this section describes the shared web host for other apps.

For those it is not FerroUI's GPU canvas in the browser. Scenes use the web renderer's canvas; controls are page elements. Desktop and web should match in tokens, sizes and behaviour, not pixel for pixel.

Set the hosts in `native.toml`:

```toml
[native]
hosts = ["ferroui", "web"]
```

Run and build it:

```sh
osprey-native run --host web
osprey-native build --host web
```

In an `osprey-native` checkout, the host scripts do the same job:

```sh
node src/toolchain/hosts/web/scripts/build.mjs --app my-app --title "My App" --out target/web
node src/toolchain/hosts/web/scripts/serve.mjs --root target/web --port 8080
```

Constraints:

- **No custom FFI.** The compiler rejects it, even inside unused functions.
- **Effects:** the core should use none. The adapter may use value effects. `once` continuations are rejected on wasm, and multi-shot is listed as deferred in the [target spec](https://github.com/Nimblesite/osprey/blob/v0.43.0/docs/specs/compiler/0022-WebAssemblyTarget.md).
- **Memory:** use the default ARC backend. `--memory=gc` is rejected.
- **Fonts:** put `.ttf` or `.otf` files in `assets/fonts`; the build inlines them.
- **Dark mode:** the host sends an `appearance` event when the browser preference changes.
- **Reduced motion:** the host must honour the browser setting over the component's `Motion`. The other hosts need the same rule: [Q-REDUCED-MOTION](../../reports/design-system-review.md#q-reduced-motion).
- **Capabilities:** components must not need HTTP, files, clipboard or storage.

### Web acceptance [DESIGN-NATIVE-WEB-ACCEPT]

The web target passes when all of these are true:

- The gallery compiles from the same Osprey source as the desktop gallery.
- The output contains a wasm module built by the Osprey compiler, with no hand-written JavaScript copy of any component or style.
- Every version 1 component renders without a host diagnostic.
- Layered shadows, gradients, alpha, hover and focus rings match the reference goldens ([Q-REFERENCE-GOLDENS](../../reports/design-system-review.md#q-reference-goldens)).
- Keyboard, pointer, text entry and light/dark switching pass in Chromium, Firefox and WebKit.
- The core also compiles alone to wasm32 and returns the same resolved styles as the native build.
- CI builds, serves and tests the web gallery on every change ([Q-CI-COST](../../reports/design-system-review.md#q-ci-cost)).

## iOS and Android targets, required [DESIGN-NATIVE-MOBILE]

Phones use Osprey Native's existing hosts: SwiftUI on iOS 18 or later, and Android views on Android 11 (API 30) or later. Both run the same core, adapter and app code as desktop and web. Both must gain `Styled`, `Anchored`, `Grid` and alpha colours.

- **Touch has no hover.** Never put an action or essential text behind hover. Apply hover styles only when a pointer is attached.
- **Tooltips** open on long press and remain available to screen readers.
- **Touch targets** are at least 44 points on iOS and 48 dp on Android. Small controls keep their look but get a larger press area.
- **Overlays** stay inside the safe area and above the on-screen keyboard. The Android Back action closes the top overlay first.
- **Select and menus** may open as a bottom sheet on narrow screens. The app's messages must not change.
- **Text** follows the system text size without clipping.
- **Accessibility:** VoiceOver and TalkBack announce each control's role, label, value and state.
- **Rotation** keeps open overlays, typed text and focus.

Build and check the gallery from an `osprey-native` checkout, following the [SwiftUI](https://ospreynative.dev/docs/host-swiftui/) and [Android](https://ospreynative.dev/docs/host-android/) host guides for setup:

```sh
OSPREY_SWIFT_APP=path/to/gallery bash src/toolchain/hosts/swift/ios.sh ios-sim --golden
OSPREY_ANDROID_APP=path/to/gallery bash src/toolchain/hosts/android/build.sh
bash src/toolchain/hosts/android/run.sh --golden
```

`run.sh` also reads `OSPREY_ANDROID_APP` and falls back to Tally, so set it on that line too.

### Mobile acceptance [DESIGN-NATIVE-MOBILE-ACCEPT]

The mobile targets pass when all of these are true:

- The gallery runs on an iPhone, an iPad, an Android phone and an Android tablet from the shared source.
- Every version 1 component renders without a host diagnostic.
- Light and dark goldens pass in CI on an iOS simulator and an Android emulator.
- Touch, hardware keyboard, rotation, large text, VoiceOver and TalkBack checks pass.
- One signed build has been checked on a physical device for each platform.

## Verification [DESIGN-NATIVE-VERIFY]

- **Adapter:** view-tree tests with `@osprey/uitest` for role, label, value and messages.
- **Hosts:** light and dark goldens on FerroUI, web, iOS and Android, plus refusal tests for malformed styles.
- **Web:** browser tests against the compiled wasm gallery.
- **Performance:** measure frame size and time for a gallery of 500 styled controls before and after `Styled`. Share repeated styles if the cost is significant.
- **Repository gates:** both repositories treat lint warnings as errors, and osprey-native requires at least 95% line coverage per project.
