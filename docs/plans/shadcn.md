# Plan: shadcn's packages and gallery [SHADCN-GALLERY] [SHADCN-GALLERY-PORT] [SHADCN-PACKAGE]

Contract: [Shadcn](../specs/design/Shadcn.md), with the gallery's rules, and [DesignCore](../specs/design/DesignCore.md). Index: [plans](README.md).

Port [ui.shadcn.com/docs/components](https://ui.shadcn.com/docs/components) whole to one Osprey app, `src/osprey/examples/shadcn_gallery`, painted by FerroUI in a browser and a window ([#92](https://github.com/Nimblesite/osprey-native/issues/92)). 411 of 507 previews were live and 156 matched upstream in 0.13.1. This comes before [the other design work](design-native.md).

## 1. Publish the packages [DESIGN-CORE] [DESIGN-CORE-CABI]

- [ ] Publish `design` and `shadcn` through `.github/workflows/registry-release.yml`. The registry projects and their grants are the user's to create ([NATIVE-DISTRIBUTION]). Check: both packages install from the registry into a new Osprey project. The workflow lists both packages, and a fresh project's `osprey-pkg add` returned `listing.unknown-package` for both on 18 December 2026.
- [ ] Build the C library on each platform that can build it: macOS, iOS and the iOS Simulator, Android ARM64 and x64, Linux x64 and ARM64, Windows x64. Check: the C test program passes on each; the header is held identical across all targets (`libshadcn.h`). **Missing:** it passes on macOS and Linux x64. It has never passed on Windows, has not run on Linux ARM64, and on iOS and Android only the header is compared; the test program does not run there.
- [ ] Register each new folder in `paths` and give each package its threshold in `scripts/coverage-thresholds.json`; add its suite to `scripts/make/osprey-native.mk` and CI. Check: `make ci` is green with each project at 95% or more. **Missing:** registered and measured, but no CI run has passed. The first to finish (49778901437) failed two jobs: the Windows header and the toast's timings. Both are fixed in 8d9a8c93, which CI has not run yet.
- [ ] Prove state layering ([REVIEW-PROOFS-STATES]). Nothing proves `states.ospml` today: `osprey math` compiles only `Float` and `Bool`.

## 2. Every preview

- [ ] Every example is written with `@osprey/shadcn` components in `examples/src`; the rest say Coming Soon. Nine have no fixture: `calendar-hijri`, `calendar-time`, `date-picker-input`, `date-picker-natural-language`, `date-picker-time`, `questionnaire-animated`, `questionnaire-freeform`, `questionnaire-resume` and `questionnaire-shortcuts`
- [ ] Every page shows what upstream's shows, side by side at the same size. Check Popover next: its preview opens over the page
- [ ] Every preview matches upstream's golden with zero changed pixels in both themes, in a browser and on the desktop, and at each movement checkpoint
- [ ] Photographs come from the scene's atlas with alternative text ([#61](https://github.com/Nimblesite/osprey-native/issues/61)). Check: Card Image and the Empty avatars
- [ ] Editable previews: password entry stays masked and Card submits its form. Check: browser journeys read each value by its accessible label
- [ ] A screen reader hears the page's text, roles and states ([osprey#627](https://github.com/Nimblesite/osprey/issues/627))
- [ ] Clip to a rounded or scrolled part, so a long list inside a preview scrolls ([osprey#628](https://github.com/Nimblesite/osprey/issues/628))
- [ ] The page keeps its place when a preview is clicked. FerroUI fixed this and Osprey 0.52.1 carries it: test it, then close [osprey#695](https://github.com/Nimblesite/osprey/issues/695)
- [ ] Links inside the text, the Copy Page menu and the table of contents
- [ ] The capture of upstream's examples is an Osprey test in this repository

## 3. Everything that moves [SHADCN-GALLERY-MOTION]

Values come from upstream's `style-nova.css` and `registry/bases/base/ui` at the pin. Only the Accordion's first example, Skeleton and Spinner move today.

- [ ] Overlays. Popover, menus, Select, Combobox, Hover Card and Tooltip fade, grow from 95% and slide 2 units from the side they open on, reversed on closing, 100 ms. Dialogs fade and grow as the backdrop fades
- [ ] Panels. Accordion and Collapsible open by height. Sheet and Drawer slide from their edge; the drawer follows the finger. Navigation Menu slides the way you move. Sidebar collapses by width
- [ ] Toasts enter, stack, spread on hover and swipe away. Carousel, Message Scroller and Scroll Area glide, and their edges fade
- [ ] Parts. Switch, Tabs, Progress, Slider and Checkbox move to their new place, colours and focus rings fade, the OTP caret blinks, text shimmers and charts draw themselves in
- [ ] `@osprey/design` describes every movement as data, so each host draws the same thing and the GPU does the moving
- [ ] Interrupting carries on from where it is. An overlay stays until it has left, but focus returns at once and it takes no more input
- [ ] Reduced motion: nothing slides, grows or pulses, and everything still works (WCAG 2.3.3)
- [ ] The test stops the clock at 0, 25, 50, 75 and 100% here and on upstream's page and compares them through `osprey-native goldens`, and measures no dropped frames at 120 Hz
- [ ] Proved where it can be: each movement starts and ends on its resting states and never leaves the range between them, springs apart
