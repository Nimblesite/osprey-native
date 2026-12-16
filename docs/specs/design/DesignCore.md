# The design core [DESIGN-CORE]

**Status:** proposed. Plan: [design-shadcn-core](../../plans/design-shadcn-core.md), the first deliverable. Overview: [design systems](README.md). Questions: [review](../../reports/design-system-review.md).

The core is the kit (`@osprey/design`) plus one design system. Its functions are pure: theme, component, variant, size and appearance go in; a component tree with resolved styles comes out.

## Style model [DESIGN-CORE-STYLE]

Every component part resolves to one `BoxStyle`. These are proposed types, not existing Osprey APIs.

| Type | Fields |
| --- | --- |
| `Rgba` | Red, green, blue and alpha, 0 to 255 |
| `Paint` | None, solid `Rgba`, or linear gradient with an angle and stops |
| `Shadow` | X, y, blur, spread, `Rgba`, inset |
| `Border` | Width per side, `Rgba` |
| `Corners` | Four radii |
| `Ring` | Width, offset, `Rgba` |
| `TypeStyle` | Family, size, weight, line height, tracking |
| `Motion` | Duration, easing, animated properties |
| `BoxStyle` | Paint, overlay paint, ink, border, corners, ring, shadows, type, padding, gap, size, opacity, motion |
| `StateStyles` | A full `BoxStyle` for each state below |

The models are declared in typeDiagram and their Osprey code is generated from them. The component tree the core returns has no type in the research doc yet: [Q-TREE-TYPE](../../reports/design-system-review.md#q-tree-type).

## States [DESIGN-CORE-STATES]

The states are rest, hover, pressed, focus-visible, selected, open, invalid and disabled.

The core resolves every state before the frame is sent. The host only picks one, so hovering does not need a round trip through the app. When several states apply, they layer in this order, with later ones winning:

1. Rest
2. Selected or open
3. Hover
4. Pressed
5. Invalid
6. Focus-visible
7. Disabled

The core must resolve the combinations a component can reach, such as selected plus hover. One full style per state cannot express that, so the shape of `StateStyles` is open: [Q-STATE-COMBINATIONS](../../reports/design-system-review.md#q-state-combinations). The order of invalid and focus-visible is also open: [Q-INVALID-FOCUS](../../reports/design-system-review.md#q-invalid-focus).

## Component contract [DESIGN-CORE-COMPONENTS]

- Variants and sizes are closed union types, so an invalid variant fails to compile.
- Every interactive component takes a stable key, a label and a typed message.
- The app's store owns values and open flags. Components hold no hidden state.
- Each part says whether it must be given an accessible name. Every control must be, even when the app's name never shows, as on an icon-only button.
- A component that can be invalid says why in words, never by colour alone.
- Text entry uses native controls, never custom drawing.
- Colour literals appear only in a design system's token file.
- Components must not need HTTP, files, clipboard or storage.

### Roles [DESIGN-CORE-ROLES]

A part's role is one of a closed union, in ARIA's words: `button`, `tab`, `menuitemcheckbox`. `presentation` is for drawing only, so assistive technology skips it. A `link` with nowhere to go is plain words. `Roles` says which roles are controls, which need a name and which draw words.

## Colour conversion [DESIGN-CORE-OKLCH]

OKLCH input is converted in the kit, so every design system and target gets the same hex values. Colours outside sRGB need one stated rule: [Q-GAMUT](../../reports/design-system-review.md#q-gamut).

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

Proposed exports, namespace `shadcn`, library `libshadcn.a` with header `libshadcn.h`. The research doc names no functions, so these names are ours:

| Osprey function | C symbol | Returns |
| --- | --- | --- |
| `abiVersion() -> int` | `osprey_shadcn_abiVersion` | The JSON format's version |
| `components() -> string` | `osprey_shadcn_components` | Every component with its parts, variants, sizes and states |
| `theme(dark: bool) -> string` | `osprey_shadcn_theme` | The resolved tokens |
| `style(component, part, variant, size, states: string, dark: bool) -> string` | `osprey_shadcn_style` | One resolved style; `states` is a comma-separated set such as `hover,focus-visible` |

Every result is one envelope: `{"version":1,"ok":{…}}` or `{"version":1,"error":{"code":"…","message":"…"}}`. An unknown component, part, variant, size or state is an error, never a default style. The call shape, custom themes and binary delivery are open: [Q-CABI-SHAPE](../../reports/design-system-review.md#q-cabi-shape).

### Standalone wasm32 [DESIGN-CORE-WASM]

Standalone wasm uses Osprey's browser bridge: the page calls `osprey_web_dispatch(message)`, and the module replies through `osprey_web_render` ([WebAssembly target](https://github.com/Nimblesite/osprey/blob/v0.43.0/docs/specs/compiler/0022-WebAssemblyTarget.md), `[WASM-WEB-ABI]`). `osprey_web_render` is an `extern fn`, so this wrapper is also its own project, outside the core. The wasm wrapper and the C library share one request function and one JSON encoder.

## Verification [DESIGN-CORE-VERIFY]

- A table of component, variant, size, state and appearance runs as native and wasm32 and gives identical resolved styles. The C library returns the same results.
- The kit contains no shadcn names, tokens or defaults.
- Colour, blending and state-layering maths is proved with Osprey's proof kernel where it can be.
- Each package has its own line coverage threshold of at least 95% ([COVERAGE-RATCHET]).
