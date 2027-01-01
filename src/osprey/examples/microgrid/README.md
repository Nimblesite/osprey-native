# Helios Microgrid Dispatch

A serious Osprey Native sample application whose **entire UI layout, interactive controls, statechart and visual style system are soft-coded in external `.screen` markup and W3C DTCG 2025.10 `.tokens.json` files** — compiled, run through `@osprey/markup`'s static checks (checks, not proofs), serialized through canonical `tdbin` screen packs, and swappable live without touching a single line of application logic.

## What you can swap live

- **UI markup layouts (`screens/*.screen`)** — switch on the fly between three distinct screen architectures over the same live grid simulation with zero lost state:
  - [`screens/control_room.screen`](screens/control_room.screen) — split workstation with interactive substation busbar schematic, 24-hour telemetry chart and operator dispatch inspector
  - [`screens/compact_bar.screen`](screens/compact_bar.screen) — single-column focus bar with inline KPIs and direct dispatch controls
  - [`screens/executive_brief.screen`](screens/executive_brief.screen) — 4-column KPI board above side-by-side live schematic and forecast chart
- **W3C DTCG 2025.10 style sheets (`styles/*.tokens.json`)** — swap the entire native theme, spacing scale, radii, motion durations and canvas schematic palette simultaneously:
  - [`styles/daylight_editorial.tokens.json`](styles/daylight_editorial.tokens.json) (WCAG AA)
  - [`styles/obsidian_control.tokens.json`](styles/obsidian_control.tokens.json) (WCAG AA)
  - [`styles/warm_blueprint.tokens.json`](styles/warm_blueprint.tokens.json) (WCAG AA)
  - [`styles/high_contrast.tokens.json`](styles/high_contrast.tokens.json) (WCAG AAA ≥ 7:1, `0ms` reduced motion)
- **Live markup/style editor & Retentive Lens (`Lens::put`)** — toggle **Markup** in the top bar to edit `.screen` or DTCG `.tokens.json` directly or apply one-click retentive lens tweaks (preserving comments and `on` bindings byte-for-byte). Broken syntax, missing `#id` handles, duplicate labels, invalid `@token` types, undeclared commands or statechart cycles are refused safely with exact diagnostics while keeping the live UI running.
- **External CLI files** — launch with `--screen <path.screen>` and `--tokens <path.tokens.json>` to drop in your own custom markup and design tokens from disk.

## Formal verification

- [`src/GridMath.lean`](src/GridMath.lean) compiles directly into `microgrid::GridMath` (`[MATH-CODE]`), and [`proofs/GridProofs.lean`](proofs/GridProofs.lean) proves one range fact about each of its 8 shipped functions over exact IEEE-754 doubles (frequency, battery state of charge and renewable share stay in range; spinning reserve and carbon intensity are never negative), and nothing else about the grid model, with zero `sorry`, zero `axiom` and zero `native_decide`.
- [`microgrid.td`](microgrid.td) declares every data model in typeDiagram, generating [`src/model.ospml`](src/model.ospml).

## Run it

```sh
osprey test src/osprey/examples/microgrid/test          # host-free E2E suite
osprey src/osprey/examples/microgrid --check --analyse --warnings-as-errors
```

`self-test.json` drives the app through the headless FerroUI host by accessible label and holds every shot to `goldens/ferroui/macos/`.
