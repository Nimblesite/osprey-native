# Plan: Osprey UI Markup [UI-MARKUP]

Contract: [UiMarkup](../specs/platforms/UiMarkup.md) ([UI-MARKUP], [UI-MACHINE]). Research: [declarative-ui-markup-research](../reports/declarative-ui-markup-research.md) ([UI-MARKUP-RESEARCH]). Index: [plans](README.md).

One declarative `.screen` markup language, lossless red-green CST, retentive bidirectional lens, static checker, typed Osprey codegen and versioned `tdbin` screen pack. Every JSON loader in `@osprey/native` is deleted once migrated — no dual runtime mode or compatibility wrapper.

## 1. Schema, wire pack and pure core [UI-MARKUP-TYPED-CORE] [UI-MARKUP-WIRE]

- [x] Declare the UI machine runtime records (`Value`, `Condition`, `MachineLayer`, `Template`, `Stamp`, `Area`, `Skin`, screen pack header with `schema_major`, `schema_minor` and fingerprint) in typeDiagram and generate typed Osprey codecs with canonical `tdbin` wire format ([UI-MARKUP-WIRE]). Check: round-trip `tdbin` fixtures match across generated codecs and reject major-version mismatch or malformed framing.
- [ ] Replace `JsonObject` encoding in `src/osprey/packages/native/src/math.ospml` with direct typed told records and delete `jsonAsTold` in `src/osprey/packages/native/src/told.ospml` ([UI-MARKUP-TYPED-CORE]). Check: mathematics rendering tests pass identically on Apple, Web and headless `@osprey/uitest`.

## 2. Lossless CST, parser and retentive lens [UI-MARKUP-SYNTAX] [UI-MARKUP-CST] [UI-MARKUP-LENS]

- [x] Implement the `.screen` lexer, brace-block grammar parser and immutable red-green Concrete Syntax Tree in a new Osprey package (`src/osprey/packages/markup`, `@osprey/markup`, registered in `paths` and gated at ≥95% in `scripts/coverage-thresholds.json` once CI wiring lands) preserving all whitespace, comments, trailing commas and `@design.*` metadata, plus canonical `osprey-markup fmt` ([UI-MARKUP-SYNTAX], [UI-MARKUP-CST]). Check: fuzz/property suite proves `print(parse(s)) == s` byte-for-byte on every valid fixture.
- [x] Implement the retentive bidirectional lens `(get, put)` keyed by `#id` provenance links with designer-owned vs developer-owned attribute partitioning ([UI-MARKUP-LENS]). Check: property suite verifies **GetPut**, **PutGet** and **Retentiveness** (comments, formatting, attribute order and `data`/`commands`/`on` bindings survive every visual edit byte-for-byte).

## 3. Static checker, DTCG tokens and proof obligations [UI-MARKUP-CONTRACT] [UI-MARKUP-STATES] [UI-MARKUP-LAYOUT] [UI-MARKUP-TOKENS] [UI-MARKUP-A11Y] [UI-MARKUP-VERIFY]

- [x] Implement the W3C DTCG 2025.10 token loader and Resolver Module (primitive + semantic alias resolution, light/dark/skin contexts) and compile-time `@token` type checking ([UI-MARKUP-TOKENS]). Check: invalid token paths, circular aliases and mismatched token types (e.g. `@color.*` in `gap`) fail with span diagnostics.
- [x] Implement contract type-checking against typeDiagram (`data`, `commands`, closed formatters, closed conditions, keyed `each` lists) so mismatches report both `.screen` and contract locations ([UI-MARKUP-CONTRACT], [UI-MARKUP-NO-CODE]). Check: negative fixtures reject unknown fields, wrong command payloads, arbitrary expressions and missing `key` selectors.
- [x] Implement bounded RTC statechart static verification (unreachable states, undefined targets, dead guards, guardless microstep cycles, 32-round termination bound, deterministic `enter`/`exit` command order) plus Rive-style interpolated transition curves (`ease @motion.<token>`) and numeric `blend` states honoring reduced-motion ([UI-MARKUP-STATES], [UI-MACHINE-LAYERS], [UI-MARKUP-VERIFY]). Check: cycle and unreachable-state fixtures fail at compile time; valid multi-layer statecharts match `Machines::settle` semantics and blend poses interpolate deterministically.
- [x] Implement layout and WCAG 2.2 / WAI-ARIA 1.2 static verification (closed ARIA roles, unique non-empty labels, no colour-only status, ≥24×24 pt canvas hit target size, no unguarded overlapping live canvas areas, no circular `fill`-in-`hug` box constraints) ([UI-MARKUP-LAYOUT], [UI-MARKUP-CANVAS], [UI-MARKUP-A11Y], [UI-MARKUP-VERIFY]). Check: negative fixtures catch every accessibility and layout violation before codegen.
- [x] Encode the four verification tiers (reference soundness, a11y/layout invariants, statechart termination/reachability, retentive lens laws) as Osprey proof-kernel obligations ([UI-MARKUP-VERIFY]). Check: proof suite passes in CI with zero admitted axioms.

## 4. Codegen, migration and JSON deletion [UI-MARKUP-CODEGEN] [UI-MARKUP-MIGRATION]

- [ ] Implement typed Osprey module generation (`<Screen>Data`, `<Screen>Command`, `<Screen>::machine`) and `tdbin` screen-pack emission from checked `.screen` ASTs ([UI-MARKUP-CODEGEN], [UI-MARKUP-WIRE]). Check: generated modules compile cleanly under every Osprey lint with zero reflection and exhaustive `match` on `<Screen>Command`.
- [ ] Migrate all existing `.machine.json` documents (Casting, `@osprey/signal-flow`, Perception skins) and skin generators (`scripts/packages/signal-flow-skins/build.py`) to `.screen` files, and verify parity via `@osprey/uitest` and every host self-test ([UI-MARKUP-MIGRATION]). Check: all apps render and pass headless + native self-tests identically.
- [ ] Delete `src/osprey/packages/native/src/machine_doc.ospml`, delete all `.machine.json` files, and remove `@osprey/json` from `src/osprey/packages/native/osprey.toml` ([UI-MARKUP-TYPED-CORE], [UI-MARKUP-MIGRATION]). Check: `rg "@osprey/json|machine_doc|\.machine\.json" src/osprey/packages/native` is empty and `make ci` is green with coverage thresholds ratcheted up.

## 5. Tooling and Osprey UI Designer (two-way visual editor) [UI-MARKUP-TOOLING]

- [ ] Wire `osprey-markup` into the LSP (diagnostics, token/field/command completion, hover with resolved DTCG values, go-to-definition, format-on-save) and add millisecond hot-reload live preview via `tdbin` screen packs on FerroUI ([UI-MARKUP-TOOLING]). Check: end-to-end LSP and live-reload tests pass.
- [ ] Build **Osprey UI Designer** — our own two-way visual UI editor compiled to **Osprey WASM inside VS Code (`osprey` VSIX)** (`Edit → .screen Markup → Osprey Native Code` and `.screen Markup → Visual Edit`) with visual `stack`/`grid`/canvas manipulation, DTCG token inspector, Rive-style state-machine/transition editor, and direct lossless CST write-back through the retentive lens ([UI-MARKUP-LENS], [UI-MARKUP-TOOLING]). Check: automated round-trip E2E journeys in CI edit layout/tokens/states visually in the VS Code WASM designer, verify compiled Osprey Native output updates cleanly, then edit `.screen` text and verify the designer canvas updates live with zero lost comments or `on` bindings.
- [ ] *(Lower priority, post-Designer)* Add a Figma plugin over the exact same `#id` retentive lens service for teams importing/round-tripping from Figma ([UI-MARKUP-LENS], [UI-MARKUP-TOOLING]).
