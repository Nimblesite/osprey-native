# The design core [DESIGN-CORE]

**Status:** implemented. Plan: [design-shadcn-core](../../plans/design-shadcn-core.md), the first deliverable. Overview: [design systems](README.md). Settled questions: [review](../../reports/design-system-review.md).

The core is the kit (`@osprey/design`) plus one design system. Its functions are pure: theme (or `Appearance`), typed component element (carrying only its own part and props), `State` record and viewport width go in; resolved `BoxStyle` / `StateStyles` and component metadata come out.

## Style model [DESIGN-CORE-STYLE]

Every component part resolves to one `BoxStyle`, declared in [`design.td`](../../../src/osprey/packages/design/design.td) and generated into `src/osprey/packages/design/src/model.ospml`.

| Type | Fields |
| --- | --- |
| `Rgba` | Red, green and blue bytes (0 to 255) and float alpha (0.0 to 1.0) |
| `Paint` | `NoPaint`, `Solid Rgba`, or `Linear` gradient with angle and stops |
| `Shadow` | X, y, blur, spread, `Rgba`, inset |
| `Border` | Width per side (`Edges`), `Rgba` |
| `Corners` | Four radii (`topLeft`, `topRight`, `bottomRight`, `bottomLeft`) |
| `Ring` | Width, offset, `Rgba` colour, `Rgba` offset colour, platform flag |
| `TypeStyle` | Family, size, weight, line height, tracking, underline, underline offset, align, wrap |
| `Motion` | `Transition` (duration, easing, properties) and `Animation` (movement, duration, easing, opacity, scale, slide) |
| `BoxStyle` | Paint, overlay, ink, border, corners, outline, ring, shadows, text, padding, margin, gap, size, layout, placement, shift, turn, clip, opacity, motion |
| `Appearance` | Closed union `Light \| Dark` for theme appearance |
| `StateFlag` | Closed union `Hover \| Pressed \| FocusVisible \| Selected \| Open \| Invalid \| Disabled` |
| `State` | Closed record of the seven boolean flags (`hover`, `pressed`, `focusVisible`, `selected`, `open`, `invalid`, `disabled`) |
| `StateStyles` | Six pre-resolved `BoxStyle` slots for host-tracked states: `rest`, `hovered`, `pressed`, `focused`, `hoveredFocused`, `pressedFocused` |

The models are declared in typeDiagram and generated into Osprey (`make _design-models` verifies zero drift). The first C and wasm32 release returns resolved styles and component metadata, not a UI tree; typed views live in `@osprey/design-native` ([Q-TREE-TYPE](../../reports/design-system-review.md#q-tree-type)).

## States [DESIGN-CORE-STATES]

The states are `Hover`, `Pressed`, `FocusVisible`, `Selected`, `Open`, `Invalid` and `Disabled` (`StateFlag` in `design.td`; `State` is the record holding all seven booleans). Osprey callers pass typed `State` values built with `States::rest ()`, `States::of flags`, or the single-state constants (`States::hover`, `States::pressed`, `States::focusVisible`, `States::selected`, `States::open`, `States::invalid`, `States::disabled`). A pressed part is always hovered (`States::of` and `States::pressed` set both `hover` and `pressed`). `Component.states` is `List<StateFlag>`, so an unknown state cannot be represented in metadata.

`States::named` exists only for string edges (C ABI, JSON, standalone wasm32), where `""` is rest and `"rest"` is rejected as an unknown state; no Osprey caller outside those edges may call it.

The app resolves `selected`, `open`, `invalid` and `disabled`, and `States::across` pre-resolves the six host-tracked combinations (`rest`, `hover`, `pressed`, `focus-visible`, `hover,focus-visible`, `pressed,focus-visible`) so hovering and focusing never round-trip through the app ([Q-STATE-COMBINATIONS](../../reports/design-system-review.md#q-state-combinations)). When several states apply, they layer in this order, with later ones winning ([Q-INVALID-FOCUS](../../reports/design-system-review.md#q-invalid-focus)):

1. Rest
2. Selected or open
3. Hover
4. Pressed
5. Focus-visible
6. Invalid (overrides border and ring colour while preserving the focus ring's width)
7. Disabled

## Component contract [DESIGN-CORE-COMPONENTS]

- Components, parts, variants, sizes, tokens, states and appearance (`Light | Dark`) are closed types generated via typeDiagram, never strings or raw booleans. Each design system exposes one closed union of its components where every variant carries only its own part union (omitted when a component has a single part) and its own typed props, so an unknown variant, a part of another component, or a prop a component lacks fails to compile.
- Inside a design system, sheets, choices, prop conditions and colour/radius tokens match on closed unions; the only strings parsed in the core are upstream's Tailwind classes and CSS colours, each read once into a type. The kit (`@osprey/design`) holds no design-system-specific names.
- Every interactive component takes a stable key, a label and a typed message.
- The app's store owns values and open flags. Components hold no hidden state.
- Each part says whether it must be given an accessible name. Every control must be, even when the app's name never shows, as on an icon-only button.
- A component that can be invalid says why in words, never by colour alone.
- Text entry uses native controls, never custom drawing. The one exception is the [shadcn gallery](Shadcn.md#gallery-shadcn-gallery), where an invisible native field takes the typing and the canvas draws it.
- Colour literals appear only in a design system's token file.
- Components must not need HTTP, files, clipboard or storage.

### Roles [DESIGN-CORE-ROLES]

A part's role is one of a closed union, in ARIA's words: `button`, `tab`, `menuitemcheckbox`. `presentation` is for drawing only, so assistive technology skips it. A `link` with nowhere to go is plain words. `Roles` says which roles are controls, which need a name and which draw words.

## Colour conversion [DESIGN-CORE-OKLCH]

OKLCH input is converted in the kit (`Colours::oklch` / `Colours::css`), so every design system and target gets the same sRGB hex values. Out-of-gamut channels are clamped to `[0, 1]` before sRGB encoding ([Q-GAMUT](../../reports/design-system-review.md#q-gamut)).

## Outputs [DESIGN-CORE-OUTPUTS]

| Output | Interface | When |
| --- | --- | --- |
| Osprey package | Typed values | First deliverable |
| C library | Scalar functions and strings with a generated header | First deliverable |
| Standalone wasm32 | One request string in, one result string out | First deliverable, as a test build |
| wasm32 inside an Osprey Native app | Typed values, compiled into the app's module | With the adapter |

- **JSON stays at the edge.** The C and standalone wasm builds return versioned JSON. The Osprey Native adapter uses typed values and no JSON.
- **Wasm and C callers** receive styles and a tree. They must supply their own renderer.
- **Effects:** the core uses none.
- **Memory:** ARC, the default backend. `--memory=gc` is rejected for wasm32 and for the C archives.

### C ABI [DESIGN-CORE-CABI]

**The C library is written in Osprey and compiled by Osprey.** `osprey build` makes both the archive and its header; none of our C goes into either. The only C is the test program that calls it. Anything the compiler cannot do is a bug to log in Nimblesite/osprey, never a reason to write C.

The C library is a thin Osprey project whose entry source wraps the packages, because the compiler exports only the entry source's functions. The packages themselves stay free of C concerns.

Facts, from [`[IOS-HOST-ABI]`](https://github.com/Nimblesite/osprey/blob/v0.43.0/docs/specs/compiler/iOSCodegen.md) and from a trial on 16 December 2026 that built a two-function library with the released osprey 0.43.0 and called it from a C program on macOS:

- `osprey build <project> --target=macos -o libX.a` writes a static library and `libX.h`.
- Exports take and return only `int` (`int64_t`), `float` (`double`), `bool`, `string` (`const char *`, UTF-8) and opaque `Ptr`; `Unit` can be returned. Records, unions and `Result` cannot cross, so the library never exposes Osprey records.
- Each export is named `osprey_<namespace>_<function>`, with the Osprey function's spelling kept: a second trial, a C project in namespace `shadcn` over a `shadcn` package, gave `osprey_shadcn_abiVersion` and `osprey_shadcn_style`.
- The caller runs `osprey_main()` once before any other call and keeps every call on one thread.
- Every returned string is released once with `osprey_release_string`, never with `free`.
- The Mac archive links the Metal and Foundation frameworks.
- `linux-x64`, `linux-arm64` and `windows-x64` build only on a machine of that platform. Apple archives are ARM64 only.

Exports, namespace `shadcn`, library `libshadcn.a` (or `libshadcn.dll` on Windows) with generated header `libshadcn.h`:

| Osprey function | C symbol | Returns |
| --- | --- | --- |
| `abiVersion() -> int` | `osprey_shadcn_abiVersion` | The JSON format's version (`1`) |
| `components() -> string` | `osprey_shadcn_components` | Every component with its parts, props, defaults and states |
| `theme(dark: bool) -> string` | `osprey_shadcn_theme` | The resolved tokens, release pin and radius scale |
| `style(component, part, props, states: string, dark: bool, width: int) -> string` | `osprey_shadcn_style` | One resolved `BoxStyle`; `props` is `k=v,...`, `states` is comma-separated (`""` for rest), `width` is viewport points |
| `stateStyles(component, part, props, states: string, dark: bool, width: int) -> string` | `osprey_shadcn_stateStyles` | All six host-tracked `StateStyles` slots for the given base app states |
| `styleWith(themeJson, component, part, props, states: string, width: int) -> string` | `osprey_shadcn_styleWith` | One resolved `BoxStyle` against a custom complete theme JSON object |
| `request(raw: string) -> string` | `osprey_shadcn_request` | Single JSON envelope dispatcher (`op`: `abiVersion`, `components`, `theme`, `style`, `stateStyles`, `styleWith`) |

Every string result is one envelope: `{"version":1,"ok":{…}}` or `{"version":1,"error":{"code":"…","message":"…"}}`. An unknown component, part, prop, state, missing required field or wrong field type is an error, never a default style ([Q-CABI-SHAPE](../../reports/design-system-review.md#q-cabi-shape)).

### Standalone wasm32 [DESIGN-CORE-WASM]

Standalone wasm uses Osprey's browser bridge: the page calls `osprey_web_dispatch(message)`, and the module replies through `osprey_web_render` ([WebAssembly target](https://github.com/Nimblesite/osprey/blob/v0.43.0/docs/specs/compiler/0022-WebAssemblyTarget.md), `[WASM-WEB-ABI]`). `osprey_web_render` is an `extern fn`, so this wrapper is also its own project, outside the core. The wasm wrapper and the C library share one request function (`ShadcnRequest::dispatch`) and one JSON encoder (`StyleJson`).

## Verification [DESIGN-CORE-VERIFY]

- Every component, part, prop, state, appearance and width runs as native Osprey, compiled C (`libshadcn`), and standalone `wasm32`, giving byte-identical JSON envelopes, including `stateStyles` and `styleWith`.
- The kit contains no shadcn names, tokens or defaults.
- The shipped colour formulas live in Lean 4 (`src/osprey/packages/design/src/ColourMath.lean`), and `osprey math` generates the Osprey from them (`[MATH-CODE]`). `proofs/ShippedProofs.lean` proves facts about those functions themselves, over exact IEEE-754 doubles: clamping, fading and blended alpha stay between 0 and 1 for every input, `NaN` included; an opaque layer hides black and white, and a clear one shows them, exactly for all 256 channel values; contrast is the same either way round.
- `scripts/proof-guard/Audit.lean` ([PROOF-GUARD]) asks Lean about each proof, and fails the build on an admitted axiom, on a theorem that would hold for any code, and on a shipped function that no theorem is about. Lean cannot look inside `Float.floor` and `Float.pow`, so `roundHalfUp` is unproved, and `linear` and `encoded` are proved in `ShippedProofs.lean` only where they take no power.
- **Fake proofs fail the build [PROOF-GUARD].** Every proof file has a line in `scripts/proof-guard/manifest.txt` naming the shipped file it is about, and `scripts/proof-guard.sh` checks the line. In `design-proofs`, `scripts/proof-guard/Audit.lean` reads the compiled proofs. It checks each one again in Lean's kernel from nothing and allows only Lean's own three axioms, so `sorry`, `native_decide` and `bv_decide` fail. It then takes the bodies of the shipped functions away and checks again: a result that still holds says nothing about the code, and fails. A document that claims a proof has to name the proof file, by its path or by an end of the path that no other file has. `scripts/proof-guard.test.sh` and `scripts/proof-guard/audit.test.sh` plant each kind of fake and require it to be refused. A green guard does not make a sentence true. Three things still need a reader: a sentence that names a tied proof file is taken at its word; in a document that `allow.txt` counts by lines, an edit to a counted line goes unnoticed; and `scripts/hollow-assertions.sh` reads one line at a time, so it misses an assertion that compares two constants the test itself typed.
- NOT proved: state parsing and layering, style patches, the host table, the cascade tiers, and contrast staying between 1:1 and 21:1 ([REVIEW-PROOFS-STATES](../../reports/design-system-adversarial-review.md)). That Osprey is not generated from Lean, so tests alone hold it. The check refuses a theorem about a hand-written copy of it. `Float` to whole-number conversion waits on Nimblesite/osprey#609.
- Each package has its own line coverage threshold of at least 95% ([COVERAGE-RATCHET]).
