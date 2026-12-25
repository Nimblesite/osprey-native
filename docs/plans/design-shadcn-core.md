# Plan: the shadcn Osprey package and C ABI, first [DESIGN-CORE] [SHADCN-PACKAGE] [DESIGN-CORE-CABI]

Contracts: [DesignCore](../specs/design/DesignCore.md), [Shadcn](../specs/design/Shadcn.md), [design systems](../specs/design/README.md). Questions: [review](../reports/design-system-review.md). Index: [plans](README.md).

This is the first deliverable: `@osprey/design` and `@osprey/shadcn` as Osprey packages, and a C library any program can link. It needs no host change, no ospreylang release and no Osprey Native node. Button goes through every output first; the other components follow.

## Where it stands

All 25 components resolve to upstream's styles, the same in Osprey, C and wasm32, and 52 of 52 picture tests match shadcn's own drawing. The [v0.11.0 release](https://github.com/Nimblesite/osprey-native/releases/tag/v0.11.0) carries the C ABI archives. Both Osprey packages still need registry publication.

## Next: names are types, not strings [SHADCN-TYPED]

**A string standing in for an enum is illegal.** `Shadcn::style ("button", "button", "variant=outline", "focus-visible", true, 1280)` is a placeholder: a typo compiles and fails when it runs, which breaks [DESIGN-CORE-COMPONENTS](../specs/design/DesignCore.md#component-contract-design-core-components). The unions in `props.ospml` do not fix it, because `Prop::of` turns them back into text. The target, with the final spelling set by the first item:

```text
Shadcn::style (Button(part = Root, variant = Outline, size = Default, icon = false), focusVisible, Dark, 1280)
```

All six items below are implemented and verified across native, C ABI, wasm32, the guide, Theme Studio, the gallery and the website.

- [x] Write the typed contract into the two specs first: one closed union of components, each case holding only its own parts and props; the existing `State` record for states; `Light | Dark` for the theme. Check: Button compiles in this shape on the pinned compiler (`osprey 0.43.1`); flat-namespace constructor scoping, cross-namespace constructor imports and call-expression record update filed in [Nimblesite/osprey#626](https://github.com/Nimblesite/osprey/issues/626).
- [x] Generate those types and their upstream spellings from the pinned shadcn source, through typeDiagram, in place of the handwritten `props.ospml`. Check: `SyncGen::verify ()` regenerates `parts.td`, `catalog.td` and all spelling/parser files from `shadcn@4.24.1` (`a3ba5d44947e53034ac124f728e20b3b5b20e53f`) with zero diff and `design-models` matches `typediagram-core@0.14.0` byte-for-byte; no component, part, prop or value name is typed by hand anywhere else.
- [x] Move `Shadcn::style` and `Shadcn::part` to the typed contract and delete the string forms, `Prop::of` and `groupFor`'s string match in the same commit. Check: an unknown variant, a part of another component, a size on a component without sizes and the removed string call each fail to compile in `tests/main.ospml`; all 4,010 styles in `tests/shadcn.tsv` are unchanged.
- [x] Type the inside too: sheets, `Choice`, `PropValue`, `Component.states` and colour tokens match on unions, not on text such as `"variant=outline"`. The kit stays free of shadcn's names. Check: the only strings left to parse are upstream's Tailwind classes and CSS colours, each read once into a type.
- [x] Keep strings only where C, JSON and wasm need them: `capi` reads each name once into its type, and refuses an unknown one. Check: all 37,584 C, node-wasi wasm32, browser-shim wasm32 and native parity requests are byte-identical (with 20,000-call zero-leak ARC check), and `States::named` has no caller outside that edge.
- [x] Move the guide, its example, the README and the doc examples to typed calls. Check: no Osprey example (`shadcn_guide`, `theme_studio`, `shadcn_gallery`, `README.md`, `docs/guides/shadcn.md`, `/shadcn/`, doctests) passes a component, part, prop or state as a string.

## 1. One Button through the C ABI [DESIGN-CORE-CABI]

- [x] Prove the route. Check: a two-function Osprey project built with osprey 0.43.0 `--target=macos` links into a C program, which prints a JSON string and an integer (trial, 16 December 2026).
- [x] Answer the questions that shape the types: [Q-STATE-COMBINATIONS](../reports/design-system-review.md#q-state-combinations), [Q-INVALID-FOCUS](../reports/design-system-review.md#q-invalid-focus), [Q-TREE-TYPE](../reports/design-system-review.md#q-tree-type), [Q-SHADCN-STYLE](../reports/design-system-review.md#q-shadcn-style), [Q-CABI-SHAPE](../reports/design-system-review.md#q-cabi-shape). Check: each has a decision in the review, and the specs say the same.
- [x] Pin one shadcn release and record it in `@osprey/shadcn` ([SHADCN-PIN]). Check: every Button value in the test table names its line in that release (`shadcn@4.24.1` `new-york-v4`, commit `a3ba5d44947e53034ac124f728e20b3b5b20e53f`).
- [x] Use the exact names in [DESIGN-SYSTEM-NAMES](../specs/design/README.md#names-design-system-names) and [SHADCN-PACKAGE-NAMES](../specs/design/Shadcn.md#names-shadcn-package-names). Check: a test compares every component, part, variant, size and token string with the pinned shadcn source.
- [x] Create `src/osprey/packages/design`: the style model in typeDiagram with generated Osprey types, state rules, OKLCH conversion, alpha blending, contrast and Button behaviour. Check: no shadcn name, token or default in it; no `extern fn`, `@osprey/native` or effect.
- [x] Create `src/osprey/packages/shadcn`: the neutral theme, radius, shadows and Button, with `LICENSE` and a `NOTICE.md` that credits shadcn and links to it. Check: colour literals appear only in its token file; a theme missing a token is a typed error.
- [x] Add the C library project that wraps both packages, exporting the [DESIGN-CORE-CABI] functions. Check: a small C program asks for a Button style and gets the same result as the Osprey tests; an unknown variant returns an error; 20,000 calls across all 7 exports leave ARC live objects and bytes flat (zero leak).
- [x] Add the standalone wasm32 build over the same request function ([DESIGN-CORE-WASM]). Check: the same test table gives identical resolved styles in native, wasm32 and C (including `stateStyles` and `styleWith`).
- [ ] Register each new folder in `paths` and give each package its threshold in `scripts/coverage-thresholds.json`; add its suite to `scripts/make/osprey-native.mk` and CI. Check: `make ci` is green with each project at 95% or more. **Missing:** registered and measured, but no CI run has passed. The first to finish (49778901437) failed two jobs: the Windows header and the toast's timings. Both are fixed in 8d9a8c93, which CI has not run yet.

## 2. Prove the kit is not shadcn-shaped [DESIGN-SYSTEM-TEMPLATE]

- [x] Write a small test-only Material package with Button and a text field, in the core only. Leave out the ripple, and record it as a later contract feature. Check: it needs no kit change that shadcn would not also use, and both systems resolve side by side in one program. Fix the kit now if it cannot.
- [x] Write the conformance suite ([DESIGN-SYSTEM-TEMPLATE-CONFORMANCE]). Check: it runs unchanged for shadcn and the Material package, and a fixture missing a state, a label or a contrast target fails by name.

## 3. The other 24 components' styles [SHADCN-COMPONENTS]

- [x] Static and form: Badge, Label, Separator, Card, Alert, Skeleton, Progress, Input, Textarea, Checkbox, Switch, Radio Group, Toggle, Tabs and Accordion. Check: every part, variant, size, reachable state and appearance is in the test table and equal in native, wasm32 and C.
- [x] Overlay and table: Select, Dialog, Alert Dialog, Dropdown Menu, Context Menu, Popover, Tooltip, Toast and Table. Check: the same.
- [x] Prove the blending and colour-range maths with Lean 4: `ColourMath.lean` is the shipped source (`[MATH-CODE]`) and `ShippedProofs.lean` proves 9 of its 10 functions. Check: `make design-proofs` runs in CI and refuses an admitted axiom, a shipped function no theorem names and a theorem about anything else.
- [ ] Prove state layering ([REVIEW-PROOFS-STATES]). Nothing proves `states.ospml` today: `osprey math` compiles only `Float` and `Bool`.

## 4. Ship it

- [ ] Build the C library on each platform that can build it: macOS, iOS and the iOS Simulator, Android ARM64 and x64, Linux x64 and ARM64, Windows x64. Check: the C test program passes on each; the header is held identical across all targets (`libshadcn.h`). **Missing:** it passes on macOS and Linux x64. It has never passed on Windows, has not run on Linux ARM64, and on iOS and Android only the header is compared; the test program does not run there.
- [ ] Publish `design` and `shadcn` through `.github/workflows/registry-release.yml`. The registry projects and their grants are the user's to create ([NATIVE-DISTRIBUTION]). Check: both packages install from the registry into a new Osprey project. The workflow lists both packages, and a fresh project's `osprey-pkg add` returned `listing.unknown-package` for both on 18 December 2026.
- [x] Publish the C libraries and header as binaries-only GitHub Release assets ([NATIVE-DISTRIBUTION]). Check: the macOS archive from v0.11.0 matched `SHA256SUMS`, and the C ABI test and guide example from the release tag linked and ran using the downloaded library and header. The ABI test passed 20,000 calls across all seven exports with zero ARC leaks. [Published assets](https://github.com/Nimblesite/osprey-native/releases/tag/v0.11.0)
- [x] Write a short guide: use shadcn from Osprey, and use it from C (`docs/guides/shadcn.md`). Check: CI builds, executes and compares exact output for both verbatim examples from the guide.
