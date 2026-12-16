# Plan: one styled Button on every host [DESIGN-NATIVE]

Contract: [DesignNative](../specs/design/DesignNative.md). Starts after steps 1 and 2 of [design-shadcn-core](design-shadcn-core.md). Questions: [review](../reports/design-system-review.md). Index: [plans](README.md).

**Not started (16 December 2026).** The [gallery](shadcn-gallery.md) comes first. It paints on a `Scene` canvas and does not need `Styled`, so this plan waits for it.

Prove one fully styled Button on desktop, web, iOS and Android before building any other Osprey Native component. Do not start a step until the previous one passes.

## 1. Prove the stack

- [ ] Create an Osprey Native app with a button, a text field and a card, on pinned matching `osprey` and `osprey-native` releases. Check: one source tree runs on FerroUI, in a browser, in an iOS simulator and in an Android emulator.
- [ ] Decide which FerroUI host gains the styling ([Q-FERROUI-HOST](../reports/design-system-review.md#q-ferroui-host)) and how the web renderer changes land ([Q-WEB-RENDERER](../reports/design-system-review.md#q-web-renderer)). Check: both decisions are in the review before host code is written.
- [ ] Try the hardest part first: one FerroUI button whose hover, pressed and focus styles override the Fluent ones through the calls the host can make ([Q-FERROUI-STATES](../reports/design-system-review.md#q-ferroui-states)). Check: a headless golden per state. File any missing call in `wieslawsoltes/FerroUI`.

## 2. Add `Styled` to Osprey Native [DESIGN-NATIVE-STYLED] [DESIGN-NATIVE-ALPHA] [DESIGN-NATIVE-STATES]

- [ ] Write the spec change first, in [0047](../specs/applications/0047-OspreyNativeHosts.md) and [0053](../specs/applications/0053-NativeSharedViews.md), for `Styled`, theme alpha, `Anchored` and `Grid` together, so the two repositories change once. Check: `COVERAGE.md` gains the new rows.
- [ ] Theme alpha: accept `#RRGGBBAA`, blend before contrast checks, and refuse any other form out loud on every host ([Q-ALPHA-SILENT](../reports/design-system-review.md#q-alpha-silent)). Check: a malformed colour is a diagnostic on all four hosts.
- [ ] The `Styled` node in `@osprey/native`, then in the FerroUI, web, SwiftUI and Android hosts. Cover fills, overlays, gradients, borders, corners, shadows, rings and state styles. Check: malformed styles are refused on each host, and the ABI fingerprint is unchanged.
- [ ] The adapter, `src/osprey/packages/design_native`. Check: `@osprey/uitest` view-tree tests for role, label, value and messages; it names no design system.
- [ ] Goldens. Check: all Button variants, sizes and applicable states match each host's goldens, light and dark; existing Osprey Native goldens do not change.
- [ ] Measure frame size and time for a gallery of 500 styled controls before and after `Styled`. Check: the numbers are in the spec; repeated styles are shared if the cost is significant.

## 3. Prove the template on the hosts [DESIGN-SYSTEM-TEMPLATE]

- [ ] Draw the test-only Material Button and text field on all four targets. Check: no change to the adapter or hosts.
- [ ] Run it beside shadcn in one app, each in its own part of the screen. Check: each keeps its own theme. Fix the kit now if it cannot.
