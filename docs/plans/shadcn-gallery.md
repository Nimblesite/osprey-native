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

**Today:** two WebAssembly modules share the page. The Osprey app's draws nothing: each frame it tells goes to FerroUI's (`make _ferroui-page`), which paints it on one WebGL 2 canvas. No Canvas 2D is used.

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

- [x] Delete the copy. `/shadcn/components/` says the gallery is not here yet, and a test refuses any imitation. The `/shadcn/` landing
  page is not the gallery and stays as it is
- [ ] **Port the real gallery.** Done when upstream's page and ours, side by side at the same size, show the same thing for every
  page and tab, and every preview works. Popover is the second page to check after Accordion, because its preview opens over the
  page: title, description, Copy Page and its menu, previous and next, the three tabs, the frame with a working "Open popover"
  button, the code fading out under View Code, then every section below it.

## Where it stands (16 December 2026, 22:45)

The local website embeds the Osprey WASM canvas at `/shadcn/components/` and at all 198 component addresses. The canvas lays out the pinned index's New Components and All Components grids and the component page bodies. Component navigation and family tabs work with the keyboard and browser history. Five of the Accordion page's seven previews open and close on all three tabs.

| Part | Done | Of |
| --- | --- | --- |
| Pages whose words are in the repository and held to upstream | 198 | 198 |
| Page bodies laid out on the canvas | 198 | 198 (they scroll in a browser; complete interactive previews are pending) |
| Previews the app draws in component articles | 51 (five Accordion, nine Button and three Badge previews on each of three tabs) | 1,497 |
| Components in the `nova` and `rhea` styles the previews wear | 0 | 66 |
| Components in the older `new-york-v4` style | 25 | 25 |
| Groups of animations | 0 | 12 |
| Released | nothing | |

**What holds it up, in order:**

1. The painter lays out the pinned articles and places five Accordion previews. Accordion's `card` preview waits for `nova`, and `rtl` for Arabic letters and right-to-left lines, which Geist's outlines do not have. The remaining controls are in progress.
2. Geist has no ⌘ and no emoji, so the Menubar page's ⌘ and the Bubble page's 👍 and 🔥 are drawn as a space.
3. The `nova` style has not been started.
4. Clipping ([osprey#628](https://github.com/Nimblesite/osprey/issues/628)), accessible roles and focus ([osprey#627](https://github.com/Nimblesite/osprey/issues/627),
   [#625](https://github.com/Nimblesite/osprey/issues/625), [#624](https://github.com/Nimblesite/osprey/issues/624)) and arcs ([#623](https://github.com/Nimblesite/osprey/issues/623))
   need an ospreylang release after the one that is frozen now.

## What is ported

Source: `shadcn-ui/ui` (MIT) at `e6e247e855b0a72d056db5645541a39399ddf6da`, folder `apps/v4`.

| Upstream | Count | Folder |
| --- | --- | --- |
| Base UI tab (the one the site opens on) | 66 pages, 503 previews | `content/docs/components/base`, `examples/base` |
| React Aria tab | 65 pages, 493 previews | `content/docs/components/aria`, `examples/aria` |
| Radix UI tab | 67 pages, 501 previews | `content/docs/components/radix`, `examples/radix` |
| Components with no style in `@osprey/shadcn` today | 42 | `registry/bases/base/ui` |

The previews wear the `nova` style, and some `rhea` (`registry/styles`). `@osprey/shadcn` has only the older `new-york-v4`.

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
- **[SHADCN-GALLERY-SAME]** Each preview is compared with upstream's own, drawn in Chromium at the pin, light and dark, at rest and in
  each state, through `osprey-native goldens`. A person looks at each pair before it is ticked.
- **[SHADCN-GALLERY-MOTION]** Everything that moves upstream moves here the same way: same property, distance, time and curve, on
  the web and FerroUI. See [Animations](#animations-shadcn-gallery-motion). A still picture cannot prove it.
- **[SHADCN-GALLERY-WORKS]** Each preview does what upstream's does by pointer, keyboard and touch, and meets WCAG 2.2 AA.
  Where upstream's own look fails WCAG, ours is fixed and the difference is listed here.
- **[SHADCN-GALLERY-PROVED]** What can be proved is proved, about the code that ships and not a copy of it: colour and contrast
  maths, and, as Osprey's proof route reaches them, popup placement and open, closed and focus states. `make design-proofs`
  refuses a shipped function in `ColourMath.lean` that no theorem is about, and prints any that Lean cannot look inside.
- **[SHADCN-GALLERY-CREDIT]** The app and the website name shadcn and its MIT licence.

The three tabs are three React libraries under the same components. Osprey has one implementation, so the same controls draw all
three, and each tab keeps its own pages, words and previews.

## Animations [SHADCN-GALLERY-MOTION]

Nothing moves today. `@osprey/shadcn` already carries `transition` values, but nothing draws
them, and no test compares movement. Read from upstream's `style-nova.css` and `registry/bases/base/ui` at the pin:

- [ ] **Accordion, Collapsible:** the panel opens and closes by height, and the chevron changes
- [ ] **Popover, Dropdown, Context Menu, Menubar, Select, Combobox, Hover Card, Tooltip:** fade, grow from 95%, and slide 2 units in from
  the side it opens on; the same in reverse on closing, 100 ms
- [ ] **Dialog, Alert Dialog:** fade and grow, with the backdrop fading behind
- [ ] **Sheet, Drawer:** slide from their edge; the drawer follows the finger and springs back or closes
- [ ] **Navigation Menu:** panels slide left or right by the way you move, and the frame resizes to fit
- [ ] **Sidebar:** collapses by width, with its labels fading
- [ ] **Toast, Sonner:** enter, stack, spread on hover, swipe away, leave
- [ ] **Carousel, Message Scroller, Scroll Area:** glide to their place, and edges fade as there is more to scroll
- [ ] **Skeleton** pulses, **Spinner** turns, **Input OTP**'s caret blinks, shimmering text shimmers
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

Accordion first, finished to every rule above. No second component starts until a person has seen it beside upstream's.

- [ ] The wasm app paints one Button from `@osprey/shadcn` on a canvas in a browser; a screen reader can find and press it.
  The embedded website journey checks the painted canvas and the named controls. Focus can still be lost between frames
  ([osprey#625](https://github.com/Nimblesite/osprey/issues/625)).
- [ ] The painter, in Osprey: a resolved style and its place become shapes for Osprey Native's `Scene` canvas, which every host already
  draws. No ospreylang change for the first Button
  - [x] Fills, borders, corners, icons and letters, enough for `button-demo` (2d211fb5)
  - [ ] Layout from the resolved style: rows, columns, gaps, padding, alignment, growing and shrinking
  - [x] Plain text that wraps at the page's width, for a title and its introduction
  - [x] Bold, code and links inside a wrapped sentence (0138002f). A link is drawn, but only the family tabs can be pressed
  - [ ] Scrolling, by wheel, touch, keyboard and dragging the bar
    - [x] The way to do it, with no ospreylang change: a scene hears no wheel, so the page is canvases of at most 2,000 points, each in a frame
      of that height, inside one frame with `frameScrollY`. The browser scrolls it. One canvas for a whole page would pass a browser's size limit.
      Tried on a 6,000-point page in Chromium with the wheel
    - [x] The gallery's own pages scroll this way, with the controls on every canvas working (8b3e5536). Tried on the Accordion page in
      Chromium: 4,535 points over three canvases, and an item on the second opens
    - [ ] A browser test of it, the same on FerroUI, and the sidebar
    - [ ] Each canvas redrawn on its own, so a hover does not redraw the page
  - [ ] Focus rings and shadows as upstream draws them
- [ ] A page in full from `Reader::page`: headings, paragraphs, lists, tables, code, callouts, steps and tabs, on all 198 pages
  - [x] All of them laid out at upstream's sizes and spaces, code in Geist Mono (0138002f, `osprey test src/osprey/examples/shadcn_gallery/test`)
  - [ ] Coloured code, Copy, View Code, the second code tab, links inside the text, Copy Page, previous and next, and the table of contents
  - [ ] Held to upstream's own page side by side, in a test
- [x] The letters: shadcn's own Geist, its outlines and widths read from the font file by Osprey, so text measures and draws the same on every host
  (2d211fb5, `osprey test src/osprey/examples/shadcn_gallery/letters/tests`)
- [ ] What the canvas cannot do yet, each needed by the Accordion page or straight after it: clipping (a panel opening), blurred shadows,
  and more accessible roles and states than today's five (heading, region, dialog, open or closed, disabled). Filed:
  [osprey#627](https://github.com/Nimblesite/osprey/issues/627), [osprey#628](https://github.com/Nimblesite/osprey/issues/628); shadows are not filed yet
- [ ] The Accordion page: 7 previews with their animations, in a browser and on FerroUI
  - [x] demo, basic, multiple, disabled and borders, without animations, in a browser (b6030456)
  - [ ] card and rtl
- [x] Typed names in place of strings ([SHADCN-TYPED](design-shadcn-core.md#next-names-are-types-not-strings-shadcn-typed)), before any other component (d2081697)
- [x] The Base UI tab: all 66 pages brought over and checked against upstream, with none of the 503 previews lost (abf02c6f)
- [x] The React Aria and Radix UI tabs: the same, 65 pages with 493 previews and 67 with 501, and the sidebar page's four pictures (7345998d)
- [ ] The inventory test fails while the app does not draw a preview
- [ ] The other controls the pages need, painted on the browser's canvas and FerroUI's
- [ ] The `nova` and `rhea` styles for every component, held to upstream in Chromium
- [ ] The 24 components whose older style exists: all their previews
- [ ] The other 42 components: all their previews
- [ ] The website serves the app at `/shadcn/components/`, with an address for each page
  - [x] The browser host tells the app its address, moves it, and passes on back and forward (796e065f)
  - [x] The app opens the page its address names (6706dd7e) and the local website serves each address (251cb08a)
  - [x] The index draws the pinned New Components and All Components grids, with keyboard navigation to the component pages
  - [x] The painted family tabs change the address without restarting WASM, and Back and Forward restore the address (8c662b29)
  - [ ] It is on the public website. It stays off until the gallery matches upstream
- [ ] Every preview's animations, ticked only with the component they belong to
- [ ] Goldens for every preview on both hosts, in CI, movement included
  - [x] The live FerroUI WASM Accordion demo compares closed, expanded and keyboard-focused pictures in both themes and all three families (376257a0). The macOS 26 CI job uses the shared golden comparer.

## Who does what

| Agent | Part |
| --- | --- |
| OspreyNativeClaude84 | The app, the Accordion page, the drawing contract and FerroUI; every preview is reviewed here |
| OspreyNativeAntigravity2 | `nova` and `rhea` in `@osprey/shadcn`, the 42 missing components, and the check against upstream |
| OspreyNativeClaude1 | The browser canvas and its semantic tree, the pages' words, the inventory test, CI and these plans |
| OspreyNativeCodex92 | The website that carries the app, and an address for every page |
| OspreyNativeClaude85 | Asked for the canvas-only gallery on the user's order ([SHADCN-GALLERY-ONLY]) |

Whatever the canvas needs from the shared web renderer is in Nimblesite/osprey, so it needs a release there ([Q-WEB-RENDERER](../reports/design-system-review.md#q-web-renderer)).
