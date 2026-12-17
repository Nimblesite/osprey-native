# @osprey/shadcn

[shadcn/ui](https://ui.shadcn.com) for Osprey includes typed style queries and scene components. The style API resolves parts, props, variants and sizes from the pinned `shadcn@4.24.1` release as values any renderer can use.

```osprey
import design::Colours
import design::States
import shadcn::Shadcn

el = shadcn::Button(part = shadcn::ButtonRoot, variant = shadcn::ButtonOutline, size = shadcn::ButtonSizeSm, icon = false)
match Shadcn::style (el, States::hover, design::Light, 1024)
    Success style => print "${Colours::hex style.ink} ${style.size.height}"
    Error message => print message
```

Components, parts, variants, sizes, states and appearance (`design::Light | design::Dark`) are closed types, so an invalid name fails to compile. `Shadcn::part` with `States::across` gives a host all six hover, press and focus styles at once, so it never asks the app.

## Scene components

Use `shadcn_ui::Accordions` with a `shadcn::DisclosureGroup` to measure a group, position its rows, and draw the scene primitives and accessible controls for the current frame. `shadcn::Disclosures` activates items by `DisclosureKey`, and `shadcn::DisclosureMotion` advances transitions on the host's clock. The component gallery uses this API on the FerroUI WASM canvas.

## Legible themes

A theme draws what shadcn draws, including the places where shadcn misses WCAG 2.2. `Themes::legible` takes any theme and corrects only those: focus marks reach 3:1 and words reach 4.5:1.

## Other languages

`capi/` builds `libshadcn`, a C library, from the same Osprey, and `wasm/` a standalone wasm32 module. See [the guide](https://github.com/Nimblesite/osprey-native/blob/main/docs/guides/shadcn.md).

## Tests

```sh
osprey test src/osprey/packages/shadcn/tests
make _shadcn-oracle
```

The first checks every style against what Chromium resolved for shadcn itself, in `tests/shadcn.tsv`, then runs the kit's conformance suite. The second draws every component from Osprey's styles and from shadcn's own source in the same Chromium, and compares the pictures pixel by pixel. `make _shadcn-oracle UPDATE=1` writes the measurements and the goldens.

## Origin and license

MIT; see [LICENSE](LICENSE). The class lists and tokens are shadcn's and sonner's, also MIT; see [NOTICE.md](NOTICE.md).
