# Adversarial review of the design system

Branch `design-system`, reviewed against `main` on 16 December 2026. Read-only pi agents looked for faults, one angle each. The lead, OspreyNativeClaude84, checked every finding below against the code and dropped what did not hold. "Run" means the fault was reproduced with Osprey 0.43.0; "Read" means the code was traced but not run.

Fix a finding test-first, then tick it here with the commit. If you think one is wrong, write why beside it and tell the lead on TMC.

## Open findings

### State and props

- [ ] **[REVIEW-PROPS-DUPLICATE] high, run.** A prop given twice is accepted and its styles mix. `style("button", "button", "variant=default,variant=outline", "", false, 1280)` answers a white fill (`#FFFFFF`) with near-white text (`#FAFAFA`), which nobody can read. Refuse a repeated prop by name, as repeated JSON members already are.
- [ ] **[REVIEW-STATE-PRESSED] medium, run.** `States::named "pressed"` leaves `hover` false, so `style(…, "pressed", …)` answers the resting style while the `pressed` slot of `stateStyles` answers the hovered one. Two exports disagree about one state. `states.ospml` says "a pressed part is always hovered": make `named` do that.

### Colour

- [ ] **[REVIEW-COLOUR-RANGE] medium, run.** `Colours::solid` takes any integer. `contrast (solid (400, 400, 400), solid (0, 0, 0))` is 57.3 and `contrast (solid (0, 0, 0), solid (-170, -170, -170))` is -31.3, though its doc promises 1 to 21. `hex (solid (400, -5, 0))` is `#000000`. Make an out-of-range channel impossible or an error, never another colour.

### Proofs

- [ ] **[REVIEW-PROOFS-MODEL] critical, run and read.** `DesignProofs.lean` proves a hand-written model, not `@osprey/design`. Nothing ties the two together, so the Osprey can change and every theorem still passes. They already differ:

  | Model | Shipped Osprey |
  | --- | --- |
  | Alpha is a whole number, 0 to 255 | Alpha is a float, 0 to 1 |
  | `blendOver` blends alpha | `over` keeps the lower colour's alpha: 50% white over 20% black gives 0.2 |
  | `blendChannel` adds 127 and floors | `mixed` rounds a float |
  | `radiusSm 1 = 0` | `radius * 0.6` gives 0.6 |

  Generate the Osprey from the Lean, as `markup/proofs/UiMarkupProofs.lean` does, or put contracts on the Osprey itself. Where the compiler cannot express it yet, log that in Nimblesite/osprey and remove the claim from the spec until it can.
- [ ] **[REVIEW-PROOFS-GATE] high, read.** `make design-proofs` rejects only `sorryAx`. A declared `axiom` or `native_decide` passes, and the target runs on macOS alone. Assert the axioms each theorem rests on.
- [ ] **[REVIEW-PROOFS-ORDER] medium, read.** The proofs put `invalid` after `focus-visible`. `DesignCore.md` says the opposite, and shadcn orders by Tailwind variant. Pick one order, then make the spec, code and proofs agree.
- [ ] **[REVIEW-PROOFS-HOST-TABLE] medium, run.** `host_table_exact_equivalence` assumes a pressed part is hovered, which [REVIEW-STATE-PRESSED] shows the C ABI does not ensure. Fix that first, then prove the theorem about `States::across`.
- [ ] **[REVIEW-PROOFS-CONTRAST] medium, run.** "Always between 1:1 and 21:1" is proved only for luminance already in range. [REVIEW-COLOUR-RANGE] breaks it.

### Accessibility

Upstream shadcn fails WCAG in places, so matching it exactly is not enough. Keep the Chromium comparison, and list each place the package is deliberately better than upstream.

- [ ] **[REVIEW-A11Y-FOCUS] high, run.** The focus ring is `#A1A1A1` at 50%, which is 1.54:1 on a white page. WCAG 2.2 criterion 1.4.11 needs 3:1. A focused menu item changes only its fill, `#FFFFFF` to `#F5F5F5`, which is 1.09:1. Make both reach 3:1, light and dark, and make the conformance suite measure every focused style.
- [ ] **[REVIEW-A11Y-ROLE] high, read.** `Part.role` holds drawing words such as `control` and `box`, and conformance accepts any non-empty string. A host or agent cannot tell a tab from a button. Give each part a role from a closed union.
- [ ] **[REVIEW-A11Y-LABEL] high, read.** `labelled` is set per component, so `dialog-close`, an icon-only button, needs no name. Both select scroll buttons have the same gap. Ask for the name per part, and fail a control without one.
- [ ] **[REVIEW-A11Y-CONTRAST] medium, read.** Conformance measures only the pairs its caller lists, and shadcn lists three. `Themes::from` checks that a custom theme's colours exist, not that they can be read. Derive the pairs from the resolved styles, and name the failing pair.
- [ ] **[REVIEW-A11Y-INVALID] medium, run.** An invalid input differs from a resting one only in border colour (criterion 1.4.1). Say in the component contract that an invalid control carries a message, and enforce it.
- [ ] **[REVIEW-A11Y-BADGE] low, read.** A link badge answers hover and focus, yet `badge` is declared as plain words that need no label.

### Memory

No crash, overflow or use after free was found.

- [ ] **[REVIEW-MEMORY-LEAK-TEST] medium, read.** `capi/test.c` allows 8 MB of growth over 20,000 calls, so a leak of up to 419 bytes a call passes. It loops over one export of seven, and prints "ok" where it cannot read memory use. Compare exact live object and byte counts across all seven.
- [ ] **[REVIEW-MEMORY-WASM] low, read.** Each wasm request allocates with `osp_alloc` and nothing frees it. If the compiler exports no release function, log that in Nimblesite/osprey.
- [ ] **[REVIEW-MEMORY-RADIUS] low, read.** `Themes::from` does not check the radius, so a negative one is accepted. Refuse it by name.

### Continuous integration and release

- [ ] **[REVIEW-CI-ORACLE] high, read.** No make goal or workflow runs `tests/oracle`, so nothing compares the shadcn goldens. Run it in CI.
- [ ] **[REVIEW-CI-GOLDEN-MISSING] high, read.** `wasm/golden.mjs` passes when an operating system has no committed goldens. CI runs it on Linux, which has none. A missing golden must fail.
- [ ] **[REVIEW-RELEASE-LICENCE] high, run.** Seven source files say their class lists are copied under MIT and point to `NOTICE.md`. The package has no `NOTICE.md` and no `LICENSE`, and the archive script skips a missing licence silently. Add both, and make the script fail without them.
- [ ] **[REVIEW-RELEASE-CARRY] medium, read.** `scripts/shadcn-capi.sh` builds when it cannot download the previous archive, though the steps that prepare that build were skipped. It also republishes a carried archive without checking its checksum.
- [ ] **[REVIEW-RELEASE-ARM] low, read.** The script and spec support `linux-arm64`, but no release job builds it.

### Specs

- [ ] **[REVIEW-SPEC-STALE] medium, read.** `docs/specs/design/README.md` says "Nothing here is built". `DesignCore.md` gives `style` a signature the C library does not have, and names a proof kernel where the proofs are Lean.
- [ ] **[REVIEW-SPEC-CHART] low, run.** The chart colours in `Shadcn.md` are not those of the pinned release. The code is right: its ten values match upstream's `themes.ts`. Correct the spec.
- [ ] **[REVIEW-KIT-CONFORMANCE] medium, read.** The spec says `@osprey/design` owns the conformance suite, but it sits in that package's Material test folder, where no consumer can use it. Move it into the package.
- [ ] **[REVIEW-TOKEN-MISSING] low, read.** `Cascade::token` answers a transparent colour for a token the theme lacks, so `Shadcn::part` with an incomplete `Theme` draws nothing and reports no error.

### Classes upstream may write next

- [ ] **[REVIEW-FIT-SLIDE] medium, read.** The entrance slide is one number with no direction, and the Chromium reader drops the sign with `Math.abs` to match. A popup that opens upwards slides the same way as one that opens downwards. Keep the axis and the sign in the model, the reader and the table.
- [ ] **[REVIEW-FIT-UTILITIES] low, read.** Some classes are read as something else instead of being refused: every `ease-*` becomes CSS `ease`, `grid-cols-3` becomes one 3 px column, and any unknown `data-[state=…]` means selected. Read them properly or name them as unknown.

### Test strength

Each fault below was planted in a copy of the code on 16 December 2026. No suite that uses that code went red.

- [ ] **[REVIEW-TEST-JSON] high, run.** `StyleJson` can name the wrong value: `Between` written as `"start"` passes everything. The suites look for a few substrings, and the parity check compares the encoder with itself. Decode the answers and compare whole objects with written-out expected values, including all six slots of `stateStyles`.
- [ ] **[REVIEW-TEST-BREAKPOINT] high, run.** `width >= points` changed to `>` passes everything. Test 639, 640, 767 and 768.
- [ ] **[REVIEW-TEST-RADII] medium, run.** The theme's `xl` radius multiplied by 1.5 instead of 1.4 passes the C API suite. Check all four radii for two themes.
- [ ] **[REVIEW-TEST-CONFORMANCE] high, run.** The conformance suite can drop every warning unnoticed. Six of its failure kinds have no bad example. Add one for each, and check the warnings.
- [ ] **[REVIEW-TEST-PARITY] medium, read.** `stateStyles` and `styleWith` are never compared across native, C and wasm, though the output says every answer is. Add both.
- [ ] **[REVIEW-TEST-GUIDE] low, read.** The guide example exits 0 on its error branches, and CI ignores what it prints. Fail on an error and compare the output.

### Duplication

- [ ] **[REVIEW-DUP-GOLDEN-SCRIPT] critical, read.** `wasm/golden.mjs` is a Node script that takes screenshots and writes goldens, which `AGENTS.md` bans. It draws through `wasm/gallery.html`, a second style-to-CSS renderer that ignores the platform focus ring and popup placement. The Osprey oracle already does this job. Delete the script, the page, `wasm/goldens/` and `shadcn-goldens`. This also settles [REVIEW-CI-GOLDEN-MISSING], once [REVIEW-CI-ORACLE] is done.
- [ ] **[REVIEW-DUP-MODEL] medium, read.** Three `model.ospml` files say "Generated from typeDiagram", but nothing generates or checks them. Generate them and fail when they differ.
- [ ] **[REVIEW-DUP-GUIDE] low, read.** The code in `docs/guides/shadcn.md` is a second copy that already differs from the examples CI builds.
- [ ] **[REVIEW-DUP-HELPERS] low, read.** The radius scale is written in both `utilities.ospml` and `request.ospml`, and the list-flattening helper three times. `StyleJson` exports functions nobody calls.

## Fixed

- [x] **[REVIEW-HOST-INK] high, run.** The FerroUI host drew pair values, field and picker labels and section titles in black whatever the theme, so they vanished on a dark one. They now take the theme's `text` colour.
- [x] **[REVIEW-HOST-PICKER] high, run.** When a picker gained a choice at the front, the FerroUI host selected the right one but showed the words of another. Its items are now matched by key, not position. Theme Studio found it.
- [x] **[REVIEW-CI-EXAMPLES] medium, read.** Nothing compared Orrery's goldens. `ferroui-app-self-test` now holds Orrery and Theme Studio to theirs, pixel for pixel, in the macOS job. Neither has Linux goldens yet.

## Rejected

- The correctness reviewer wanted the chart tokens changed to match the spec. The pinned release has the values the code has.
- The overfitting reviewer called the radius scale a guess. Upstream's `globals.css` at the pinned commit multiplies by 0.6, 0.8 and 1.4, as the code does.
- The same reviewer said a selected line tab gets a white fill. Run, it is transparent, as Chromium draws it.

## Reviews

| Angle | Reviewer | State |
| --- | --- | --- |
| Formal verification | OspreyNativePi4 | Checked, above |
| Accessibility | OspreyNativePi1 | Checked, above |
| Memory safety | OspreyNativePi2 | Checked, above |
| Duplication | OspreyNativePi3 | Checked, above |
| Test coverage | OspreyNativePi5 | Checked, above |
| Overfitting | OspreyNativePi6 | Checked, above |
| Security and release | OspreyNativePi7 | Checked, above |
| Correctness against the specs | OspreyNativePi8 | Checked, above |
