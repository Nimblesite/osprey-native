# Plan: design systems on every host [DESIGN-NATIVE] [SHADCN-COMPONENTS]

Contract: [DesignNative](../specs/design/DesignNative.md), [design systems](../specs/design/README.md). Questions: [review](../reports/design-system-review.md). Index: [plans](README.md).

After [the gallery](shadcn.md). Prove one styled Button on FerroUI, web, iOS and Android before any other component. Do not start a step until the one before it passes.

## 1. Prove the stack

- [ ] Create an Osprey Native app with a button, a text field and a card, on pinned matching `osprey` and `osprey-native` releases. Check: one source tree runs on FerroUI, in a browser, in an iOS simulator and in an Android emulator.
- [ ] Decide which FerroUI host gains the styling ([Q-FERROUI-HOST](../reports/design-system-review.md#q-ferroui-host)) and how the web renderer changes land ([Q-WEB-RENDERER](../reports/design-system-review.md#q-web-renderer)). Check: both decisions are in the review before host code is written.
- [ ] Try the hardest part first: one FerroUI button whose hover, pressed and focus styles override the Fluent ones through the calls the host can make ([Q-FERROUI-STATES](../reports/design-system-review.md#q-ferroui-states)). Check: a headless golden per state. File any missing call in `wieslawsoltes/FerroUI`.

## 2. `Styled` [DESIGN-NATIVE-STYLED] [DESIGN-NATIVE-ALPHA] [DESIGN-NATIVE-STATES]

- [ ] Write the spec change first, in [0047](../specs/applications/0047-OspreyNativeHosts.md) and [0053](../specs/applications/0053-NativeSharedViews.md), for `Styled`, theme alpha, `Anchored` and `Grid` together, so the two repositories change once. Check: `COVERAGE.md` gains the new rows.
- [ ] Theme alpha: accept `#RRGGBBAA`, blend before contrast checks, and refuse any other form out loud on every host ([Q-ALPHA-SILENT](../reports/design-system-review.md#q-alpha-silent)). Check: a malformed colour is a diagnostic on all four hosts.
- [ ] The `Styled` node in `@osprey/native`, then in the FerroUI, web, SwiftUI and Android hosts. Cover fills, overlays, gradients, borders, corners, shadows, rings and state styles. Check: malformed styles are refused on each host, and the ABI fingerprint is unchanged.
- [ ] The adapter, `src/osprey/packages/design_native`. Check: `@osprey/uitest` view-tree tests for role, label, value and messages; it names no design system.
- [ ] Goldens. Check: all Button variants, sizes and applicable states match each host's goldens, light and dark; existing Osprey Native goldens do not change.
- [ ] Measure frame size and time for a gallery of 500 styled controls before and after `Styled`. Check: the numbers are in the spec; repeated styles are shared if the cost is significant.

## 3. Not shaped like shadcn [DESIGN-SYSTEM-TEMPLATE]

- [ ] Draw the test-only Material Button and text field on all four targets. Check: no change to the adapter or hosts.
- [ ] Run it beside shadcn in one app, each in its own part of the screen. Check: each keeps its own theme. Fix the kit now if it cannot.

## 4. The components [DESIGN-NATIVE-ANCHORED] [DESIGN-NATIVE-GRID]

- [ ] Settle the extensions the five additions do not cover ([Q-MISSING-EXTENSIONS](../reports/design-system-review.md#q-missing-extensions), [Q-STYLED-PARTS](../reports/design-system-review.md#q-styled-parts)). Check: each is a generic feature in the shared contract, named in the spec.
- [ ] Badge, Label, Separator, Card, Alert, Skeleton, Progress, Input, Textarea, Checkbox, Switch, Radio Group, Toggle, Tabs and Accordion. Check: keyboard-only use works on desktop and web, and touch and screen readers work on iOS and Android.
- [ ] Add `Anchored` and `Grid` to `@osprey/native` and the four hosts. Check: `COVERAGE.md` shows both drawn on FerroUI, SwiftUI, Android and Web.
- [ ] Select, Dialog, Alert Dialog, Dropdown Menu, Context Menu, Popover, Tooltip, Toast and Table. Check: Escape or Android Back closes overlays, focus returns to the trigger, and content stays inside the window or safe area.

## 5. The dashboard [SHADCN-DASHBOARD]

shadcn's `dashboard-01` in `src/osprey/examples/shadcn_dashboard`, from one source tree, as a window and a page. Its words and data are upstream's, its styles come only from `@osprey/shadcn`, and it meets WCAG 2.2 AA.

- [ ] Add the styles it needs: sidebar, chart, drawer, avatar, toggle group
- [ ] Data, sorting, filtering, paging and selection, tested with no host
- [ ] Draw the sidebar, header, cards, chart and table. Pointer, keyboard and labels reach every control
- [ ] The same journey and goldens (light, dark, sidebar closed, filtered, narrow) pass on FerroUI and in a browser, in CI, and the website shows it

## 6. Release [DESIGN-SYSTEM-TEMPLATE-START] [DESIGN-NATIVE-WEB-ACCEPT] [DESIGN-NATIVE-MOBILE-ACCEPT]

- [ ] Build the gallery from one source tree. Check: every item of [DESIGN-NATIVE-WEB-ACCEPT] and [DESIGN-NATIVE-MOBILE-ACCEPT] passes; the physical-device check needs the user's devices and signing identity.
- [ ] Wire the gallery into CI within the budget decided in [Q-CI-COST](../reports/design-system-review.md#q-ci-cost). Check: CI builds, serves and tests the web gallery, and runs the phone goldens.
- [ ] Publish `@osprey/design-native`, then release the kit, adapter and shadcn packages together. Check: a new Osprey Native app adds the dependency and runs on desktop, web, iOS and Android.
- [ ] Ship the starter package, `templates/design-system`. Check: a fresh copy compiles and runs the conformance suite.
- [ ] Write a short guide to making a design system. Check: following it from an empty folder gives a passing conformance run.
