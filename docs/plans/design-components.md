# Plan: the shadcn components on Osprey Native [SHADCN-COMPONENTS]

Contracts: [Shadcn](../specs/design/Shadcn.md), [DesignNative](../specs/design/DesignNative.md). Starts after [design-native-styled](design-native-styled.md). Questions: [review](../reports/design-system-review.md). Index: [plans](README.md).

The component gallery drives the first scene components in `@osprey/shadcn`. The [styled native node work](design-native-styled.md) carries the same component contract to individual hosts.

## Gallery migration [SHADCN-GALLERY-ONLY]

- [x] Move Accordion measurement, drawing, accessible controls, and interruptible panel motion into the package. The gallery supplies example data and the display clock. Check: an independent app opens a caller-defined Accordion from the package payload, and all 18 FerroUI WASM goldens match with zero changed pixels across Base UI, React Aria and Radix UI.
- [x] Move the shared text, layout, and scene drawing into the package. Check: the package UI suite exercises responsive layout, inline spacing and image baselines, and draws all 174 pinned Lucide and Tabler icons through the scene renderer.
- [x] Draw grouped charts in their allocated scene rectangles. Check: the package UI suite lays out one set of data at two widths and verifies its bars, axes, and hit bands.
- [x] Draw chart tooltips from the active data band as the pointer moves. The package journey moves across both bands and off the canvas in both themes. The gallery compares the bar bounds, fills, grid, axis labels, and legend positions with the pinned recordings.
- [x] Switch between plots in a package-owned chart card. The package journey checks both button totals, the selected control, and the chart data before switching, after switching, and after returning to the first chart.
- [x] Add Gregorian date arithmetic for Calendar and date pickers. Check: month navigation and grids pass leap-century and boundary cases, and Lean checks the integer model. [Osprey #660](https://github.com/Nimblesite/osprey/issues/660) tracks generating the integer functions directly from Lean.
- [x] Navigate Gregorian months and select dates in the package scene. The calendar journey changes month, keeps earlier selections and verifies that a control after the calendar keeps its number. The date-picker journey opens the popup in both forms, selects a date in the following month, closes it, and checks that reopening keeps that date. Week numbering follows the configured first weekday, including when a row crosses a year boundary.
- [x] Drive a questionnaire through the package scene. The journey presses Next without answering, reads the validation message, answers both questions, returns to a previous step, checks both preserved answers, and submits.
- [x] Select a range across two months from Calendar and Date Picker. The journeys test both endpoint orders, highlight dates inside the interval, and read the selected interval after reopening the popup. Lean proves the ordering of the civil-date keys used to sort the endpoints.
- [x] Have a date shortcut choose a date and move the package calendar to its month. Booked dates remain disabled, and the scene paints the strike using the pinned Geist font metrics.
- [x] Select the month and year through the package caption dropdowns. The date-of-birth journey opens a month dropdown inside the popover, changes month, chooses a day, checks that the popover closes, and reopens to verify the stored selection.
- [x] Select Table rows independently through package checkboxes. The gallery journey verifies a preselected row, selecting all from a partial selection, clearing all, and recomputing the payment count after a row is unchecked.
- [ ] Migrate the other gallery examples to package components. Check: every example compiles against the package and draws with FerroUI WASM. Keep each demo's keyboard, pointer and accessibility journeys green as it moves.
- [ ] Drive editable examples through typed scene text input, including masked password entry and form submission on Card. Check: browser journeys type and edit text, read ordinary values by accessible label, and verify passwords stay masked. [Osprey Native #97](https://github.com/Nimblesite/osprey-native/issues/97)
- [ ] Draw image examples through FerroUI's real scene atlas. Check: Card Image and the Empty avatar examples show their upstream image assets, and their alternative text is available to assistive technology. [Osprey Native #61](https://github.com/Nimblesite/osprey-native/issues/61)

## 1. Static and form components

- [ ] Settle the extensions the five additions do not cover ([Q-MISSING-EXTENSIONS](../reports/design-system-review.md#q-missing-extensions), [Q-STYLED-PARTS](../reports/design-system-review.md#q-styled-parts)). Check: each is a generic feature in the shared contract, named in the spec.
- [ ] Badge, Label, Separator, Card, Alert, Skeleton, Progress, Input, Textarea, Checkbox, Switch, Radio Group, Toggle, Tabs and Accordion. Check: keyboard-only use works on desktop and web, and touch and screen readers work on iOS and Android.

## 2. `Anchored`, `Grid` and what they carry [DESIGN-NATIVE-ANCHORED] [DESIGN-NATIVE-GRID]

- [ ] Add `Anchored` and `Grid` to `@osprey/native` and the four hosts. Check: `COVERAGE.md` shows both drawn on FerroUI, SwiftUI, Android and Web.
- [ ] Select, Dialog, Alert Dialog, Dropdown Menu, Context Menu, Popover, Tooltip, Toast and Table. Check: Escape or Android Back closes overlays, focus returns to the trigger, and content stays inside the window or safe area.

## Later

- Calendar, Combobox, Command, Chart, Data Table and the rest come first through the [gallery](shadcn-gallery.md), on the web and FerroUI. iOS and Android follow.
- Material's ripple is a generic contract feature that hosts add or refuse.
