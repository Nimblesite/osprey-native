# Osprey markup for native screens: research

Research · 6 December 2026 · [UI-MARKUP-RESEARCH]

This report gathers the material for the Osprey markup language. In it, a person defines an application's screens and connects them to data sources and commands, and the app works with no glue code. The markup keeps the design apart from the code and compiles to strongly typed Osprey Native code, not to something looked up by reflection at run time. Crucially, the same `.screen` files power **our own Osprey UI Designer** with true **two-way editing**: visual edits write clean markup that compiles to Osprey Native code (`Edit → Markup → Osprey Native Code`), and hand or AI edits to the markup redraw live in the designer (`Markup → Edit`) — solving the one-way wall that breaks Figma and Penpot workflows.

UI machines ([UI-MACHINE]) were modelled on Rive and are the starting point for the implementation. What has to change is where they live: Osprey Native's core is typed records only, and the JSON edge that grew inside it moves out into the markup implementation. The report covers Rive's model, what carries over from UI machines, the JSON code that moves, the comparable systems, and a first sketch of the direction.

## The goal

```mermaid
flowchart LR
    D[Osprey UI Designer: our visual editor] <-->|two-way edit via retentive lens| M[.screen markup files]
    H[Code editor / hand edits] <--> M
    M -->|markup compiler: check and generate| G[Typed Osprey Native code per screen]
    S[Data sources: the app's records and effects] --> G
    G -->|commands| C[The app's command handlers]
    G --> N[Typed machine records → Node tree → every host]
```

1. **Screens are markup.** Layout, components, styles, text, states and accessibility live in `.screen` markup files.
2. **Connections are declared, not coded.** A screen names the data it shows and the commands it raises; the app supplies a value of the generated data type and handles the generated command type.
3. **No reflection, no JSON in the core.** The markup compiler checks every name against the app's types and emits typed Osprey Native code. A misspelt field or command is a compile error.
4. **True declarative UI.** A screen is a function of its data and its state machines. Data binding is not required: data flows in, commands flow out.
5. **True two-way editing in our own UI Designer.** Unlike Figma (one-way handoff/plugins), our own Osprey UI Designer edits the live `.screen` file directly (`Edit → Markup → Osprey Native Code`, `Markup → Edit`) without destroying hand edits or developer bindings.

## Rive: the model to follow

[Rive](https://rive.app) is the closest design to this goal, and UI machines already borrowed from it. Its parts map almost one to one onto what Osprey needs.

| Rive | What it is | Osprey equivalent |
| --- | --- | --- |
| Artboard | A sized canvas holding a tree of shapes, text, images and nested artboards | A screen or a canvas skin |
| Component (nested artboard) | A reusable artboard placed inside another, with its own state machine and data | A reusable screen part |
| Layouts | Responsive rows, columns, hug and fill, reflowing on resize | `stack` and `grid` in the `Ui` vocabulary |
| State machine | Parallel layers of states and transitions, with conditions on inputs | UI machine layers ([UI-MACHINE-LAYERS]) |
| Listeners | Hit areas inside the design that react to pointer events and set values or fire triggers | UI machine listeners and `on` levers |
| View model and data binding | A typed set of properties (number, string, boolean, colour, enum, list, trigger, nested view model) that the design binds to and that code reads and writes. It replaces state machine inputs and events | The screen's typed `data` and `commands` contract |
| `.riv` runtime file | The compact binary the editor exports and every runtime plays | A compiled screen pack in tdbin |
| Scripting (Luau, January 2026) | Scripts inside the design for layouts, components and logic | Deliberately not copied: logic stays in Osprey |

What makes Rive work, and what to take from it:

- **One design, every runtime.** The same `.riv` file plays on the web, iOS, Android, Flutter, Unity and native C++, with the same state machines. That is the promise Osprey Native makes for hosts, and UI machines already reach every host through the `Node` tree.
- **State machines are part of the design.** Designers author interactive behaviour (hover, pressed, loading, open menus) without code. The app only feeds values in and reacts to values out. UI machines follow the same split: entered states raise requests and an adapter answers them.
- **A typed contract between design and code.** Rive's view models are explicitly "a shared language for designers and developers". The designer binds properties in the design and the developer sets the same typed properties at run time. Osprey goes one step further: Rive runtimes reach properties by name (`instance.number("progress")`), which only fails at run time. Osprey's markup compiler generates the accessors, so a renamed property breaks the build instead.
- **A versioned binary runtime format.** A `.riv` file is little-endian, starts with the `RIVE` fingerprint, a major and minor version and a file ID, then a table of contents mapping property keys to backing types. Every object is a type key followed by property key and value pairs. Property keys are unique across all types (key 13 is always a node's X), so a runtime skips properties it does not know by their backing type, and an older runtime reads a newer file of the same major version. A different major version is refused outright. Osprey's equivalent is a [typeDiagram](https://typediagram.dev/docs/language-reference.html) model of the machine records with [tdbin](https://typediagram.dev/docs/tdbin.html) as the wire format: typed, versioned and generated, never hand-parsed.

Where Osprey differs from Rive:

- **Source of truth.** Rive's editor file is proprietary and designer-owned, and the `.riv` export only flows one way. For Osprey the text markup is the source, which is what allows two-way editing and code review.
- **No embedded scripting.** Rive added Luau scripting in January 2026. Osprey's markup holds no code; behaviour belongs to the app's Osprey code, behind the command contract, where the compiler and the proof kernel can check it.

## UI machines: the basis

UI machines ([docs/specs/platforms/UiMarkup.md](../specs/platforms/UiMarkup.md)) already provide most of what the markup needs at run time:

- **Typed records.** `document.ospml` defines `Value`, `Condition`, `MachineLayer`, `Template`, `Stamp`, `Area` and `Skin`. `ui::Machines` settles them, `ui::Templates` and `ui::Canvases` render them, and `Tell::walk` sends the resulting `Node` tree to every host as view and scene rows.
- **Rive's structure.** UI machines have typed inputs (`bool`, `number`, `text`, `trigger`, `list`), parallel layers with transitions and conditions, listeners with `on` levers, `each` repetition, skins and canvas skins, and dragging.
- **Accessibility enforced at load time.** Every listener has a `role` and a `label`, and `@osprey/uitest` drives a machine through its accessibility tree ([UI-MACHINE-A11Y], [UI-MACHINE-TEST]).
- **Requests instead of callbacks.** An entered state raises a named request, and the app's adapter answers it by setting inputs.

The markup implementation keeps these records and the interpreter. It replaces JSON as the authoring format with markup, and the name-matched inputs and requests with a compiled, typed contract.

## JSON code that moves out of the core

Osprey Native's core (`@osprey/native`) is a strongly typed system: records in, `Node` trees and rows out. Any JSON in it is out of place and moves into the markup implementation, which owns parsing, checking and interchange formats. Today that code is:

| Where | What it does | Where it goes |
| --- | --- | --- |
| `src/osprey/packages/native/src/machine_doc.ospml` (403 lines) | `MachineDocs::load` checks a `.machine.json` document and decodes it into the typed records, and encodes machine state back to JSON for signal comparison | Markup implementation: replaced by the markup parser and checker, with any JSON reading kept only as a migration importer there. State comparison works on the typed records |
| `src/osprey/packages/native/src/math.ospml` | `Maths::encode` builds a `JsonObject` tree for mathematics nodes | Core: encode straight to typed told records |
| `src/osprey/packages/native/src/told.ospml` (`jsonAsTold`) | Converts that JSON tree into told records | Deleted once `Maths::encode` produces told records directly |
| `src/osprey/packages/native/osprey.toml` | Depends on `@osprey/json` | The dependency leaves the core |
| `.machine.json` files in apps and packages (casting, signal-flow skins) | Hand-written and generated machine documents | Converted to markup; generators such as `signal-flow-skins/build.py` emit markup |

When this is done, nothing in `@osprey/native` reads or writes JSON. The typed machine records are the boundary, and the markup implementation is just one producer of them; another is an app that builds them in Osprey directly.

## Requirements

| ID | Requirement |
| --- | --- |
| [UI-MARKUP-SEPARATE] | Screen structure, style, copy, states and accessibility live only in markup; code holds only data and behaviour |
| [UI-MARKUP-TYPED-CORE] | `@osprey/native` takes typed records only; parsing, JSON and interchange formats live in the markup implementation |
| [UI-MARKUP-CODEGEN] | The markup compiles to typed Osprey at build time; no lookup by name at run time, no reflection |
| [UI-MARKUP-CONTRACT] | Each screen declares its data and commands as types, like a Rive view model; a mismatch with the app is a compile error naming both sides |
| [UI-MARKUP-NO-CODE] | Markup has no scripts, URLs or general expressions: only literals, references to declared data, conditions and a fixed set of formatters |
| [UI-MARKUP-ROUNDTRIP] | Parsing then printing uses a lossless red-green CST and a retentive lens (GetPut, PutGet, Retentiveness): untouched comments, formatting, order and developer-owned attributes survive round-trips, every element has a stable ID, and one canonical formatter keeps design-tool writes to minimal diffs |
| [UI-MARKUP-LAYOUT] | Responsive screens use single-pass compositional box layout (`stack` and `grid` with `hug`/`fill`/fixed sizing aligned to CSS Flexbox 1 / Grid 2); free-positioned artboards use canvas skins with declarative edge pins (`right`/`bottom`/`fill`) compiling to `spareWidth`/`spareHeight` |
| [UI-MARKUP-STATES] | State layers obey bounded run-to-completion (RTC) statechart semantics (deterministic document-order priority, single-trigger consumption per macrostep, explicit entry/exit actions, 32-round cap) |
| [UI-MARKUP-A11Y] | Every interactive element carries a closed WAI-ARIA 1.2 role and non-empty label, keyboard interaction matches ARIA APG patterns, and static checks enforce WCAG 2.2 minimum target size (24×24 pt) and non-overlapping canvas hit areas |
| [UI-MARKUP-HOSTS] | The output is the existing typed machine records and `Node` tree, so every host draws it unchanged |
| [UI-MARKUP-TOKENS] | Colours, spacing, type and motion come from design tokens in the W3C DTCG 2025.10 format, shared with the design tool |
| [UI-MARKUP-WIRE] | A compiled screen pack, Osprey's `.riv`, is the typeDiagram machine model in tdbin, versioned like Rive's format |
| [UI-MARKUP-VERIFY] | The checker runs static checks on each document (reference resolution, labelled controls, statechart reachability and microstep cycles, accessible layout rules) and one lens round trip. They are tested, not proved: stating them as properties for Osprey's proof kernel is open work |
| [UI-MARKUP-TOOLING] | The LSP reports diagnostics, completion and hover for markup, and a live preview redraws on save |

## Peer-reviewed HCI/PL foundations and formal standards

Industry tools show what ships today; peer-reviewed programming-languages and HCI literature explains *why* previous markup and round-trip tools failed, and sets the formal invariants Osprey's spec ([UiMarkup.md](../specs/platforms/UiMarkup.md)) enforces.

### 1. Bidirectional lenses, retentiveness and lossless CSTs

- **Well-behaved lenses (Foster et al., TOPLAS 2007).** A bidirectional sync between text markup (`S`) and a design-tool view (`V`) is a lens `(get : S -> V, put : V × S -> S)` satisfying **GetPut** (`put (get s) s = s` — opening and saving without edits produces zero diff) and **PutGet** (`get (put v s) = v` — what the designer wrote is exactly what reads back).
- **Retentive lenses (Zhu, Yang, Ko & Hu, 2020).** Classic lenses guarantee nothing about untouched regions of `S`; a naive printer silently drops comments, reorders attributes or strips developer bindings. Retentive lenses add **provenance links** tying each node in `V` to its concrete source span so unchanged subtrees retain their exact source tokens. In Osprey markup, stable element IDs (`#play`) provide the provenance links, and partitioning attributes into designer-owned vs developer-owned forms a complement lens that never destroys developer bindings.
- **Direct manipulation and expression ambiguity (Chugh et al., PLDI 2016; Mayer et al., OOPSLA 2018; Hempel et al., UIST 2019; Lubin et al., ICFP 2020).** The Sketch-n-Sketch and live bidirectional evaluation line of work proved that once a markup file contains arbitrary expressions (e.g. `x: a + b * 2`), dragging an element in a visual editor creates an under-determined inverse problem — the tool has to guess which operand to mutate. Banning general expressions (`[UI-MARKUP-NO-CODE]`) makes every visual edit deterministic: dragging updates a literal, rebinds a `@token`, or edits a declarative constraint (`right`, `bottom`, `fill`), never an arbitrary formula.
- **Lossless Concrete Syntax Trees (Lippert, 2012; rust-analyzer `rowan`).** Storing trivia (whitespace, comments, trailing commas) inside immutable red-green CST nodes allows incremental LSP reparsing and minimal text-range edits during design-tool round-trips, avoiding destructive AST re-serialization.

### 2. Statechart semantics and unidirectional reactive UI

- **Formal statecharts and step semantics (Harel, 1987; Harel & Naamad, TOSEM 1996; W3C SCXML, 2015).** Harel introduced orthogonal (parallel) regions, guarded transitions and entry/exit actions; Harel & Naamad's STATEMATE semantics and the W3C SCXML Recommendation formalized **run-to-completion (RTC)** macrosteps composed of deterministic microsteps, conflict resolution priority, and event-consumption rules. Osprey's `Machines::settle` adopts bounded RTC (document-order priority, triggers cleared after microstep 1, 32-round fault cap), and the markup checker checks that no guardless microstep cycle exists and every declared state is reachable.
- **Unidirectional reactive dataflow (Czaplicki & Chong, PLDI 2013).** Elm's GUI FRP model showed that strict unidirectional flow (state in, typed messages out) eliminates cyclic observer glitches. Combining unidirectional screen contracts (`data` in, `commands` out) with Osprey's compiler-derived `Signal<T>` keyed regions gives fine-grained redraws with no manual subscription bookkeeping.

### 3. Compositional box layout vs linear constraints and layout verification

- **Why compositional box layout won over linear constraint solvers (Badros, Borning & Stuckey, TOCHI 2001 vs W3C CSS Flexbox 1 / Grid 2, SwiftUI `Layout`, Flutter constraints, Jetpack Compose, Taffy).** Cassowary (TOCHI 2001, later used in Apple Auto Layout) solves arbitrary linear inequalities across a view hierarchy, which introduces under-/over-constrained ambiguity, brittle constraint priorities, and poor scalability on dynamic trees. Every modern cross-platform layout engine — W3C CSS Flexbox 1 & Grid 2 (implemented natively by Taffy), SwiftUI's proposal/response `Layout`, Flutter's single-pass constraints-down/sizes-up model, and Jetpack Compose's single-measure rule — converged on **single-pass compositional box layout**. Osprey's `stack` and `grid` with `hug`/`fill`/fixed sizing target that common intersection, giving our UI Designer a direct visual layout model that compiles cleanly to every native host.
- **Formal verification of accessible layout (Panchekha et al., PLDI 2018).** Cassius/VizAssert proved that box-layout semantics can be verified formally against accessibility predicates — catching overlapping text, off-screen clipping, and failed reflow before deployment. Because Osprey markup restricts layout to a closed box/canvas vocabulary without scripts, the checker and proof kernel can verify static layout invariants (non-overlapping hit areas on canvas skins, WCAG 2.2 minimum target sizes, and viewport reflow bounds) at compile time.

### 4. Accessibility by construction

- **W3C WAI-ARIA 1.2, ARIA APG and WCAG 2.2.** Interactive markup primitives map to closed WAI-ARIA 1.2 roles (`button`, `switch`, `combobox`, `slider`, `tab`, `menuitem`, `dialog`, `alert`, `textbox`, `link`, plus `none` solely for redundant backdrop dismiss hit areas), inherit keyboard semantics from the ARIA Authoring Practices Guide (APG), and enforce WCAG 2.2 criteria at compile time: non-empty accessible names, no colour-only status indicators (SC 1.4.1), reflow without two-dimensional scrolling at narrow widths (SC 1.4.10), and minimum 24×24 pt pointer targets for interactive controls and canvas areas (SC 2.5.8). Every host projects those same semantics to native assistive technologies (AccessKit on FerroUI/GPUI, NSAccessibility on Apple, UI Automation on WinUI, Android AccessibilityNodeInfo, ARIA on Web).

## Other systems surveyed

| System | How markup reaches code | Data and events | Lesson |
| --- | --- | --- | --- |
| XAML (WPF, WinUI, MAUI) | Parsed at run time at first; later `x:Bind`, XamlC and compiled bindings generate code | `{Binding}` through reflection; `ICommand` | Proved designer/developer separation; reflection binding was the mistake every successor removed. Excluded here: XML namespaces, `x:` directives, markup extensions, dependency and attached properties, code-behind partial classes |
| Avalonia AXAML | XamlX compiles markup to IL | Compiled bindings with `x:DataType`, the default since Avalonia 12 | Compile-time binding works and turns typos into build errors |
| QML (Qt) | qmltc compiles types to C++; qmlsc compiles bindings | JavaScript binding expressions | Embedded scripts make full compilation partial; Qt calls its compilers internal tools with no compatibility guarantee |
| Slint | Compiled to Rust, C++ or JS, or interpreted for preview | Typed `in`/`out` properties and callbacks | The closest text-markup model. Its IDE design mode writes drag-and-drop and property edits back to the `.slint` source with undo, and Figma to Slint (since 1.10) maps Figma variables to Slint types |
| GNOME Blueprint | Compiles to GtkBuilder XML | Signals name handlers | A friendly language over a stable lower format, as markup is over the typed machine records |
| Android XML with View Binding | Inflated at run time; typed accessors generated | Generated bindings | Generated typed accessors replaced `findViewById` lookups |
| Apple Interface Builder | Archived objects loaded at run time | Outlets and actions connected by string | Tool-only files cause merge conflicts and silent breakage |
| SwiftUI, Jetpack Compose, Flutter | The code is the UI | State in, closures out | The right declarative model, but no separate artifact for a design tool to edit |

## Why external design tools fail at two-way editing (prior art)

| Tool | What it offers | Why it fails our goal |
| --- | --- | --- |
| Rive editor | Design, layouts, state machines and view models in one tool; exports `.riv` | Proprietary editor format; export is one way |
| Figma (Plugin API, Dev Mode, Code Connect) | Layers, auto layout, components and variables; Code Connect maps components to code | One-way handoff — never edits real source markup bidirectionally; external proprietary SaaS |
| Penpot | Open source; CSS-model flex and grid; plugin API, REST API, webhooks, MCP server | Separate design file format; plugin import/export cannot provide lossless two-way editing |
| Figma to Slint, Figma to Qt, Plasmic, Relay | Convert a design to code | One way; overwrites hand edits; Relay was reportedly sunset on 30 April 2025 |

Every external design tool either overwrites hand edits or stops at one-way export. True two-way editing (`Edit → Markup → Osprey Native Code` and `Markup → Edit`) only works when **our own Osprey UI Designer** and the code editor operate directly on **one `.screen` source file** through one lossless CST parser and retentive lens, as Slint's IDE design mode demonstrates. Design tokens use the W3C DTCG format, whose first stable version, 2025.10, was published on 28 October 2025 with a Resolver Module for contexts such as light and dark. UI machine skins become resolver contexts over one token set.

## A first sketch of the direction

The syntax and names in this section are placeholders for the spec to decide.

### A screen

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
    ready -> connecting on play when chosen is some
    connecting -> playing on started
    * -> failed when error is some
  }

  // Responsive layout: stack (row/column) and grid with hug/fill sizing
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

  // Optional free-positioned artboard skin (compiles to [UI-MACHINE-CANVAS])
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

- **The contract is the view model.** `data` and `commands` play the part of a Rive view model. They are declared in typeDiagram and generated from it, so the screen and the app import one definition.
- **States are Rive's state machine.** `states` blocks compile to `MachineLayer` records with the same settle rules UI machines have today.
- **Layout is declarative.** `stack` (`direction`, `align`, `cross`, `gap`, `padding`) and `grid` (`columns`) with `hug`/`fill` sizing give our UI Designer a compositional CSS-Flex/Grid-aligned layout model that compiles directly to `Node` trees. A `skin` with a `canvas` block handles free-positioned artboards, compiling `fill` and `right`/`bottom` edge pins to `spareWidth`/`spareHeight` offsets ([UI-MACHINE-CANVAS]).
- **Commands, not callbacks.** A control raises a typed command. The designer can move, restyle or replace the control without touching code.
- **Stable IDs** (`#title`) give the design tool and the compiler a permanent handle on each node.
- **Tokens by reference** (`@space.m`) name DTCG tokens.
- **No expressions.** `title | fit 30` and `chosen is some` come from a closed set of conditions and formatters, the typed successors of `{{x|filter}}`.

### Compiling

```mermaid
flowchart LR
    A[player.screen] --> P[Parser: lossless syntax tree]
    T[tokens.json in DTCG] --> K
    TD[Player contract in typeDiagram] --> K
    P --> K[Checker: names, types, roles, labels, tokens, states]
    K --> G[Generated Player module]
    K --> W[Screen pack: machine records in tdbin]
    G --> V["Player::machine : typed MachineLayer, Template, Skin records"]
    G --> C["PlayerCommand = Play | Pause | Seek of seconds | Choose of text"]
    V --> N[ui::Machines, ui::Templates → Node → Tell::walk → rows]
```

The generated module gives the app the screen's typed machine records, a `PlayerData` record and a closed `PlayerCommand` union. The app keeps `PlayerData` current from its data sources and handles each `PlayerCommand`, usually by performing an effect. Osprey's exhaustive `match` makes an unhandled command a compile error. The same records can be compiled into the app or loaded as a tdbin screen pack, Osprey's `.riv`, for live preview and hot reload. The core reads the pack through generated typed codecs, never JSON.

### Two-way Osprey UI Designer

```mermaid
sequenceDiagram
    participant D as Osprey UI Designer (our product)
    participant L as Retentive Lens & Lossless CST
    participant F as player.screen
    participant C as Osprey Native Compiler
    participant E as Code Editor
    F->>L: parse CST
    L-->>D: live node tree (#id, layout, tokens, states)
    D->>L: visual edit: move #play, set gap @space.l
    L->>F: minimal CST edit (preserves comments & bindings)
    F->>C: compile to typed Osprey Native code
    E->>F: hand edit: rename label or add command
    F->>L: reparse CST
    L-->>D: live canvas updates immediately
```

- **Our own native UI Designer — no Figma/Penpot plugins.** The designer is an Osprey Native application rendering the live screen directly with FerroUI, not a bridge to an external SaaS format.
- **One parser, CST and retentive lens**, shared by the UI Designer, the compiler and the LSP. Visual gestures emit structured `#id` edits through the lens and never overwrite raw text, so comments, formatting and developer-owned attributes survive.
- **True two-way loop.** `Edit → Markup → Osprey Native Code` compiles straight to typed `@osprey/native` code on every visual change; `Markup → Edit` updates the designer's canvas, inspector and state-machine graph instantaneously when `.screen` is edited in code.
- **Ownership by attribute.** Layout, style, copy and states are visually editable in the designer; `data`, `commands` and `on` handlers are shown as typed pills/connections in the inspector and never deleted by visual edits.

## Decisions carried into the spec and plan

All open design questions from this report are resolved in [docs/specs/platforms/UiMarkup.md](../specs/platforms/UiMarkup.md) (`[UI-MARKUP]`) and broken into an executable checklist in [docs/plans/developer-tools.md](../plans/developer-tools.md):

1. **Syntax ([UI-MARKUP-SYNTAX]).** Brace blocks (matching Slint, QML and Blueprint) with mandatory stable `#id` handles on every layout, control and canvas node so lossless CST edits and design-tool diffs never break on whitespace shifts.
2. **Home ([UI-MARKUP-CODEGEN]).** The parser, lossless CST, retentive lens, checker and emitter live in the markup compiler package/toolchain (`osprey-markup`, consumed by the LSP and build), while `@osprey/native` stays pure typed records with zero JSON dependencies.
3. **Migration ([UI-MARKUP-MIGRATION]).** Convert every `.machine.json` and skin generator to `.screen` markup, verify parity through `@osprey/uitest`, and delete `machine_doc.ospml`, `jsonAsTold`, and `@osprey/native`'s `@osprey/json` dependency immediately with no fallback mode.
4. **Formatters ([UI-MARKUP-NO-CODE]).** Closed, statically checked set of built-in formatters and conditions only — no arbitrary Osprey function escape hatch in markup — so bidirectional lenses and layout verification stay deterministic.
5. **Lists and identity ([UI-MARKUP-LAYOUT]).** Repeated items declare an explicit typed `key` selector (e.g. `each item in items key .id`) so hosts preserve focus and scroll and design tools edit one template prototype.
6. **Check order ([UI-MARKUP-VERIFY]).** Nothing is proved yet: these ship as static checks with tests, and a proof of each is open work, to be taken in this order: (a) reference & type resolution, (b) WAI-ARIA role/label + WCAG 2.2 target-size/non-overlap invariants, (c) bounded RTC statechart reachability and cycle-free termination, (d) retentive lens round-trip laws (GetPut, PutGet, Retentiveness).

## Sources

### Peer-reviewed HCI and programming-languages research

- Bidirectional lenses: J. Nathan Foster, Michael B. Greenwald, Jonathan T. Moore, Benjamin C. Pierce, Alan Schmitt, *Combinators for Bidirectional Tree Transformations: A Linguistic Approach to the View-Update Problem*, ACM TOPLAS 29(3), 2007, [doi:10.1145/1232420.1232424](https://doi.org/10.1145/1232420.1232424)
- Retentive lenses: Zirun Zhu, Zhixuan Yang, Hsiang-Shang Ko, Zhenjiang Hu, *Retentive Lenses*, 2020, [doi:10.48550/arXiv.2001.02031](https://doi.org/10.48550/arXiv.2001.02031)
- Sketch-n-Sketch and bidirectional evaluation: Ravi Chugh, Brian Hempel, Mitchell Spradlin, Jacob Albers, *Programmatic and Direct Manipulation, Together at Last*, PLDI 2016, [doi:10.1145/2908080.2908103](https://doi.org/10.1145/2908080.2908103); Mikaël Mayer, Viktor Kunčak, Ravi Chugh, *Bidirectional Evaluation with Direct Manipulation*, OOPSLA 2018, [doi:10.1145/3276497](https://doi.org/10.1145/3276497); Brian Hempel, Justin Lubin, Ravi Chugh, *Sketch-n-Sketch: Output-Directed Programming for SVG*, UIST 2019, [doi:10.1145/3332165.3347925](https://doi.org/10.1145/3332165.3347925); Justin Lubin, Nick Collins, Cyrus Omar, Ravi Chugh, *Program Sketching with Live Bidirectional Evaluation*, ICFP 2020, [doi:10.1145/3408991](https://doi.org/10.1145/3408991)
- Statecharts and step semantics: David Harel, *Statecharts: A Visual Formalism for Complex Systems*, Science of Computer Programming 8(3), 1987, [doi:10.1016/0167-6423(87)90035-9](https://doi.org/10.1016/0167-6423(87)90035-9); David Harel, Amnon Naamad, *The STATEMATE Semantics of Statecharts*, ACM TOSEM 5(4), 1996, [doi:10.1145/235321.235322](https://doi.org/10.1145/235321.235322)
- Unidirectional reactive GUIs: Evan Czaplicki, Stephen Chong, *Asynchronous Functional Reactive Programming for GUIs*, PLDI 2013, [doi:10.1145/2491956.2462161](https://doi.org/10.1145/2491956.2462161)
- Constraint-based layout vs box layout: Greg J. Badros, Alan Borning, Peter J. Stuckey, *The Cassowary Linear Arithmetic Constraint Solving Algorithm*, ACM TOCHI 8(4), 2001, [doi:10.1145/504704.504705](https://doi.org/10.1145/504704.504705)
- Formal layout verification: Pavel Panchekha, Adam T. Geller, Michael D. Ernst, Zachary Tatlock, Shoaib Kamil, *Verifying That Web Pages Have Accessible Layout*, PLDI 2018, [doi:10.1145/3192366.3192407](https://doi.org/10.1145/3192366.3192407)

### Formal web, layout, token and accessibility standards

- Statecharts: [W3C State Chart XML (SCXML) Recommendation](https://www.w3.org/TR/2015/REC-scxml-20150901/)
- Layout: [W3C CSS Flexible Box Layout Module Level 1](https://www.w3.org/TR/css-flexbox-1/), [W3C CSS Grid Layout Module Level 2](https://www.w3.org/TR/css-grid-2/), [Taffy layout engine](https://github.com/DioxusLabs/taffy)
- Accessibility: [W3C WAI-ARIA 1.2](https://www.w3.org/TR/wai-aria-1.2/), [W3C ARIA Authoring Practices Guide (APG)](https://www.w3.org/WAI/ARIA/apg/), [W3C WCAG 2.2](https://www.w3.org/TR/WCAG22/), [AccessKit](https://github.com/AccessKit/accesskit)
- Design tokens: [DTCG first stable version](https://w3.org/community/design-tokens/2025/10/28/design-tokens-specification-reaches-first-stable-version/), [Format Module 2025.10](https://www.w3.org/community/reports/design-tokens/CG-FINAL-format-20251028/), [Resolver Module 2025.10](https://www.w3.org/community/reports/design-tokens/CG-FINAL-resolver-20251028/)

### Compiler syntax trees and industry UI systems

- Lossless syntax trees: Eric Lippert, [Persistence, Facades and Roslyn's Red-Green Trees](https://ericlippert.com/2012/06/08/red-green-trees/); [rust-analyzer rowan](https://github.com/rust-analyzer/rowan); [Tree-sitter](https://github.com/tree-sitter/tree-sitter)
- Rive: [runtime format](https://rive.app/docs/runtimes/advanced-topic/format), [data binding](https://rive.app/docs/editor/data-binding), [data binding: a shared language for designers and developers](https://rive.app/blog/data-binding-in-rive-a-shared-language-for-designers-and-developers), [data binding migration guide](https://rive.app/docs/editor/data-binding/migration-guide), [runtime data binding](https://rive.app/docs/runtimes/data-binding), [scripting is live](https://rive.app/blog/scripting-is-live-in-rive), [why scripting runs on Luau](https://rive.app/blog/why-scripting-runs-on-luau), [layout scripts](https://rive.app/docs/scripting/protocols/layout-scripts), [rive-cpp file reader](https://skia.googlesource.com/external/github.com/rive-app/rive-cpp/+/e20265770e181acce93b965a668788e4889c0f1b/src/file.cpp)
- Slint: [Figma to Slint](https://docs.slint.dev/latest/docs/slint/guide/tooling/figma-inspector/), [Slint 1.10](https://slint.dev/blog/slint-1.10-released), [Slint 1.13](https://slint.dev/blog/slint-1.13-released), [source](https://github.com/slint-ui/slint)
- Qt: [QML type compiler](https://doc.qt.io/qt-6/qtqml-qml-type-compiler.html), [Qt Quick Compiler](https://doc.qt.io/qt-6.9/qtqml-qtquick-compiler-tech.html), [Figma to Qt](https://doc.qt.io/figmatoqt/)
- GNOME Blueprint: [blueprint-compiler](https://gnome-team.pages.debian.net/blueprint-compiler)
- XAML and Avalonia: [WinUI Data binding in depth](https://learn.microsoft.com/en-us/windows/apps/design/data-binding/data-binding-in-depth), [WinUI `{x:Bind}` markup extension](https://learn.microsoft.com/en-us/windows/apps/design/data-binding/x-bind-markup-extension), [.NET MAUI XAML compilation](https://learn.microsoft.com/en-us/dotnet/maui/xaml/fundamentals/), [Avalonia XAML compilation](https://docs.avaloniaui.net/docs/xaml/compilation), [Avalonia compiled bindings](https://docs.avaloniaui.net/docs/concepts/data-binding/compiled-bindings)
- Mobile and declarative code frameworks: [Android View Binding](https://developer.android.com/topic/libraries/view-binding), [Xcode / Interface Builder](https://developer.apple.com/xcode/), [SwiftUI Layout protocol](https://developer.apple.com/documentation/swiftui/layout), [Jetpack Compose Layouts](https://developer.android.com/develop/ui/compose/layouts), [Flutter Understanding constraints](https://docs.flutter.dev/ui/layout/constraints)
- Design tools: [Figma Plugin API](https://www.figma.com/plugin-docs/), [Figma Code Connect](https://developers.figma.com/docs/code-connect), [Penpot layout](https://penpot.app/layout), [Penpot MCP server](https://penpot.app/penpot-mcp-server), [Penpot community MCP/API issue list](https://community.penpot.app/t/mcp-api-issue-list/10700), [Plasmic codegen guide](https://docs.plasmic.app/learn/codegen-guide/), [Relay sunset report (community, unofficial)](https://slack-chats.kotlinlang.org/t/27038601/relay-will-sunset-on-april-30-2025-gt-does-anyone-know-a-goo)
- Osprey Native: [UI markup and machines spec](../specs/platforms/UiMarkup.md), [UI markup plan](../plans/developer-tools.md), [Native shared views](../specs/applications/0053-NativeSharedViews.md)
