# Osprey markup for native screens: research

Research · 6 December 2026 · [UI-MARKUP-RESEARCH]

This report gathers the material for the Osprey markup language. In it, a person defines an application's screens and connects them to data sources and commands, and the app works with no glue code. The markup keeps the design apart from the code and compiles to strongly typed Osprey, not to something looked up by reflection at run time. Later, the same files round-trip with a visual designer: a screen drawn in a design tool becomes markup, and markup edited by hand redraws in the tool.

UI machines ([UI-MACHINE]) were modelled on Rive and are the starting point for the implementation. What has to change is where they live: Osprey Native's core is typed records only, and the JSON edge that grew inside it moves out into the markup implementation. The report covers Rive's model, what carries over from UI machines, the JSON code that moves, the comparable systems, and a first sketch of the direction.

## The goal

```mermaid
flowchart LR
    D[Design tool: Figma or Penpot] <-->|plugin: import and export| M[Screen markup files]
    H[Hand edits in the editor] <--> M
    M -->|markup compiler: check and generate| G[Typed Osprey module per screen]
    S[Data sources: the app's records and effects] --> G
    G -->|commands| C[The app's command handlers]
    G --> N[Typed machine records → Node tree → every host]
```

1. **Screens are markup.** Layout, components, styles, text, states and accessibility live in markup files.
2. **Connections are declared, not coded.** A screen names the data it shows and the commands it raises; the app supplies a value of the generated data type and handles the generated command type.
3. **No reflection, no JSON in the core.** The markup compiler checks every name against the app's types and emits typed Osprey. A misspelt field or command is a compile error.
4. **True declarative UI.** A screen is a function of its data and its state machines. Data binding is not required: data flows in, commands flow out.
5. **Two-way designers, eventually.** A design tool and a text editor both edit the same file without destroying each other's work.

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

UI machines ([docs/specs/platforms/UiMachines.md](../specs/platforms/UiMachines.md)) already provide most of what the markup needs at run time:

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
| [UI-MARKUP-ROUNDTRIP] | Parsing then printing loses nothing (comments, order, unknown designer metadata), every element has a stable ID, and one canonical formatter keeps design-tool writes to minimal diffs |
| [UI-MARKUP-A11Y] | Every interactive element carries a role and a label, checked at compile time |
| [UI-MARKUP-HOSTS] | The output is the existing typed machine records and `Node` tree, so every host draws it unchanged |
| [UI-MARKUP-TOKENS] | Colours, spacing, type and motion come from design tokens in the W3C DTCG format, shared with the design tool |
| [UI-MARKUP-WIRE] | A compiled screen pack, Osprey's `.riv`, is the typeDiagram machine model in tdbin, versioned like Rive's format |
| [UI-MARKUP-VERIFY] | The checker's guarantees (every reference resolves, every control labelled and reachable, every state machine settles within its round limit) are stated as properties for Osprey's proof kernel |
| [UI-MARKUP-TOOLING] | The LSP reports diagnostics, completion and hover for markup, and a live preview redraws on save |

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

## Design tools and round-tripping

| Tool | What it offers | Limit |
| --- | --- | --- |
| Rive editor | Design, layouts, state machines and view models in one tool; exports `.riv` | Proprietary editor format; export is one way |
| Figma plugin API, Dev Mode, Code Connect | Plugins read and write layers, auto layout, components and variables. Code Connect maps design components to code and feeds Figma's MCP server | Shows code for a design; never writes designs back from code |
| Penpot | Open source; CSS-model flex and grid; plugin API, REST API, webhooks, MCP server | Smaller ecosystem; community reports bugs in the plugin API's grid handling |
| Figma to Slint, Figma to Qt, Plasmic, Relay | Convert a design to code | One way; Relay was reportedly sunset on 30 April 2025 |

Every product that generates code from a design either overwrites hand edits or stops at one direction. A round trip works only when the designer and the editor change **one source file** through one parser and printer, as Slint's design mode does. Design tokens use the W3C DTCG format, whose first stable version, 2025.10, was published on 28 October 2025 with a Resolver Module for contexts such as light and dark. UI machine skins become resolver contexts over one token set.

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

  stack #root (gap: @space.m, padding: @space.l) {
    text #title (style: @type.headline) { title | fit 30 }
    progress #position (value: position, of: duration, label: "Playback position") {
      on drag -> seek(to: value)
    }
    picker #receiver (items: receivers, key: .key, shows: .label, label: "Cast to") {
      on pick -> choose(receiver: key)
    }
    button #play (label: "Play", enabled: playback in [ready]) {
      on press -> play
    }
  }
}
```

- **The contract is the view model.** `data` and `commands` play the part of a Rive view model. They are declared in typeDiagram and generated from it, so the screen and the app import one definition.
- **States are Rive's state machine.** `states` blocks compile to `MachineLayer` records with the same settle rules UI machines have today.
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

### Two-way designer

```mermaid
sequenceDiagram
    participant D as Design tool plugin
    participant L as Markup service (parse, check, print)
    participant F as player.screen
    participant E as Editor
    D->>L: read F
    L-->>D: node tree with IDs, layout, tokens, states
    D->>L: edit: move #play, set gap @space.l
    L->>F: minimal text edit, canonical print
    E->>F: hand edit: rename a label
    F->>L: change
    L-->>D: updated node tree, redraw
```

- **One parser and printer**, shared by the compiler, the LSP and every plugin. Plugins send structured edits and never write text, so comments and unknown attributes survive.
- **A shared layout model.** Figma auto layout, Penpot flex and grid, and the markup's `stack` and `grid` map one to one for the supported subset. Free-positioned art becomes a canvas skin, as Perception's is today.
- **Ownership by attribute.** Layout, style, copy and states belong to the designer; `data`, `commands` and `on` handlers belong to the developer. A plugin shows developer-owned attributes but never deletes them.
- **Penpot first, Figma second.** Penpot's open plugin API and MCP server let the round trip be built and tested end to end in CI without a paid seat.

## Open questions for the spec

1. **Syntax.** Brace blocks (Slint, QML and Blueprint all converged on them) or ML-flavour indentation to match `.ospml`?
2. **Home.** Is the markup compiler part of ospreylang, which has the LSP and code generation, or an Osprey package that generates code? Either way, the typed records and hosts stay in this repo.
3. **Migration.** Convert the existing `.machine.json` files with a one-off importer, then delete JSON loading entirely?
4. **Formatters.** Which formatters and conditions are built in, and is an Osprey function named by the markup an acceptable escape hatch?
5. **Lists and identity.** How repeated items are keyed so hosts keep focus and scroll, and how a designer edits a repeated row once.
6. **What to prove first** ([UI-MARKUP-VERIFY]): reference resolution, labelled controls, or settle termination.

## Sources

- Rive: [runtime format](https://rive.app/docs/runtimes/advanced-topic/format), [data binding](https://rive.app/docs/editor/data-binding), [data binding: a shared language for designers and developers](https://rive.app/blog/data-binding-in-rive-a-shared-language-for-designers-and-developers), [data binding migration guide](https://rive.app/docs/editor/data-binding/migration-guide), [runtime data binding](https://rive.app/docs/runtimes/data-binding), [scripting is live](https://rive.app/blog/scripting-is-live-in-rive), [why scripting runs on Luau](https://rive.app/blog/why-scripting-runs-on-luau), [layout scripts](https://rive.app/docs/scripting/protocols/layout-scripts), [rive-cpp file reader](https://skia.googlesource.com/external/github.com/rive-app/rive-cpp/+/e20265770e181acce93b965a668788e4889c0f1b/src/file.cpp)
- Slint: [Figma to Slint](https://docs.slint.dev/latest/docs/slint/guide/tooling/figma-inspector/), [Slint 1.10](https://slint.dev/blog/slint-1.10-released), [Slint 1.13](https://slint.dev/blog/slint-1.13-released), [source](https://github.com/slint-ui/slint)
- Qt: [QML type compiler](https://doc.qt.io/qt-6/qtqml-qml-type-compiler.html), [Qt Quick Compiler](https://doc.qt.io/qt-6.9/qtqml-qtquick-compiler-tech.html), [Figma to Qt](https://doc.qt.io/figmatoqt/)
- GNOME Blueprint: [blueprint-compiler](https://gnome-team.pages.debian.net/blueprint-compiler)
- Avalonia: [XAML compilation](https://docs.avaloniaui.net/docs/xaml/compilation), [compiled bindings](https://docs.avaloniaui.net/docs/data-binding/compiled-bindings)
- Design tokens: [DTCG first stable version](https://w3.org/community/design-tokens/2025/10/28/design-tokens-specification-reaches-first-stable-version/), [Format Module 2025.10](https://www.w3.org/community/reports/design-tokens/CG-FINAL-format-20251028/), [Resolver Module 2025.10](https://www.w3.org/community/reports/design-tokens/CG-FINAL-resolver-20251028/)
- Figma: [Code Connect](https://developers.figma.com/docs/code-connect)
- Penpot: [layout](https://penpot.app/layout), [MCP server](https://penpot.app/penpot-mcp-server), [community MCP/API issue list](https://community.penpot.app/t/mcp-api-issue-list/10700)
- Plasmic: [codegen guide](https://docs.plasmic.app/learn/codegen-guide/)
- Relay: [sunset report (community, unofficial)](https://slack-chats.kotlinlang.org/t/27038601/relay-will-sunset-on-april-30-2025-gt-does-anyone-know-a-goo)
- Osprey Native: [UI machines](../specs/platforms/UiMachines.md), [Native shared views](../specs/applications/0053-NativeSharedViews.md)
