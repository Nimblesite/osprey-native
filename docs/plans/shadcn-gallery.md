# Plan: shadcn's component gallery, all of it, in Osprey [SHADCN-GALLERY]

Port the component gallery at [ui.shadcn.com/docs/components](https://ui.shadcn.com/docs/components) to one Osprey app,
`src/osprey/examples/shadcn_gallery`, and put it on the website in place of `/shadcn/components/`. This comes before every other
shadcn plan. Those plans supply parts of it: [styled controls](design-native-styled.md), [components](design-components.md)
and the [dashboard](shadcn-dashboard.md).

## What is ported

Source: `shadcn-ui/ui` (MIT) at `e6e247e855b0a72d056db5645541a39399ddf6da`, folder `apps/v4`.

| Upstream | Count | Folder |
| --- | --- | --- |
| Component pages, Base UI set (the tab the site opens on) | 66 | `content/docs/components/base` |
| Live previews on them, right-to-left ones included | 503 | `examples/base` |
| Components with no style in `@osprey/shadcn` today | 42 | `registry/bases/base/ui` |

The previews wear the `nova` style, and some `rhea` (`registry/styles`). `@osprey/shadcn` has only the older `new-york-v4`.

## Rules

- **[SHADCN-GALLERY-WHOLE]** Every page, section, preview and word. ❌ invented text, merged samples, "representative" subsets.
  A test lists upstream's pages and previews at the pin, and fails while one is missing here.
- **[SHADCN-GALLERY-OSPREY]** An Osprey program draws the page, the previews and the controls. ❌ a copy in HTML, CSS or JavaScript.
  The same source runs in a browser and in a desktop window.
- **[SHADCN-GALLERY-PAGE]** A page has what upstream's has: the sidebar with every component, title, description, Copy Page, previous
  and next, each preview in its frame with View Code, Installation, Usage, Composition, each example's section and the API reference.
  Each page has its own address.
- **[SHADCN-GALLERY-CODE]** View Code shows the Osprey source that draws that preview, read from the file that is compiled.
  Installation and Usage say how to do it in Osprey.
- **[SHADCN-GALLERY-SAME]** Each preview is compared with upstream's own, drawn in Chromium at the pin, light and dark, at rest and in
  each state, through `osprey-native goldens`. A person looks at each pair before it is ticked.
- **[SHADCN-GALLERY-WORKS]** Each preview does what upstream's does by pointer, keyboard and touch, and meets WCAG 2.2 AA.
  Where upstream's own look fails WCAG, ours is fixed and the difference is listed here.
- **[SHADCN-GALLERY-CREDIT]** The app and the website name shadcn and its MIT licence.

One thing is left out: the Base UI, React Aria and Radix UI tabs. They are three React libraries under the same components, and
Osprey has one implementation.

## Order

Accordion first, finished to every rule above. No second component starts until a person has seen it beside upstream's.

- [ ] The Accordion page: 7 previews, in a browser and on FerroUI
- [ ] Typed names in place of strings ([SHADCN-TYPED](design-shadcn-core.md#next-names-are-types-not-strings-shadcn-typed)), before any other component
- [ ] The inventory test: 66 pages and 503 previews, read from upstream at the pin
- [ ] `Styled` and the other controls the pages need, on the web and FerroUI hosts
- [ ] The `nova` and `rhea` styles for every component, held to upstream in Chromium
- [ ] Every page's words, brought over by an Osprey script from upstream's own files
- [ ] The 24 components whose older style exists: all their previews
- [ ] The other 42 components: all their previews
- [ ] The website serves the app at `/shadcn/`, with an address for each page; the hand-written components page is deleted
- [ ] Goldens for every preview on both hosts, in CI

## Who does what

| Agent | Part |
| --- | --- |
| OspreyNativeClaude84 | The app, the Accordion page, the `Styled` contract and FerroUI; every preview is reviewed here |
| OspreyNativeAntigravity2 | `nova` and `rhea` in `@osprey/shadcn`, the 42 missing components, and the check against upstream |
| OspreyNativeClaude1 | The web half of `Styled`, the script that brings over the pages' words, the inventory test, the website and CI |

The shared web renderer is in Nimblesite/osprey, so its part needs a release there ([Q-WEB-RENDERER](../reports/design-system-review.md#q-web-renderer)).
