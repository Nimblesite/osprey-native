# Design systems for Osprey [DESIGN-SYSTEM]

**Status:** Layer 1 (`@osprey/design`, `@osprey/shadcn`, `libshadcn` C ABI, standalone `wasm32`, Lean 4 proofs of the colour maths and Chromium oracle) is implemented; Layer 2 (`@osprey/design-native` and Osprey Native host extensions) is in progress. Settled design questions and open Layer 2 questions are recorded in the [review](../../reports/design-system-review.md).

Build a reusable design system template for Osprey, with shadcn as its first design system. The first deliverable is the shadcn Osprey package with its C ABI. After that, Osprey Native's hosts gain the missing drawing features, so the full styling appears on desktop, web, iOS and Android.

| Spec | Covers | Plan |
| --- | --- | --- |
| [DesignCore](DesignCore.md) | the kit: style model, states, component contract, Osprey, wasm32 and C outputs | [design-shadcn-core](../../plans/design-shadcn-core.md), **first** |
| [Shadcn](Shadcn.md) | shadcn's tokens, radius, shadows, variants and components | [design-shadcn-core](../../plans/design-shadcn-core.md), then [design-components](../../plans/design-components.md) |
| [DesignNative](DesignNative.md) | the adapter, the Osprey Native extensions and the four targets | [design-native-styled](../../plans/design-native-styled.md), then [design-components](../../plans/design-components.md) |
| this page | layers, decisions, rules and the template for other design systems | [design-release](../../plans/design-release.md) |

## Layers [DESIGN-SYSTEM-LAYERS]

The core never draws, so the same code works in an Osprey Native app, in a browser and behind a C ABI.

```mermaid
flowchart TD
    shadcn["@osprey/shadcn<br/>tokens, variants and styles"] --> kit
    material["Material Design and others, later<br/>the same parts, different values"] -.-> kit
    kit["Layer 1: @osprey/design, the kit<br/>style model, states, component behaviour, conformance tests"]
    kit --> adapter["Layer 2: @osprey/design-native, the adapter<br/>turns core output into Osprey Native views"]
    kit --> standalone["Standalone wasm or C<br/>the caller brings a renderer"]
    adapter --> native["@osprey/native, extended<br/>rich styles, state styles, anchored overlays"]
    native --> ferroui["Desktop<br/>FerroUI GPU canvas"]
    native --> web["Web<br/>wasm32, HTML, CSS"]
    native --> ios["iOS<br/>SwiftUI host"]
    native --> android["Android<br/>Android views host"]
```

1. **Layer 1, the core:** plain Osprey with no drawing and no FFI. It ships as Osprey packages, compiles to wasm32 and is exported as a C library.
2. **Layer 2, the adapter:** [Osprey Native](https://ospreynative.dev/) views made from any design system's output. It is not a new host: the existing FerroUI, web, SwiftUI and Android hosts gain the missing drawing features.

| Part | Owns | Must not do |
| --- | --- | --- |
| `@osprey/design` | Style types, state rules, component parts, behaviour, accessibility roles, conformance tests | Contain a design system's tokens, variants or defaults; it knows nothing about shadcn |
| A design system, such as `@osprey/shadcn` | Tokens, variants, sizes and the style of every part and state | Import Osprey Native or change shared behaviour |
| `@osprey/design-native` | Mapping core output to `ui::Node` and app messages | Decide colours, sizes or shadows, or name a design system |
| Osprey Native | The shared style and overlay contract | Contain design system names or defaults |
| Hosts | Drawing, text layout, pointer and focus tracking, overlay placement | Choose a style the app did not send |

## Settled decisions [DESIGN-SYSTEM-DECISIONS]

| Choice | Decision | Reason |
| --- | --- | --- |
| Package names | `@osprey/design`, `@osprey/design-native`, `@osprey/shadcn` | Shared parts must not carry one design system's name |
| Repository | `Nimblesite/osprey-native`, beside `@osprey/native` | The contract, adapter and most hosts change together |
| Web drawing of the shadcn gallery | FerroUI WebAssembly renders the Osprey app's `@osprey/shadcn` scene frames on its canvas, with one accessible semantic tree ([SHADCN-GALLERY-FERROUI](Shadcn.md#gallery-shadcn-gallery)) | The user required FerroUI to render the gallery in the browser on 17 December 2026 |
| Web drawing of other Osprey Native apps | HTML and CSS through the existing web host | Real text inputs and browser accessibility, with no new host to build |
| Order | The shadcn Osprey package and its C ABI come first | The user's decision on 16 December 2026. The research doc put the C library last, for when a caller outside Osprey needs it |

## Names [DESIGN-SYSTEM-NAMES]

These names are exact. Package names come from the decision above; folders and project names follow this repository's packages, where `@osprey/signal-flow` lives in `signal_flow` with namespace `signalflow`.

| Package | Folder in `src/osprey/packages` | `[project] name` | Namespace |
| --- | --- | --- | --- |
| `@osprey/design` | `design` | `design` | `design` |
| `@osprey/shadcn` | `shadcn` | `shadcn` | `shadcn` |
| `@osprey/design-native` | `design_native` | `design_native` | `designnative` |

- **Kit types:** `Rgba`, `Paint`, `Shadow`, `Border`, `Corners`, `Ring`, `TypeStyle`, `Motion`, `BoxStyle`, `StateStyles`.
- **States:** rest, hover, pressed, focus-visible, selected, open, invalid, disabled. Those spellings are the JSON and C strings.
- **Osprey Native nodes:** `Styled`, `Anchored`, `Grid`.
- **Inside a design system's package,** every component, part, variant, size and token keeps its upstream name ([SHADCN-PACKAGE-NAMES](Shadcn.md#names-shadcn-package-names)).

## Rules [DESIGN-SYSTEM-RULES]

- **MUST** ship a working web target, compiled from Osprey with `--target=wasm32`.
- **MUST** use the same core and adapter source on desktop, web, iOS and Android.
- **MUST** keep the core free of `@osprey/native`, FerroUI, `extern fn`, I/O and mutable global state.
- **MUST** work inside an existing Osprey Native app without changing its entry point, store or update loop.
- **MUST** add each new drawing feature to the shared contract, then to the FerroUI, web, SwiftUI and Android hosts.
- **MUST NOT** hide a missing feature. A host that cannot draw something refuses it with a diagnostic.
- **MUST NOT** call FerroUI from either layer. Osprey rejects arbitrary host FFI on wasm32 ([WebAssembly target](https://github.com/Nimblesite/osprey/blob/v0.43.0/docs/specs/compiler/0022-WebAssemblyTarget.md)).

## Template for other design systems [DESIGN-SYSTEM-TEMPLATE]

A new design system is one Osprey package that fills in the same five parts. It must not need changes to the adapter or hosts unless it uses a drawing feature the contract lacks. A later Material Design package therefore adds only its own tokens, variants and styles, and reuses the kit, adapter and hosts.

| Part to supply | shadcn | Material Design example |
| --- | --- | --- |
| Tokens | Colours, radius, shadows | Colour roles, shape scale, elevation levels |
| Type and motion | One type scale, short transitions | Named type roles, named motion |
| Variants and sizes | Default, outline, ghost and so on | Filled, tonal, outlined, text, elevated |
| Style functions | A `BoxStyle` for every part and state | The same, with state layers over the fill |
| Native theme map | Its tokens to Osprey Native's names | Its colour roles to the same names |

The kit must provide:

- **Component parts.** Each component has named parts, such as a field's label, box, text and message. A design system styles and arranges parts; it does not rebuild behaviour.
- **Open variants.** Each design system defines its own closed variant and size types. The kit has no shared variant list.
- **Generic tokens.** Each design system defines its own token record. The kit accepts resolved values only.
- **State overlays.** `BoxStyle` includes an optional overlay `Paint` above the fill, which Material state layers need.
- **Token import.** Reuse the W3C design token loader in `@osprey/markup` at build time, so tokens can come from a standard file ([Q-TOKEN-LOADER](../../reports/design-system-review.md#q-token-loader)).
- **Versioned features.** A style names the contract features it uses. Something new, such as Material's ripple, becomes a generic feature that hosts add or refuse.

### Starting a new design system [DESIGN-SYSTEM-TEMPLATE-START]

1. Copy the starter package, `templates/design-system`, and rename it.
2. Fill in the tokens, variants, sizes and native theme map.
3. Write the style functions, starting with Button and Input.
4. Run the kit's conformance suite.
5. Add its gallery goldens for desktop, web, iOS and Android.

### Conformance suite [DESIGN-SYSTEM-TEMPLATE-CONFORMANCE]

`Conformance::run` in `@osprey/design` draws every part in every prop, state and appearance over what its parents paint, and names each fault with its part and case. It checks that:

- every style resolves, with no colour or length out of range
- words reach 4.5:1 on what is behind them, except in a disabled part
- a focused control's mark reaches 3:1, on the control or the box around it
- parts have names, parents that exist, real roles, and accessible names where the role needs one
- a component with a control has hover and focus-visible styles, and one that can be invalid says why in words
- a prop starts as one of its own values

It runs unchanged for every design system.

Two design systems must be able to run in one app, each in its own part of the screen.

## Risks [DESIGN-SYSTEM-RISKS]

- **FerroUI state styles** are the largest risk: they must override FerroUI's own Fluent control styles. One Button tests this before anything else is drawn ([Q-FERROUI-STATES](../../reports/design-system-review.md#q-ferroui-states)).
- **A kit shaped only around shadcn** would not fit other systems. A test-only Material Button checks the core in the first plan and the hosts in the second, before most components exist.
- **Two repositories:** the web renderer ships from ospreylang, so web changes wait for a compiler release. Plan the contract change once.
- **Other hosts:** WinUI and GPUI refuse the new nodes until someone adds them. Windows is covered by the FerroUI host. GPUI is [retiring](../../plans/ferroui-retarget.md), so it never gains them.
- **Version mismatch:** each host kit works only with the compiler release it was built for ([host kits](https://ospreynative.dev/docs/host-kits/)). Pin both.
- **Frame size:** sending every state style with every control makes frames larger. Measure before optimising.
- **Visual differences:** text and blur will not match pixel for pixel across the four hosts. Keep separate goldens per host ([HostGoldens](../applications/HostGoldens.md)).

## Sources [DESIGN-SYSTEM-SOURCES]

- Source read for the research: [osprey-native at `d10d423`](https://github.com/Nimblesite/osprey-native/tree/d10d4238fd28f59955334fc90c45a2356a1eada0) and [ospreylang v0.43.0](https://github.com/Nimblesite/osprey/tree/v0.43.0). It built and ran nothing.
- Osprey Native: [docs](https://ospreynative.dev/docs/), [views](https://ospreynative.dev/docs/views/), [themes](https://ospreynative.dev/docs/themes/), [bridge](https://ospreynative.dev/docs/bridge/), [web host](https://ospreynative.dev/docs/host-web/), [host kits](https://ospreynative.dev/docs/host-kits/)
- Design: [shadcn theming](https://ui.shadcn.com/docs/theming), [shadcn components](https://ui.shadcn.com/docs/components), [Tailwind shadows](https://tailwindcss.com/docs/box-shadow)
- C ABI: the research read the [iOS target spec](https://www.ospreylang.dev/spec/0038-iostarget/) only as a search extract. The boundary rules are in [iOS code generation](https://github.com/Nimblesite/osprey/blob/v0.43.0/docs/specs/compiler/iOSCodegen.md), `[IOS-HOST-ABI]`, and a trial confirmed them ([DESIGN-CORE-CABI](DesignCore.md#c-abi-design-core-cabi)).
