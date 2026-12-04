---
layout: layouts/docs.njk
title: "The Shared-Memory Bridge"
lead: "How one compiled Osprey Native library reaches SwiftUI, WinUI, FerroUI, GPUI, Android, and WebAssembly with zero JSON serialization."
section: "Architecture"
nextUrl: /docs/testing-and-accessibility/
nextTitle: "Accessibility & Testing"
permalink: /docs/bridge/
prevUrl: /docs/themes/
prevTitle: "Themes"
---

An Osprey Native application compiles ahead of time to a static C-ABI archive (macOS, iOS, Android), a DLL (Windows), or a WebAssembly module (`wasm32`). Rather than serializing JSON or diffing a shadow DOM across a language bridge, every host links the compiled binary directly and reads fixed-width binary rows in place from shared memory.

## The three C-ABI exports

Every application built on the shared host entry (`hosts/kit/app/entry.ospml`) exports the exact same three symbols:

| Symbol | Purpose | Return value |
| --- | --- | --- |
| `osprey_app_argument` | Receives one launch argument before the window opens (called once per argument) | `0` on success |
| `osprey_app_open` | Initializes the store with viewport size, platform name, locale, and dark-mode flag, then writes the first frame | `0` on success |
| `osprey_app_event` | Delivers one host event (control tap, text edit, resize, appearance change, capability reply, or pointer/key input) and writes the next frame | `0` on success; nonzero if the binding ordinal is invalid |

The application store never leaves the compiled library. Hosts never inspect or mutate application state directly — they only pass typed numeric events and borrowed UTF-8 strings in, and read immutable sealed frames out.

## One frame, four sealed runs

<figure class="video-card">
  <video controls preload="metadata" poster="/assets/videos/osprey-native-bridge-poster.jpg">
    <source src="/assets/videos/osprey-native-bridge.mp4" type="video/mp4">
    <track src="/assets/videos/osprey-native-bridge.en.vtt" kind="captions" srclang="en" label="English" default>
    <track src="/assets/videos/osprey-native-bridge.chapters.vtt" kind="chapters" srclang="en" label="Chapters">
  </video>
  <figcaption><strong>The bridge, in seven minutes</strong><span>One typeDiagram model defines the rows an app writes into shared memory, and every host leases, checks and reads them in place.</span></figcaption>
</figure>

Each `open` or `event` call populates one immutable frame whose memory layout is generated from a single `typeDiagram` schema (`native.td` in `ospreylang`). Every row is 8-byte aligned and packed into four contiguous runs:

| Run | Row type | Bytes per row | Contents |
| --- | --- | --- | --- |
| **Scene rows** | `SceneShape` | 88 | GPU canvas primitives (rectangles, paths, arcs, sprites, lettering) and accessible elements |
| **View rows** | `ViewRow` | 152 | Native control kind, parent index, binding ordinal, typography, color tokens, padding, gaps, and corner radii |
| **Text run** | UTF-8 bytes | Variable | Contiguous UTF-8 buffer referenced by `(offset, length)` pairs from `ViewRow`, `SceneShape`, and `AskRow` |
| **Ask rows** | `AskRow` | 32 | Typed capability requests (file dialogs, store reads, HTTP, timers), host-held slice writes, and diagnostics |

Because every string lives in the single UTF-8 text run and every control references it by byte offset and length, there are zero per-node heap allocations across the ABI boundary and zero null-termination bugs.

## Host-held slices (`extern native_slice`)

Large payloads (documents, media buffers, or large fetched responses) do not need to be copied into every store transition. The host holds them in a key-value map inside the bridge, and Osprey code reads them through the `Slices.fetch` effect (`Requests::write` writes them back). This keeps the per-frame working set small and predictable.

## Lease safety and whole-frame validation

Memory safety and fault isolation are enforced at the boundary before a single pixel or native view is updated:

1. **Startup ABI fingerprint check:** Every host compares its compiled `native.td` schema fingerprint against the library's exported fingerprint on launch. A layout or version mismatch fails immediately with a clear diagnostic instead of reading misaligned memory.
2. **Generation-checked frame leases:** Hosts acquire a read lease on the current frame and release it when rendering finishes. The bridge frees a frame's backing memory only when its lease count drops to zero and its generation has advanced — preventing use-after-free even when rendering runs on a separate UI thread.
3. **Whole-frame validation:** Before mutating the native view tree or submitting GPU draw calls, the host validates every row:
   - Every `parent` index points strictly backward (`parent < row_index`) so cycles are impossible.
   - Every control `kind` and enum tag is a known value in the schema.
   - Every floating-point metric (width, height, font size, radius, alpha) is finite (`!isNaN && !isInfinite`).
   - Every `(offset, length)` slice into the text run is within bounds and valid UTF-8.
   If any check fails, the host **refuses the entire frame**, records a diagnostic, and keeps the last known-good frame on screen.
4. **Binding ordinals, never arbitrary host actions:** Controls are addressed strictly by their 0-based ordinal in the frame that drew them. A host can never forge an action the view did not emit; out-of-range ordinals are rejected cleanly without changing the store.

## WebAssembly parity

On the Web and VS Code targets, the Osprey compiler emits `wasm32` using the exact same `native.td` struct offsets and alignment rules. The browser host reads `ViewRow`, `SceneShape`, `AskRow`, and the UTF-8 text run directly out of `WebAssembly.Memory` through a `DataView` — preserving identical frame validation and zero JSON overhead in the browser.

Read the full normative contract in [Spec 0047 (Osprey Native Hosts)](https://github.com/Nimblesite/osprey-native/blob/main/docs/specs/applications/0047-OspreyNativeHosts.md).

Next: [Accessibility &amp; Automated Testing &rarr;](/docs/testing-and-accessibility/)
