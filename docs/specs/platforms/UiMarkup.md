# Osprey UI Markup and Machines [UI-MARKUP] [UI-MACHINE]

Spec · 6 December 2026 · [UI-MARKUP] · [UI-MACHINE]

Research basis: [Osprey markup for native screens](../../reports/declarative-ui-markup-research.md) ([UI-MARKUP-RESEARCH]). Implementation plan: [developer-tools](../../plans/developer-tools.md).

An Osprey Native interface is **declarative data, not glue code** ([UI-MARKUP-SEPARATE]): one `.screen` markup file holds the typed contract, Rive-style state machines, responsive layout, canvas skins, tokens and accessibility. The `osprey-markup` compiler checks every name, type, token, statechart and accessibility invariant at build time and emits typed `@osprey/native` machine records (`Value`, `Condition`, `MachineLayer`, `Template`, `Stamp`, `Area`, `Skin`) and versioned `tdbin` screen packs.

At run time, `ui::Machines` settles those typed records, `ui::Templates` and `ui::Canvases` render them into ordinary `Node` trees, and `Tell::walk` tells them as the component and scene rows every host draws ([NATIVE-SHM-NODES], [NATIVE-SHM-VIEW]) across FerroUI, SwiftUI, WinUI, Android and Web unchanged. `@osprey/native` accepts only typed records and generated codecs — never JSON, reflection or string-keyed lookups ([UI-MARKUP-TYPED-CORE]). Application code stays a thin typed adapter that feeds domain data in and answers typed commands via effects.

```mermaid
flowchart LR
    D[Osprey UI Designer: Visual Edit] <-->|Two-Way Retentive Lens| CST[Lossless Red-Green CST]
    H[Code Editor: Hand Edit] <--> CST
    S[player.screen] <--> CST
    T[DTCG 2025.10 Tokens] --> CHK
    TD[Contract in typeDiagram] --> CHK
    CST --> CHK[Static Checker]
    CHK --> OSP[Osprey Native Code: Typed Module]
    CHK --> BIN[Versioned tdbin Screen Pack]
    OSP --> M["ui::Machines::settle (Typed Records)"]
    BIN --> M
    A[Adapter: domain facts & effects] <-->|Data in / Commands out| M
    M --> V["ui::Templates / ui::Canvases → Node"]
    V --> P["Tell::walk → component & scene rows → every host"]
```

## Syntax and grammar [UI-MARKUP-SYNTAX]

A `.screen` file uses brace-delimited blocks (following Slint, QML and GNOME Blueprint) so automated design-tool edits never corrupt indentation-sensitive structure. A document is validated completely before codegen or pack emission; any unknown member, kind, token, state or field is a hard compile error with source spans, never silently ignored ([FAILURE-EXPLICIT]).

- Every file declares one top-level `screen <PascalName> { ... }` containing `data`, `commands`, zero or more `states <name>`, one responsive view root (`stack` or `grid`), and zero or more `skin <name>` blocks.
- Every layout container, control, repeated template and canvas primitive carries a mandatory, unique, stable `#id` handle (e.g. `#root`, `#play`, `#playHit`). Duplicate or missing `#id` handles are compile errors.
- No scripts, URLs, arbitrary arithmetic or general expressions exist in markup ([UI-MARKUP-NO-CODE]). Attribute values are restricted to:
  1. Literals (string, number, bool, enum keyword, list of keywords/tokens).
  2. Declared data or loop-item references (`title`, `.key`, `.label`, `.index`).
  3. W3C DTCG token references (`@space.m`, `@type.headline`, `@color.canvas`, `@motion.snappy`).
  4. Closed conditions ([UI-MACHINE-WHEN]).
  5. Closed built-in formatters ([UI-MACHINE-VIEW]). No arbitrary Osprey function escape hatch is allowed in markup, keeping inverse lenses and static verification deterministic.

```text
screen Player {
  data {
    title: text
    position: seconds
    duration: seconds
    receivers: list of Receiver
    chosen: optional text
  }
  commands {
    play
    pause
    seek(to: seconds)
    choose(receiver: text)
  }
  states playback {
    initial ready
    ready -> connecting on play when chosen is some ease @motion.snappy
    connecting -> playing on started ease @motion.settle
    * -> failed when error is some
  }

  stack #root (direction: column, width: fill, height: fill, gap: @space.m, padding: @space.l, cross: stretch) {
    stack #header (direction: row, align: center, gap: @space.s) {
      text #title (style: @type.headline, width: fill) { title | fit 30 }
      badge #state (tone: @tone.accent, width: hug) { playback }
    }

    progress #position (width: fill, value: position, of: duration, label: "Playback position") {
      on drag -> seek(to: value)
    }

    grid #controls (columns: [fill, hug], gap: @space.s, cross: center) {
      picker #receiver (width: fill, items: receivers, key: .key, shows: .label, label: "Cast to") {
        on pick -> choose(receiver: key)
      }
      button #play (width: hug, label: "Play", enabled: playback in [ready]) {
        on press -> play
      }
    }
  }

  skin deck {
    canvas #artboard (width: 1200, height: 720, zoom: 1) {
      rounded #backdrop (x: 0, y: 0, w: fill, h: fill, radius: @radius.l, fill: @color.canvas)
      disc #turntable (x: 180, y: 360, radius: 120, fill: @color.surface)
      text #deckTitle (x: 340, y: 120, style: @type.headline) { title | fit 30 }
      area #playHit (right: 32, bottom: 44, w: 88, h: 56, role: button, label: "Play") {
        on press -> play
      }
    }
  }
}
```

## Lossless concrete syntax tree [UI-MARKUP-CST]

The parser produces an immutable, lossless red-green Concrete Syntax Tree (modeled on Roslyn's Red-Green Trees and `rowan`):

- Every byte of source text — whitespace, newlines, comments, trailing commas and unknown designer metadata attributes (`@design.*`) — is preserved as CST trivia or lossless tokens.
- Re-printing a parsed CST with no edits produces byte-for-byte identical output.
- One canonical formatter (`osprey-markup fmt`) normalizes newly inserted nodes while leaving untouched subtrees byte-identical.

## Retentive bidirectional lens [UI-MARKUP-LENS] [UI-MARKUP-ROUNDTRIP]

The **Osprey UI Designer** (our own native visual designer product and code editors both operate directly on the single `.screen` file through one shared retentive bidirectional lens `(get : Source -> DesignTree, put : DesignEdit × Source -> Source)`:

- **Two-way editing loop:**
  - `Visual Edit → Markup → Osprey Native Code`: dragging, resizing, styling, editing copy or wiring state transitions in the Osprey UI Designer sends structured `#id` edits through `put`, updating `.screen` minimally and compiling straight to typed Osprey Native code.
  - `Markup → Visual Edit`: editing `.screen` by hand or with AI reparses the CST and updates the Osprey UI Designer canvas, property inspector and state-machine graph immediately.
- **Provenance via `#id`.** Every node in `DesignTree` carries its CST `#id` provenance link. Visual gestures target `#id` directly; the designer never re-serializes raw `.screen` text from scratch.
- **Attribute ownership (complement lens).** Visual design properties (layout, sizing, spacing, tokens, copy, states, `@design.*` metadata) are writable through `put`. Developer-owned constructs (`data`, `commands`, `on` handlers, `enabled`/`when` data conditions) are displayed in the inspector and preserved verbatim across every visual edit.
- **Mandatory lens laws.** The lens must keep these laws. They are not proved and there is no property test: the lens test checks them for a fixed list of edits on one screen, and the checker runs one round trip on each document ([UI-MARKUP-VERIFY]):
  1. **GetPut:** `put (get s) s == s` (byte-identical).
  2. **PutGet:** `get (put v s) == v` (every accepted visual edit reads back identically).
  3. **Retentiveness:** for every `#id` not targeted by an edit, its CST subtree, surrounding comments, attribute order and developer-owned attributes remain byte-identical.

## Typed contract and inputs [UI-MARKUP-CONTRACT] [UI-MACHINE-INPUTS]

The `data` and `commands` blocks define the screen's Rive-style view model contract, backed by a [typeDiagram](https://typediagram.dev/docs/language-reference.html) schema, superseding untyped JSON input maps:

| Value kind | Meaning | Notes |
| --- | --- | --- |
| `bool` | `true` / `false` | Toggles and flags |
| `number` (or typed unit such as `seconds`) | Float | Positions, levels, slider/drag coordinates |
| `text` | String | Labels, titles, selected keys |
| `optional <T>` | Present or absent | Checked via `is some` / `is none` |
| `trigger` | Transient event | Set by firing; cleared after microstep 1 of settle |
| `list of <Record>` | Keyed collection | Choices for pickers, `each` rows and repeated canvas items |

- `data` compiles to a closed Osprey record (`<Screen>Data`). Neither a listener nor the adapter can write an undeclared field or the wrong type — mismatches are compile errors naming both the `.screen` span and the contract definition.
- `commands` compiles to a closed Osprey sum type (`<Screen>Command`). Every `on <event> -> <command>(...)` and state `enter`/`exit` command is type-checked against `<Screen>Command` at compile time, and Osprey's exhaustive `match` catches any unhandled command in the app.
- Data flow is strictly unidirectional (Elm / `Signal<T>` model): the app supplies `<Screen>Data` slices and handles `<Screen>Command` values via effects; a command never names a raw host capability, leaving the adapter in control.

## Bounded run-to-completion statecharts [UI-MARKUP-STATES] [UI-MACHINE-LAYERS] [UI-MACHINE-WHEN]

Each `states <layer>` block compiles to a typed `MachineLayer` obeying bounded run-to-completion (RTC) statechart semantics (Harel & Naamad STATEMATE / W3C SCXML):

- Parallel `states` layers run concurrently; each holds one active state starting at `initial <state>`.
- **Macrostep / microstep settlement:** On any input change or trigger, `Machines::settle` runs:
  1. For each layer in document order, the first transition whose `from` is the current state (or `*`, unless the target is already current) and whose `when` holds moves the layer to `to`, collecting the exited state's `exit` commands and entered state's `enter` commands in order.
  2. Triggers clear after microstep 1, so one trigger fires at most one transition per layer.
  3. Step 1 repeats until no transition fires. More than 32 rounds is reported as a fault rather than spun.
  4. In `@osprey/markup`, `States::settleWith` settles a parsed screen this way from the application's values. `States::settle` takes no values, so it never takes a transition that has a `when`.
- **Closed conditions (`[UI-MACHINE-WHEN]`):** `eq`, `ne`, `lt`, `gt` (`lt`/`gt` on numbers only; never true for an unset optional), `is some` / `is none`, `on <trigger>` (trigger fired in this macrostep), `<layer> in [<states>]`, and boolean connectives `and`, `or`, `not`. A quoted literal is always text, and an unclosed quote is `E-WHEN`. A condition is checked against the contract when the screen compiles: an unknown operator, connective, trigger form or state is `E-WHEN`, a name the contract does not declare is `E-CONTRACT-FIELD`, and a value of another type than its field, or `is some` / `is none` on a field that is not `optional`, is `E-CONTRACT-TYPE`. The trigger of `on <trigger>` must be a `trigger` field, a command or the trigger of one of the screen's state changes, else it is `E-CONTRACT-FIELD`. A state change's own trigger may be introduced without declaring it in `data`, unless a non-`trigger` data field already holds that name: a state change's trigger or a command sharing a name with a non-`trigger` data field is `E-CONTRACT-TYPE`.
- **Interpolated transitions and numeric blend states (Rive parity):** A transition may declare `ease @motion.<token>` (referencing a DTCG duration + cubic-bezier / spring token) so hosts smoothly interpolate animated numeric/colour properties between state poses without application code; a `blend <name> by <number>` state interpolates linearly across keyed poses driven by a numeric input (e.g. hover, scroll, or audio level). All motion honours platform reduced-motion preferences by snapping duration to 0.
- **Static statechart checks:** The checker rejects unreachable states, undefined state or layer names, dead transition branches, and statically detectable guardless microstep cycles.

## Single-pass box layout, controls and formatters [UI-MARKUP-LAYOUT] [UI-MACHINE-VIEW]

Responsive screens use a single-pass compositional box layout model aligned to W3C CSS Flexbox 1, CSS Grid 2, Taffy, SwiftUI `Layout`, Flutter constraints and Jetpack Compose — rejecting Cassowary-style linear constraint solvers:

- **Layout containers:**
  - `stack`: `direction: row | column`, `gap: @token`, `padding: @token`, `align: start | center | end | space-between`, `cross: stretch | start | center | end`, `width`/`height: hug | fill | <points>`.
  - `grid`: `columns: [fill | hug | <points>, ...]`, `gap: @token`, `padding: @token`, `align`, `cross`.
- **Component vocabulary (`[UI-MACHINE-VIEW]`):** `stack`, `grid`, `text`, `label`, `badge`, `button`, `picker`, `toggle`, `meter`, `progress`, `image`, `spacer`, `divider`, `framed`, `scene`, `empty`, `screen`, `split`, `aside`, `tabs`, `disclosure`, `dialog`, `alert`, `rows`. Every node may carry `when: <condition>` (omitting the node and its subtree when false); controls carry `enabled: <condition>` and `on <event> -> <command>` (or `set` + `fire` levers on internal state inputs). A `button` is `variant: prominent` unless it names `plain`, `destructive` or `filled`. A bare word that `variant`, `tone` or `style` does not have is `E-ATTR-WORD`, never the default look.
- **Keyed repetition:** Lists use `each <item> in <list> key <selector>` (e.g. `each r in receivers key .key`), compiling to keyed `Ui::rows` or repeated templates so native hosts preserve focus, selection and scroll offset while design tools edit one row prototype.
- **Closed built-in formatters:** Typed replacements for legacy `{{x|filter}}` strings — `fit <n>` (truncate with ellipsis at `n` chars), `clock` (`mm:ss`), `percent` (whole percentage), `short` (number without trailing `.0`), `fixed <digits> [scale offset]`, `expo <digits> <min> <max>` (exponential frequency/parameter sweep), `count <step> <pad>` (list length × step + pad), `over <total> <span_> <offset>`, and `scale <factor> <offset>`.
- **Bindings and regions:** Each control compiles to `@osprey/native`'s ordinary typed binding, preserving ordinals, staleness and kind checks ([UI-EVENTS]); top-level children remain keyed regions driven by `Signal<T>` slices so every host draws them unchanged ([UI-MARKUP-HOSTS]).

## Design tokens and skins [UI-MARKUP-TOKENS] [UI-MACHINE-SKINS]

- Colours, spacing, radii, typography and motion come from W3C DTCG 2025.10 JSON (`$value`, `$type`) with semantic aliasing (`{primitive.token}`) and the DTCG Resolver Module for theme/skin contexts (light, dark, high-contrast, named skins).
- Every `@token` reference in `.screen` is resolved and type-checked at compile time against the DTCG schema (e.g. passing `@color.*` to `gap:` is a compile error).
- A skin without a canvas changes only tokens and motion, never layout, controls or labels. Swapping `skin` preserves every input and state; an unknown skin falls back to the first declared skin and sets `skinFault` ([UI-MACHINE-SKINS]).

## Canvas skins, dragging, repetition and menus [UI-MARKUP-CANVAS] [UI-MACHINE-CANVAS] [UI-MACHINE-DRAG] [UI-MACHINE-EACH] [UI-MACHINE-MENU]

Free-positioned artboards (such as Perception's audio deck or Casting's turntable) live inside `skin <name> { canvas #id (width, height, zoom) { ... } }`. When a canvas skin is active, the view renders as one `Scene` in artboard units at `zoom` window pixels per unit (`zoom: 0` fits the whole canvas to the window; fixed `zoom` grows the scene with `viewWidth`/`viewHeight` and non-negative `spareWidth`/`spareHeight` so edge-pinned elements track the right and bottom edges).

- **Declarative edge pinning:** `w: fill` / `h: fill` expand by `spareWidth` / `spareHeight`, and `right: <n>` / `bottom: <n>` anchor to trailing/bottom edges by compiling to `spareWidth` / `spareHeight` offsets — zero raw arithmetic strings in markup.
- **Canvas primitives (`[UI-MACHINE-CANVAS]`):**

| Primitive | Members |
| --- | --- |
| `sprite` | `index` (atlas path relative to assets), `x`, `y`, `w`, `h`, `angle`, `alpha`, `depth` |
| `text` | `text`, `x`, `y`, `size`, `colour`, `anchor` (`0` left / `1` centre / `2` right), `weight`, `depth` |
| `rounded` | `x`, `y`, `w`, `h`, `radius`, `fill` / `colour`, `alpha`, `depth`, optional `stroke` |
| `triangle` | `x`, `y`, `w`, `h`, `fill`, `alpha`, `depth` |
| `disc` | `x`, `y`, `radius`, `fill`, `alpha`, `depth` |
| `turned` | `x`, `y`, `w`, `h`, `angle`, `turn`, `fill`, `alpha`, `depth` (rotated sprite, e.g. spinning disc) |
| `polyline` | `points`, `stroke`, `colour`, `alpha`, `depth` |
| `cable` | `points` (`[end1, end2]`), `stroke`, `colour`, `depth`, optional `dash` and arrow `size` (auto-oriented curve with midpoint arrow) |

- **Hit areas, sliders and dragging (`[UI-MACHINE-DRAG]`):** Interactive canvas elements are `area` (bounds, `when`, `role`, `label`, `on`) or `slider` (`set`, `min`, `max`, `fire`, `of`). A pointer press grips the first live listener in document order; release acts once on the listener under it. A `drag (x, y)` listener enters drag mode once the pointer moves >4 scene units from press (moving both coordinates with the pointer; release leaves them without firing a click, while ≤4 units remains a click). Sliders track continuously while held and fire once on release. `Canvases::holding` and `Canvases::sliding` expose active pointer holds to the adapter.
- **Repeated canvas stamps (`[UI-MACHINE-EACH]`):** `each <item> in <list> key <selector> (dx, dy)` stamps a primitive or listener once per item, offsetting `(x, y)` by `index × dx` and `index × dy` and binding `.key`, `.label`, `.index`.
- **Menus (`[UI-MACHINE-MENU]`):** Dropdown menus use a dedicated `states menu` layer (`closed` plus one state per open menu). Popup listeners toggle their menu; repeated `menuitem` listeners set the selection and fire a choose command that also returns `menu` to `closed`; a full-canvas backdrop `area` with `role: none` placed after the menu rows in document order fires `dismiss` whenever `menu` is open.

## Accessibility by construction [UI-MARKUP-A11Y] [UI-MACHINE-A11Y]

Accessibility is enforced at compile time against W3C WAI-ARIA 1.2, ARIA APG and WCAG 2.2, and preserved end-to-end at run time:

- **Compile-time rules:** Every interactive control and canvas `area`/`slider` declares a closed WAI-ARIA 1.2 role (`button`, `switch`, `combobox`, `slider`, `tab`, `menuitem`, `dialog`, `alert`, `textbox`, `link`, or `none` solely for redundant backdrop dismiss hit areas) and a statically non-empty, disambiguated `label` (`Semantics::unclear` is always empty). Status indicators (`badge`, `meter`, `alert`) always pair colour with text or a symbol (WCAG 2.2 SC 1.4.1). Fixed-size controls and canvas hit areas must meet WCAG 2.2 SC 2.5.8 minimum target size (≥24×24 pt) and have no unguarded overlap on the same canvas plane.
- **Runtime semantics & assistive tech projection (`[UI-MACHINE-A11Y]`):** `Canvases::semantics` builds the typed `Accessible` tree in hit order for all live non-`none` listeners (`accessRole`, `accessLabel`, bounds, slider `accessValue`, `movable` flag for draggable elements), and `Canvases::act (machine, label, fraction)` drives it identically to a screen reader or agent. `Ui::described` attaches the tree to the scene as accessible-element rows (code 22). FerroUI/GPUI projects them through AccessKit (`NSAccessibility` on macOS, UI Automation on Windows, AT-SPI on Linux); WinUI overlays invisible `Button`/`Slider` elements with automation names (`Scenery.cs`); SwiftUI, Android and Web project native semantics directly. Assistive `Click` and `SetValue`/`Increment`/`Decrement` (1/20th range per step, clamped) route through the exact same pointer/input pipeline so an app cannot distinguish a screen reader or agent from a hand. Drags (`movable`) are exposed via `Semantics` and `drag` self-test steps where platform a11y APIs lack drag actions.

## Code generation and wire format [UI-MARKUP-CODEGEN] [UI-MARKUP-WIRE]

- **Build-time codegen (`[UI-MARKUP-CODEGEN]`):** `osprey-markup` validates `.screen` + DTCG tokens + typeDiagram contract and emits a typed Osprey module exporting `<Screen>Data`, `<Screen>Command`, and `<Screen>::machine` (typed `MachineLayer`, `Template`, `Skin` records).
- **Binary screen pack (`[UI-MARKUP-WIRE]`):** For live preview, hot reload and external skin distribution (Osprey's `.riv`), the same validated records serialize through a [typeDiagram](https://typediagram.dev/docs/language-reference.html) schema into canonical, versioned [tdbin](https://typediagram.dev/docs/tdbin.html) (`schema_major`, `schema_minor`, fingerprint, typed property table). Incompatible major versions are refused explicitly; `@osprey/native` reads packs exclusively through generated typed codecs.

## Platform lifecycle and opened files [UI-MARKUP-RUNTIME] [UI-MACHINE-OPEN]

A file the OS asks the application to open (Finder, document association) arrives as lifecycle phase `open:<path>` (collected via `on_open_urls` on desktop hosts and delivered on the next frame); the app's adapter decides how to handle it.

## Headless testing and cross-host self-tests [UI-MARKUP-TEST] [UI-MACHINE-TEST] [UI-MACHINE-SELF-TEST]

- **Host-free `@osprey/uitest` (`[UI-MACHINE-TEST]`):** Because a compiled screen is typed data, tests drive it without a window: answer adapter effects with doubles, deliver typed host events (`[NATIVE-SHM-EVENT]`) through `ui::Hosting::event` via `Drive`, inspect rendered `Control` records, lettering and requests via `Read::seen` / `Views`, and drive canvas controls strictly by accessible label via `Semantics`. Reference suite: `src/osprey/examples/casting/test/main.ospml`.
- **Cross-host `self-test.json` (`[UI-MACHINE-SELF-TEST]`):** Every app keeps one accessibility-driven `self-test.json` beside it using semantic steps only — `wait`, `gone`, `invoke`, `set`, `drag`, `toggle`, `choose`, `type`, `key`, `frames`, `sleep`, `shot`, plus SwiftUI `panel: cancel` and selection-group steps (`select`, `selected`, `selected-contains`, `copy`, `click`, `select-all`). No step accepts raw screen coordinates. The same script runs headlessly (`--self-test <script> <records> --headless`) and in real windows across FerroUI, SwiftUI, WinUI and Web. Every `shot` writes `<name>.access.txt`, and every failure prints the live accessibility tree one element per line.

## Reference applications [UI-MARKUP-APPS] [UI-MACHINE-FLOW] [UI-MACHINE-FLOW-SKINS] [UI-MACHINE-FLOW-SYNTH]

- **Casting (`src/osprey/examples/casting`):** Reference media player pairing a responsive native view with canvas skins and an `@osprey/chromecast` effect adapter.
- **Signal Flow (`@osprey/signal-flow`, `[UI-MACHINE-FLOW]`):** Five-node signal-flow graph editor (control, source, process, output, monitor) with three signal connections, one modulation connection, bypass switches, 0–1 parameters, inspector selection and undo/redo (`flow.record`, `flow.undo`, `flow.redo`), reporting `level`, `delivered`, `monitored`, per-node health (`Healthy`, `Degraded`, `Offline`, `Bypassed`) and `canUndo`/`canRedo`.
- **Signal Flow skins (`[UI-MACHINE-FLOW-SKINS]`):** Four canvas skins — Topology, Notation, Paper and Perception — generated into `.screen` markup from `src/osprey/packages/signal_flow/design/` by `scripts/packages/signal-flow-skins/build.py`. In Perception, nodes are draggable sprites over a tiled grid with `cable` connections following `<role>X`/`<role>Y` offsets, and skin switches preserve all inputs, states and undo history.
- **Perception keyboard deck (`[UI-MACHINE-FLOW-SYNTH]`):** Two octaves (C3–B4) drawn under the graph when `keys == 1`, firing `strike` / `synth.strike` for Flow while [Perception](https://nimblesite.github.io/perception/) leaves the deck undrawn and routes live MIDI directly to track patches ([DAW-MIDI]).

## Static checks [UI-MARKUP-VERIFY]

Nothing here is formally proved. The checker (`Checks::run`) runs the checks below on each `.screen` document it is given, and codegen refuses a document that fails one. The package's tests run every check on fixed passing and failing documents in CI. A proof that any of these holds for every document is open work ([plan](../../plans/developer-tools.md)).

1. **Names and types:** every data field, command, formatter, token and state reference resolves to its exact type.
2. **Accessibility and layout (Cassius/VizAssert-inspired):** every live control/area has a valid role and unique non-empty label; canvas hit areas meet ≥24×24 pt target size and have no unguarded overlap; responsive box containers never create circular `fill`-inside-`hug` sizing.
3. **Statecharts:** every state is reachable from `initial`; no guardless microstep cycle exists. Settlement stops within 32 rounds because the settle loop counts its rounds, not because termination is proved.
4. **One lens round trip:** on the document being checked, writing back no edits returns the source byte for byte, and setting then removing one scratch `@design.*` attribute on the first root reads back and leaves a source that prints as it parses. That is one round trip on one document: GetPut, PutGet and Retentiveness are not checked for arbitrary edits.

## Tooling and Osprey UI Designer [UI-MARKUP-TOOLING]

- **Osprey UI Designer (our visual editor product):** An Osprey application compiled to **Osprey WASM inside VS Code (`osprey` VSIX)** that opens `.screen` + DTCG token files directly for live **two-way editing** (`Edit → Markup → Osprey Native Code` and `Markup → Edit`): visual layout & canvas manipulation, DTCG token picker, Rive-style state-machine & blend editor, live interactive preview using `tdbin` screen packs, and lossless CST write-back with full undo/redo.
- **LSP:** Diagnostics with dual-side spans (markup + contract), token/field/command completion, hover showing resolved DTCG values and types, go-to-definition to the typeDiagram contract, and `osprey-markup fmt`.
- **Live preview:** Watches `.screen` and DTCG files, recompiles to a `tdbin` screen pack in milliseconds, and hot-reloads both the Osprey UI Designer canvas and standalone app preview windows without rebuilding app code.
- **Later (non-priority):** Optional Figma plugin speaking the same `#id` structured edits over the shared retentive lens once Osprey UI Designer ships.

## Migration and JSON removal [UI-MARKUP-MIGRATION]

The legacy JSON document format (`[UI-MACHINE-DOC]`) is retired and deleted with no compatibility layer or dual JSON/markup runtime mode:

1. Convert all existing `.machine.json` files (Casting, `@osprey/signal-flow`, Perception skins) and skin generator scripts (`scripts/packages/signal-flow-skins/build.py`) to emit `.screen` files.
2. Encode mathematics nodes (`src/osprey/packages/native/src/math.ospml`) straight to typed told records and delete `jsonAsTold` in `src/osprey/packages/native/src/told.ospml`.
3. Delete `src/osprey/packages/native/src/machine_doc.ospml`, delete all `.machine.json` files, and remove `@osprey/json` from `src/osprey/packages/native/osprey.toml`.
4. Verify every app and `@osprey/uitest` suite passes unchanged on the compiled typed records across all hosts.

## Normative references

- **Bidirectional lenses & CSTs:** Foster et al., *Combinators for Bidirectional Tree Transformations*, TOPLAS 2007 ([doi:10.1145/1232420.1232424](https://doi.org/10.1145/1232420.1232424)); Zhu et al., *Retentive Lenses*, 2020 ([doi:10.48550/arXiv.2001.02031](https://doi.org/10.48550/arXiv.2001.02031)); Chugh et al., PLDI 2016 ([doi:10.1145/2908080.2908103](https://doi.org/10.1145/2908080.2908103)); Hempel et al., UIST 2019 ([doi:10.1145/3332165.3347925](https://doi.org/10.1145/3332165.3347925)); Lippert, [Roslyn Red-Green Trees](https://ericlippert.com/2012/06/08/red-green-trees/); [`rowan`](https://github.com/rust-analyzer/rowan).
- **Statecharts & reactive UI:** Harel, SCP 1987 ([doi:10.1016/0167-6423(87)90035-9](https://doi.org/10.1016/0167-6423(87)90035-9)); Harel & Naamad, TOSEM 1996 ([doi:10.1145/235321.235322](https://doi.org/10.1145/235321.235322)); [W3C SCXML](https://www.w3.org/TR/2015/REC-scxml-20150901/); Czaplicki & Chong, PLDI 2013 ([doi:10.1145/2491956.2462161](https://doi.org/10.1145/2491956.2462161)).
- **Layout & layout verification:** Badros et al., TOCHI 2001 ([doi:10.1145/504704.504705](https://doi.org/10.1145/504704.504705)); [W3C CSS Flexbox 1](https://www.w3.org/TR/css-flexbox-1/); [W3C CSS Grid 2](https://www.w3.org/TR/css-grid-2/); [Taffy](https://github.com/DioxusLabs/taffy); Panchekha et al., PLDI 2018 ([doi:10.1145/3192366.3192407](https://doi.org/10.1145/3192366.3192407)).
- **Tokens & accessibility:** [W3C DTCG Format 2025.10](https://www.w3.org/community/reports/design-tokens/CG-FINAL-format-20251028/); [W3C DTCG Resolver 2025.10](https://www.w3.org/community/reports/design-tokens/CG-FINAL-resolver-20251028/); [W3C WAI-ARIA 1.2](https://www.w3.org/TR/wai-aria-1.2/); [W3C ARIA APG](https://www.w3.org/WAI/ARIA/apg/); [W3C WCAG 2.2](https://www.w3.org/TR/WCAG22/); [AccessKit](https://github.com/AccessKit/accesskit).
