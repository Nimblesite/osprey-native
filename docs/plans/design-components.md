# Plan: the shadcn components on Osprey Native [SHADCN-COMPONENTS]

Contracts: [Shadcn](../specs/design/Shadcn.md), [DesignNative](../specs/design/DesignNative.md). Starts after [design-native-styled](design-native-styled.md). Questions: [review](../reports/design-system-review.md). Index: [plans](README.md).

**Not started (16 December 2026).** It waits for [design-native-styled](design-native-styled.md), which waits for the [gallery](shadcn-gallery.md).

The styles already exist in `@osprey/shadcn`; this plan draws them and makes them work.

## 1. Static and form components

- [ ] Settle the extensions the five additions do not cover ([Q-MISSING-EXTENSIONS](../reports/design-system-review.md#q-missing-extensions), [Q-STYLED-PARTS](../reports/design-system-review.md#q-styled-parts)). Check: each is a generic feature in the shared contract, named in the spec.
- [ ] Badge, Label, Separator, Card, Alert, Skeleton, Progress, Input, Textarea, Checkbox, Switch, Radio Group, Toggle, Tabs and Accordion. Check: keyboard-only use works on desktop and web, and touch and screen readers work on iOS and Android.

## 2. `Anchored`, `Grid` and what they carry [DESIGN-NATIVE-ANCHORED] [DESIGN-NATIVE-GRID]

- [ ] Add `Anchored` and `Grid` to `@osprey/native` and the four hosts. Check: `COVERAGE.md` shows both drawn on FerroUI, SwiftUI, Android and Web.
- [ ] Select, Dialog, Alert Dialog, Dropdown Menu, Context Menu, Popover, Tooltip, Toast and Table. Check: Escape or Android Back closes overlays, focus returns to the trigger, and content stays inside the window or safe area.

## Later

- Calendar, Combobox, Command, Chart, Data Table and the rest come first through the [gallery](shadcn-gallery.md), on the web and FerroUI. iOS and Android follow.
- Material's ripple is a generic contract feature that hosts add or refuse.
