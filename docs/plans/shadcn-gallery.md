# Plan: shadcn's component gallery, all of it, in Osprey [SHADCN-GALLERY]

**The only thing allowed in the gallery is the `@osprey/shadcn` library, running as Osprey compiled to wasm and painting on a canvas.
It is a direct port of [shadcn's gallery](https://ui.shadcn.com/docs/components). ❌ Anything else, even for a while.**
Spec: [SHADCN-GALLERY-ONLY](../specs/design/Shadcn.md#gallery-shadcn-gallery).
MUST BE ALMOST INDETICAL TO https://ui.shadcn.com/docs/components

Port the component gallery at [ui.shadcn.com/docs/components](https://ui.shadcn.com/docs/components) to one Osprey app,
`src/osprey/examples/shadcn_gallery`, and put it on the website at `/shadcn/components/`. This comes before every other
shadcn plan. Those plans supply parts of it: [styled controls](design-native-styled.md), [components](design-components.md)
and the [dashboard](shadcn-dashboard.md).

## 🚨 FerroUI must paint the gallery, in the browser too [SHADCN-GALLERY-FERROUI]

User order, 17 Dec 2026: the gallery exists to show FerroUI rendering in the browser. This replaces every line below that lets the web host's canvas paint it.

Two WebAssembly modules share the page. The Osprey app sends its scene and controls to the module built by `make _ferroui-page`. FerroUI paints the scene with WebGL 2 and sends events back to the app.

- [x] `libferroui_capi` builds for `wasm32-unknown-emscripten` with its `browser` feature and the areas our host calls
- [x] A page shows one shape painted by FerroUI through `ferro_view_create(id, FERRO_VIEW_BROWSER)`
- [x] `src/toolchain/hosts/ferroui` runs on it, driven by the page instead of `ferro_app_run`
- [ ] The Osprey gallery module's frames and events go through that host; the Accordion page works by pointer and keyboard, and a screen reader hears every control. Left: it must hear the page's text too
- [x] A browser test fails unless FerroUI painted the canvas
- [x] The gallery no longer loads the TypeScript painter, and its size, start-up and frame times are measured

Measured 17 Dec 2026 on the Accordion page (Chromium on the development Mac, 2400×3458 canvas, no profiler):

| What | Before | Now |
| --- | --- | --- |
| Frame while an item opens or closes | about 65 ms | 17 ms, the display's own 60 a second: none of 181 frames over 20 ms |
| Page opened to controls ready | 645–1211 ms | 569 ms |
| FerroUI's module, Brotli | 6.15 MB | 6.15 MB |

What made it fast: a scene that did not change keeps its picture; an outline is built once as a geometry, not written and read as text on
every frame; the page no longer decodes scenes that only FerroUI reads; text moves down by whole pixels; a rounded box is drawn as one.

## The bug: it was never ported [SHADCN-GALLERY-PORT]

[Issue #92](https://github.com/Nimblesite/osprey-native/issues/92). The website's components page was a hand-written HTML and CSS
copy with invented text, and no Osprey in it. It was not a gallery, and it is deleted.

- [x] Replace the HTML and CSS copy at `/shadcn/components/` with the embedded Osprey and FerroUI modules. The browser journey checks the WebAssembly responses and draw calls.
- [ ] **Port the real gallery.** Done when upstream's page and ours, side by side at the same size, show the same thing for every
  page and tab, and every preview works. Popover is the second page to check after Accordion, because its preview opens over the
  page: title, description, Copy Page and its menu, previous and next, the three tabs, the frame with a working "Open popover"
  button, the code fading out under View Code, then every section below it.

## Where it stands (18 December 2026)

The Osprey 0.44.1 build at `89ed1c3e` passed all 13 Chromium website journeys and all 13 gallery oracle tests.
The Accordion pointer and keyboard journey also passed against the existing public site. The package passed 1,321
doctests. The browser golden run passed 10 of 18 tests, including Accordion and source disclosure in both themes.
The Select, Popover and Direction goldens and both upstream comparison suites still fail. The checkpoint measured
4.4% duplication against the repository's 3.0% gate. Chromium checks Escape dismissal and trigger focus for Dropdown Menu, Dialog and Select.
Select still needs [keyboard option navigation](https://github.com/Nimblesite/osprey-native/issues/98).

The local website embeds FerroUI WASM at the index and all 198 component addresses. The Chromium suite checks the live
Accordion, Dropdown Menu, Dialog, and Select, including the selected value after the popup closes. It compares 18 exact
Accordion goldens across three families, two themes and three states, plus six Select goldens. The native app suite
checks all seven Accordion examples, the first example's animation and the frames a long article sends to the browser.

The font suite checks Arabic joining, mark placement, advances and Hebrew word order against pinned OpenType data.
Direction's Arabic form and the Accordion's collapsed and expanded source panel have light and dark browser goldens. Chromium
also checks revealing and copying the Osprey sources for Accordion and Select. Full parity requires accessible page text and comparison of
each preview and animation. [Accessible roles](https://github.com/Nimblesite/osprey/issues/627) · [Text measurement](https://github.com/Nimblesite/osprey/issues/646) ·
[Accordion focus ring](https://github.com/wieslawsoltes/FerroUI/issues/2384) · [Embedded browser focus](https://github.com/wieslawsoltes/FerroUI/pull/2386)

## What is ported

Source: `shadcn-ui/ui` (MIT) at `e6e247e855b0a72d056db5645541a39399ddf6da`, folder `apps/v4`.

| Upstream | Count | Folder |
| --- | --- | --- |
| Base UI tab (the one the site opens on) | 66 pages, 503 previews | `content/docs/components/base`, `examples/base` |
| React Aria tab | 65 pages, 493 previews | `content/docs/components/aria`, `examples/aria` |
| Radix UI tab | 67 pages, 501 previews | `content/docs/components/radix`, `examples/radix` |
| Components with no style in `@osprey/shadcn` today | 42 | `registry/bases/base/ui` |

The preview renderer uses the package's typed Nova and Rhea style tables. The older C ABI catalogue uses New York v4.

The pinned pages name 507 distinct previews. There are 498 authored fixtures, of which 411 appear in the shown registry.
Nine previews still need fixtures: `calendar-hijri`, `calendar-time`, `date-picker-input`, `date-picker-natural-language`,
`date-picker-time`, `questionnaire-animated`, `questionnaire-freeform`, `questionnaire-resume` and `questionnaire-shortcuts`.

The Osprey content bundle preserves the pinned MDX and sidebar order for all 198 component pages. After updating the pin
with `make _shadcn-gallery-content UPDATE=1`, regenerate the embedded sources from the repository root with
`UPDATE_EMBEDDED=1 osprey test src/osprey/examples/shadcn_gallery/content/tests --filter "the generated Osprey bundle is current"`.
Run `make _shadcn-gallery-content` again to check each compiled page against its source and round-trip every component path.

## Rules

- **[SHADCN-GALLERY-WHOLE]** Every page, section, preview and word. ❌ invented text, merged samples, "representative" subsets.
  A test lists upstream's pages and previews at the pin, and fails while one is missing here.
- **[SHADCN-GALLERY-OSPREY]** One Osprey program paints the page, the previews and the controls with `@osprey/shadcn`: as wasm on one
  canvas in a browser, and on FerroUI's canvas in a desktop window. ❌ a copy in HTML, CSS, JavaScript or pictures. Beside the canvas
  are only the invisible semantic tree and the invisible field that takes typing.
- **[SHADCN-GALLERY-PAGE]** A page has what upstream's has: the sidebar with every component, title, description, Copy Page, previous
  and next, the Base UI, React Aria and Radix UI tabs, each preview in its frame with View Code, Installation, Usage, Composition, each example's section and the API reference.
  Each page has its own address.
- **[SHADCN-GALLERY-CODE]** View Code shows the Osprey source that draws that preview, read from the file that is compiled.
  Installation and Usage say how to do it in Osprey.
- **[SHADCN-GALLERY-COPY-PAGE]** Copy Page writes the current article's pinned source to the clipboard. On the index it expands both
  component lists, as upstream does. The canvas shows a check once the host confirms the write.
- **[SHADCN-PORT-PROGRESS]** The website's meter and the Components index say how far the port has come, from the same counts: each
  of upstream's previews the gallery shows, and those whose picture matches upstream's. Every component the index lists that upstream
  previews has a chip under its name: Finished (every preview live and matching), Working (every preview live), Partly working N/M
  (N of M live) or Not started (none live). Its link's accessible name says the same in words. The examples suite regenerates the
  counts (`examples_ported.ospml`) and fails while the committed file differs.
- **[SHADCN-GALLERY-SAME]** Each preview is compared with upstream's own, drawn in Chromium at the pin, light and dark, at rest and in
  each state, through `osprey-native goldens`. A person looks at each pair before it is ticked.
- **[SHADCN-GALLERY-MOTION]** Everything that moves upstream moves here the same way: same property, distance, time and curve, on
  the web and FerroUI. See [Animations](#animations-shadcn-gallery-motion). A still picture cannot prove it.
- **[SHADCN-GALLERY-WORKS]** Each preview does what upstream's does by pointer, keyboard and touch, and meets WCAG 2.2 AA.
  Where upstream's own look fails WCAG, ours is fixed and the difference is listed here.
  The English and Arabic payment table checkboxes name their own email address so assistive technology can distinguish rows.
- **[SHADCN-GALLERY-PROVED]** `ShippedProofs.lean` and `TilingProofs.lean` are about the code that ships, not a copy of it: colour,
  contrast and page-tile maths, and, as Osprey's proof route reaches them, popup placement and open, closed and focus states. `make design-proofs`
  refuses a shipped function in `ColourMath.lean` that no theorem is about, and prints any that Lean cannot look inside.
- **[SHADCN-GALLERY-CREDIT]** The app and the website name shadcn and its MIT licence.

The three tabs are three React libraries under the same components. Osprey has one implementation, so the same controls draw all
three, and each tab keeps its own pages, words and previews.

## Animations [SHADCN-GALLERY-MOTION]

The Accordion's first example, the spinners and the skeletons move. `@osprey/shadcn` carries the other `transition` values, but nothing
draws them, and no test compares movement with upstream's. Read from upstream's `style-nova.css` and `registry/bases/base/ui` at the pin:

- [ ] **Accordion, Collapsible:** the panel opens and closes by height, and the chevron changes
- [ ] **Popover, Dropdown, Context Menu, Menubar, Select, Combobox, Hover Card, Tooltip:** fade, grow from 95%, and slide 2 units in from
  the side it opens on; the same in reverse on closing, 100 ms
- [ ] **Dialog, Alert Dialog:** fade and grow, with the backdrop fading behind
- [ ] **Sheet, Drawer:** slide from their edge; the drawer follows the finger and springs back or closes
- [ ] **Navigation Menu:** panels slide left or right by the way you move, and the frame resizes to fit
- [ ] **Sidebar:** collapses by width, with its labels fading
- [ ] **Toast, Sonner:** enter, stack, spread on hover, swipe away, leave
- [ ] **Carousel, Message Scroller, Scroll Area:** glide to their place, and edges fade as there is more to scroll
- [x] **Skeleton** pulses and **Spinner** turns, and both rest when the person asks for less motion
- [ ] **Input OTP**'s caret blinks, shimmering text shimmers
- [ ] **Switch, Tabs, Progress, Slider, Checkbox:** the thumb, marker and bar move to their new place
- [ ] **Button, Badge, Input, Textarea, Toggle, Table rows, links and the rest:** colour and focus ring changes fade
- [ ] **Chart:** lines, bars and slices draw themselves in

How it is built and held:

- [ ] `@osprey/design` describes every one of these movements as data, so each host draws the same thing. The GPU does the moving
- [ ] Closing plays in full: the overlay stays until it has left, yet focus returns at once and the part takes no more input
- [ ] Interrupting works: reopening halfway carries on from where it is, with no jump
- [ ] Reduced motion: when the person's system asks for it, nothing slides, grows or pulses, and everything still works (WCAG 2.3.3)
- [ ] The test stops the clock at 0, 25, 50, 75 and 100% of each movement, here and in upstream's own page, and compares the two
  through `osprey-native goldens`, on the web and FerroUI. It fails when upstream moves and ours does not
- [ ] No dropped frames at 120 Hz on FerroUI and in the browser, measured and kept in the test
- [ ] Proved where it can be: each movement starts and ends exactly on its resting states and never leaves the range between them,
  apart from springs

## Order

Done:

- [x] The letters: shadcn's own Geist, its outlines and widths read from the font file by Osprey, Arabic and Hebrew shaping, and keyboard signs
  from Inter (`osprey test src/osprey/examples/shadcn_gallery/letters/tests`)
- [x] All 198 pages laid out at upstream's sizes and spaces: headings, paragraphs, lists, tables, code, callouts, steps and tabs
- [x] The three tabs brought over and checked against upstream: 66 pages with 503 previews, 65 with 493, 67 with 501
- [x] Upstream's own examples, opened in Chromium at the pin, are kept as element trees with their `nova` and `rhea` classes. They are a
  test oracle only (`examples/recording`, `osprey test src/osprey/examples/shadcn_gallery/examples/recording/tests`); the gallery never draws them
- [x] Record the pinned upstream previews in Chromium, with 491 light and 491 dark captures. The FerroUI WASM browser suite compares the canvas with them.
- [ ] Every example is written with `@osprey/shadcn` components in `examples/src`. The gallery shows only those that stand, read, look and react
  as upstream's (`osprey test src/osprey/examples/shadcn_gallery/examples/tests`, which writes the shown list); the rest say Coming Soon
  - [x] Move wrapping and disclosure state from the four CodeBlock examples into the package. Exercise both initial wrapping states and both disclosure heights in the gallery oracle suite.
  - [x] Build the custom InputGroup textarea, nested Popover trigger and favorite toggle through package entry points. Pin the icon controls' names and interactions, including Combobox chip removal.
  - [x] Build the autocomplete Select trigger, list and panel in the package. Choosing a country closes the panel and the chosen value reopens it.
  - [x] Move row selection and the payment count into the package for the Checkbox Table and both Data Table examples. The scene journey selects separate rows, selects all from a partial selection and clears all.
  - [x] Move the interactive Chart Demo card, its totals and its plot switcher into the package. The demo supplies the traffic data and labels.
  - [x] Move the Trace example's external Show and Hide control into the package. The oracle checks the same control and output against the pinned upstream example.
  - [x] Move the scripted Trace conversations into the package. Both examples replace Send message with the caller's question and answer, and the Trace family passes the pinned interaction oracle.
  - [x] Move the font-weight selector into the package with four typed choices. The journey checks the displayed utility class after choosing each weight and clearing the current choice.
  - [x] Move the Card spacing selector into the package with typed padding choices. The journey checks all four padding values and the default padding after clearing.
  - [x] Move the sort heading, row presentation and sort state from the payment tables into the package. The journey checks both row orders and verifies that selected rows survive reordering.
  - [x] Move the shared Questionnaire controls, step presentation, choice binding, segmented progress and summaries into the package. All ten authored Questionnaire fixtures use package builders.
  - [x] Move OTP slot groups, separators and labelled field assembly into the package. The nine fixtures use package builders, and the paint journey checks rounded ends with unequal border widths.
  - [x] Move plain-text Accordion item construction into the package. All seven Accordion fixtures use typed package builders for their questions and answers.
  - [x] Move shared Select picker, text option and labelled group construction into the package. Select and NativeSelect fixtures supply typed options in place of positional string rows.
  - [x] Move the shared Combobox option, empty list, labelled group and popup construction into the package. The gallery supplies framework, country and timezone fixture data.
  - [x] Move shared Toggle Group text items, physical-side controls and formatting presets into the package. Use a typed decoration choice for the formatting examples.
  - [x] Move shared Badge variants, Tabs text triggers, and Toast and Sonner trigger assembly into the package. Tab fixtures supply each trigger’s value and label directly.
  - [x] Move shared Resizable, Separator, Label, Skeleton, Aspect Ratio, Avatar, Empty, Button, icon, and Marker assembly into the package. Example assets and text stay in the fixtures.
  - [x] Move Attachment photo cards and remove actions into the package. The fixtures supply typed photo data.
  - [x] Use the shared modal root, trigger, heading, and footer for Dialog, Alert Dialog, Sheet, and Drawer. The package selects slots and state by modal kind.
- [x] 66 component journeys press, open, choose and close them (`journeys`)
- [x] A page scrolls as a stack of 1,000-point canvases, and only those near the screen are drawn. The sums are `src/Tiling.lean`, the shipped source, with a fact proved about each of its 8 functions in `TilingProofs.lean`; full coverage of the page with no gap or overlap is tested, not proved
- [x] The website serves the app at `/shadcn/components/`, with an address for each page, the index grids, and Back and Forward
- [x] View Code, Copy, the family tabs, previous and next
- [x] View Code highlights the running example's Osprey source. The light and dark source disclosure goldens cover both states.
- [x] Shown previews with known visual differences display an Unfinished badge.
- [x] Copy Page on the Components index and component articles at 640 points and wider, with browser pointer and keyboard journeys
- [x] Copy Page goldens on the Base UI Popover header before and after a successful copy, light and dark
- [x] Base UI Popover goldens before opening, after keyboard activation and after pointer dismissal, light and dark
- [x] Goldens in CI on macOS 26, light and dark: the Accordion in all three families, Select, Direction and the source panel
- [x] A moving preview asks for frames only while it is near the screen

Left:

- [ ] Photographs: a scene names no picture file yet, so each is a grey box ([#61](https://github.com/Nimblesite/osprey-native/issues/61))
- [ ] Typing in a preview's fields
- [ ] The page's words for a screen reader, and more roles and states ([osprey#627](https://github.com/Nimblesite/osprey/issues/627))
- [ ] Clipping to a rounded or scrolled part ([osprey#628](https://github.com/Nimblesite/osprey/issues/628)), so a long list inside a preview scrolls
- [ ] The page keeps its place when a preview is clicked ([FerroUI#2386](https://github.com/wieslawsoltes/FerroUI/pull/2386))
- [ ] Links inside the text, the Copy Page menu and the table of contents
- [ ] The opening and closing movements [above](#animations-shadcn-gallery-motion)
- [ ] Match the upstream preview goldens with zero changed pixels in both themes. Add desktop goldens and captures at each movement checkpoint.
- [ ] The capture of upstream's examples as an Osprey test in this repository
- [x] Nova and Rhea style tables ship in the package source and cover 386 typed slots.

## Who does what

| Agent | Part |
| --- | --- |
| OspreyNativeClaude84 | The app, the Accordion page, the drawing contract and FerroUI; every preview is reviewed here |
| OspreyNativeAntigravity2 | `nova` and `rhea` in `@osprey/shadcn`, the 42 missing components, and the check against upstream |
| OspreyNativeClaude1 | The browser canvas and its semantic tree, the pages' words, the inventory test, CI and these plans |
| OspreyNativeCodex92 | The website that carries the app, and an address for every page |
| OspreyNativeClaude85 | Asked for the canvas-only gallery on the user's order ([SHADCN-GALLERY-ONLY]) |

Whatever the canvas needs from the shared web renderer is in Nimblesite/osprey, so it needs a release there ([Q-WEB-RENDERER](../reports/design-system-review.md#q-web-renderer)).
