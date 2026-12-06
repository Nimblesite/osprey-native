---
layout: layouts/docs.njk
title: "Osprey Native Documentation"
lead: "Build real native apps for macOS, Windows, iOS, Android, and Web — rendering genuine platform controls or a FerroUI GPU canvas from one ahead-of-time codebase."
section: "Getting Started"
nextUrl: /docs/first-app/
nextTitle: "Build Your First App"
permalink: /docs/
---

**Build native apps for any device.** **Osprey Native** (`@osprey/native`) compiles your application state, compiler-derived signals, and views ahead of time to native machine code (static archives on macOS, iOS, and Android; DLLs on Windows) and WebAssembly (`wasm32`) on the web. Native builds ship **no JavaScript engine**, no JS bundle, and no desktop JVM.

## Choose your rendering model

You never have to bet on a single rendering strategy on day one. Every host reads the same immutable shared-memory frame defined by `native.td`:

| Rendering model | Hosts | Best for |
| --- | --- | --- |
| **Native Platform Controls** | SwiftUI (macOS &amp; iOS), WinUI (Windows MSIX), Android Views | Authentic OS look-and-feel, native text input, IME, system scroll physics, and platform toolbars |
| **GPU Canvas** | FerroUI (macOS, Linux, Windows), GPUI (retiring) | Pixel-identical custom UI: DAWs (Perception), vector tools, instruments, and skinnable UI machines |
| **Web &amp; VS Code** | WebAssembly (`wasm32`) + DOM/Canvas host | Browser and VS Code webview targets reading the exact same row offsets via `DataView` |

Mix native controls and GPU canvas scenes inside the same application whenever a screen calls for it — both share the same typed store, `Signal<T>` graph, and pure `update` loop.

## Core architecture

<ul class="prose-list">
  <li><strong>Store of typed slices &amp; compiler-derived signals (<code>Signal&lt;T&gt;</code>):</strong> Each state slice has its own record type. <code>Keyed::region</code> snapshots each region's signal reads at compile time so only changed regions rebuild, preserving focus, scroll anchors, and IME state everywhere else.</li>
  <li><strong>Pure <code>update</code> &amp; typed algebraic effects:</strong> Network calls, disk storage, file pickers, and host-held slices (<code>Slices.fetch</code>) live behind typed requests and effects. Production hosts run real OS calls; tests substitute deterministic fixtures in one handler.</li>
  <li><strong>Zero-serialization shared-memory bridge:</strong> Every update publishes one immutable frame containing fixed-width rows (<code>ViewRow</code> 152 B, <code>SceneShape</code> 88 B, contiguous UTF-8 text, <code>AskRow</code> 32 B) with generation-checked leases and whole-frame validation.</li>
  <li><strong>Multi-syntax authoring:</strong> Write in Default Osprey (<code>.osp</code>), ML flavor (<code>.ospml</code>), Python flavor (<code># osprey: flavor=python</code>), or TypeScript flavor today — with Dart flavor coming soon and Kotlin flavor under consideration. Every syntax flavor shares the same Hindley-Milner type checker and LLVM AOT compiler.</li>
  <li><strong>Enforced accessibility &amp; headless testing:</strong> UI machines declare typed <code>AccessRole</code> values and live labels in <code>accessibility.td</code>, emitting an accessibility tree for AccessKit, <code>@osprey/uitest</code>, and AI agents.</li>
</ul>

## Documentation map

### Getting started

- [Build Your First App &rarr;](/docs/first-app/) — build a complete two-slice app with `Signal<T>`, `Keyed::region`, `Ui::*`, `update`, and headless tests.
- [Install Osprey Native &rarr;](/docs/install/) — install the `osprey` compiler, configure `osprey.toml`, and lay out a project.
- [Get a Host &rarr;](/docs/host-kits/) — how the `osprey-native` launcher fetches, verifies, and runs prebuilt host kits.

### Guides

- [Views: Every Control &rarr;](/docs/views/) — layout, text, status indicators, buttons, fields, pickers, tables, and navigation containers.
- [State &amp; Update &rarr;](/docs/state-and-update/) — slices, closed action unions, `Runtime::step`, `Messages::dispatch`, and keyed regions.
- [Capabilities &rarr;](/docs/capabilities/) — file dialogs, store reads, HTTP, clipboard, timers, and host-held slices.
- [Canvas &amp; Scenes &rarr;](/docs/canvas-and-scenes/) — GPU primitives, sprites, lettering, hit-testing, and validated UI machines.
- [Themes &rarr;](/docs/themes/) — semantic tokens, light/dark resolution, spacing scales, and motion durations.

### Architecture, quality &amp; hosts

- [The Shared-Memory Bridge &rarr;](/docs/bridge/) — C-ABI exports, `native.td` row layouts, generation-checked leases, and host validation.
- [Accessibility &amp; Automated Testing &rarr;](/docs/testing-and-accessibility/) — `AccessRole`, `Canvases::semantics`, AccessKit, and headless `@osprey/uitest` journeys.
- [Hosts Overview &rarr;](/docs/hosts/) — deep-dives for [FerroUI &amp; GPUI](/docs/host-ferroui-gpui/), [SwiftUI](/docs/host-swiftui/), [WinUI](/docs/host-winui/), [Android](/docs/host-android/), [Web](/docs/host-web/), and [Self-tests &amp; Goldens](/docs/self-tests-and-goldens/).
- [Osprey Language Docs &rarr;](https://www.ospreylang.dev/docs/) — language reference, Hindley-Milner types, algebraic effects, and compiler installation.
