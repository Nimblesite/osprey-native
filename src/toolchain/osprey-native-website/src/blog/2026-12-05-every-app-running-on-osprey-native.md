---
layout: layouts/post.njk
tags: [blog, showcase, apps, ferroui, swiftui, winui, android, web]
title: "Real Apps on Every Device: A Tour of Everything Running on Osprey Native"
description: "A tour of every real application running on Osprey Native today — from Perception DAW and Osprey Agent to Storage on Windows and macOS, Issue Inbox on iOS and Android, Talon Bank on WebAssembly, and Sherbet Signal."
excerpt: "No toy mockups: see every real app running on @osprey/native today across macOS, Windows, iOS, Android, and Web — mixing genuine OS controls and GPU-accelerated Custom Canvases."
date: 2026-12-05
author: "Christian Findlay"
category: "Showcase"
badgeClass: "badge-native"
readingTime: 7
image: /assets/images/macos-synth.png
imageAlt: "Perception modular audio studio rendered on macOS with FerroUI GPU canvas"
imageWidth: 2304
imageHeight: 1512
imageCaption: "Perception running on macOS via FerroUI: modular synthesis, timelines, and rotary controls compiled ahead of time with zero JavaScript engine."
---

**Build native apps for any device.** The best way to judge a UI framework is not by a counter snippet, but by the real applications running on it across real operating systems.

Every application below compiles ahead of time from Osprey source to native machine code on desktop and mobile (and WebAssembly in the browser), publishing fixed-width shared-memory frames defined by `native.td`. Some use **genuine platform controls** (SwiftUI, WinUI, Android views); others draw pixel-identical custom interfaces on a **FerroUI / GPUI GPU canvas**.

## 1. Perception &mdash; Modular DAW &amp; Synthesizer

**Perception** is a digital audio workstation and modular synthesizer built with `@osprey/native` and `@osprey/synth`. It runs on the **FerroUI GPU canvas** on macOS (with its patch editor running on Windows), rendering multi-track timelines, spectral processors, mix buses, and custom rotary dials identically across platforms.

<figure class="video-card">
  <video controls preload="metadata" poster="/assets/videos/osprey-perception-daw-poster.jpg">
    <source src="/assets/videos/osprey-perception-daw.mp4" type="video/mp4">
    <track src="/assets/videos/osprey-perception-daw.en.vtt" kind="captions" srclang="en" label="English" default>
  </video>
  <figcaption><strong>Perception &middot; FerroUI GPU Canvas</strong><span>Live audio synthesis and custom GPU-drawn mixer, timeline, and patch routing with zero JS runtime.</span></figcaption>
</figure>

<figure class="showcase-figure">
  <div class="showcase-media">
    <img src="/assets/images/perception-spectral.webp" alt="Perception DAW spectral processor patch rendered on FerroUI GPU canvas" width="3072" height="1780" loading="lazy">
  </div>
  <figcaption><strong>Spectral processor patch</strong> Compiler-derived <code>Signal&lt;T&gt;</code> regions refresh only the modules whose parameters changed.</figcaption>
</figure>

## 2. Osprey Agent &mdash; Native Coding Agent

**Osprey Agent** is a desktop coding agent built with `@osprey/native` and rendered through **SwiftUI** on macOS (note: Osprey Agent is not sandboxed). Its split views, toolbars, activity inspector, transcript, and syntax-highlighted code blocks are real macOS controls driven by pure `update` functions and typed capability requests — with no embedded browser engine.

<figure class="video-card">
  <video controls preload="metadata" poster="/assets/videos/osprey-agent-native-poster.jpg">
    <source src="/assets/videos/osprey-agent-native.mp4" type="video/mp4">
    <track src="/assets/videos/osprey-agent-native.en.vtt" kind="captions" srclang="en" label="English" default>
  </video>
  <figcaption><strong>Osprey Agent &middot; macOS SwiftUI</strong><span>Native split views, keyboard navigation, and live tool transcripts compiled ahead of time.</span></figcaption>
</figure>

<figure class="showcase-figure">
  <div class="showcase-media">
    <img src="/assets/images/macos-agent.png" alt="Osprey Agent running natively on macOS with SwiftUI" width="2640" height="1720" loading="lazy">
  </div>
  <figcaption><strong>Osprey Agent on macOS</strong> Authentic SwiftUI chrome over the shared-memory <code>ViewRow</code> bridge.</figcaption>
</figure>

## 3. Storage &mdash; Windows (WinUI) &amp; macOS (SwiftUI) Side by Side

**Storage** demonstrates genuine native desktop controls on both major desktop operating systems from one shared Osprey codebase. On Windows it renders real **WinUI** controls (Windows App SDK) inside a sandboxed **MSIX AppContainer**; on macOS it renders real **SwiftUI** sidebars, toolbars, and lists.

<div class="compare-pair">
  <figure class="showcase-figure">
    <div class="showcase-media showcase-media-light">
      <img src="/assets/images/windows-storage.png" alt="Storage running natively on Windows with WinUI" width="1164" height="741" loading="lazy">
    </div>
    <figcaption><strong>Windows &middot; WinUI</strong> Genuine Windows App SDK controls and Segoe Fluent Icons in an MSIX AppContainer.</figcaption>
  </figure>
  <figure class="showcase-figure">
    <div class="showcase-media showcase-media-light">
      <img src="/assets/images/storage-macos.png" alt="Storage running natively on macOS with SwiftUI" width="1920" height="1080" loading="lazy">
    </div>
    <figcaption><strong>macOS &middot; SwiftUI</strong> Real macOS sidebar, toolbar, and native list controls over the same store and update logic.</figcaption>
  </figure>
</div>

## 4. Issue Inbox &mdash; iOS (SwiftUI) &amp; Android (Native Views) Side by Side

**Issue Inbox** is a GitHub issue browser targeting both mobile platforms natively. On iOS it compiles to a static C-ABI archive linked into **SwiftUI**; on Android it links via JNI into **Android's own native views**. No WebView, no JavaScript bridge, and no painted lookalike widgets.

<div class="compare-pair">
  <figure class="showcase-figure">
    <div class="showcase-media">
      <img src="/assets/images/issue-inbox-ios.png" alt="Issue Inbox running natively on iOS with SwiftUI" width="1206" height="2622" loading="lazy">
    </div>
    <figcaption><strong>iOS &middot; SwiftUI</strong> Native navigation, list rows, and typography compiled AOT to ARM64.</figcaption>
  </figure>
  <figure class="showcase-figure">
    <div class="showcase-media">
      <img src="/assets/images/issue-inbox-android.png" alt="Issue Inbox running natively on Android with Android views" width="1080" height="2400" loading="lazy">
    </div>
    <figcaption><strong>Android &middot; Native Views</strong> Real Android views driven by the same shared-memory frame layout.</figcaption>
  </figure>
</div>

## 5. Talon Bank &mdash; WebAssembly &amp; macOS Desktop Side by Side

**Talon Bank** tracks real-time accounts, transfers, and journal activity across desktop, mobile, and the browser. Compiling the same Osprey Native core to `wasm32` lets the web host read the exact same `ViewRow` offsets via `DataView` — while desktop builds run as native machine code with zero JavaScript engine.

<div class="compare-pair">
  <figure class="showcase-figure">
    <div class="showcase-media">
      <img src="/assets/images/web-bank.png" alt="Talon Bank running in Chromium via WebAssembly" width="1440" height="960" loading="lazy">
    </div>
    <figcaption><strong>Web &middot; WebAssembly</strong> Compiled to <code>wasm32</code> and rendered in Chromium from shared-memory rows.</figcaption>
  </figure>
  <figure class="showcase-figure">
    <div class="showcase-media">
      <img src="/assets/images/talon-mac.webp" alt="Talon Bank running on macOS desktop" width="1400" height="937" loading="lazy">
    </div>
    <figcaption><strong>macOS &middot; Desktop</strong> Same account state, transfer rules, and view tree running natively on macOS.</figcaption>
  </figure>
</div>

## 6. Sherbet Signal &mdash; Skinnable Casting Player &amp; Accessibilitymaxxing

**Sherbet Signal** (`src/osprey/examples/casting`) is a Chromecast media player built as a validated **UI machine** on the GPU canvas. Every button, slider, and receiver menu declares a typed `AccessRole` and live template label in `accessibility.td`, so `Canvases::semantics` emits a live accessibility tree on every frame for AccessKit and headless `@osprey/uitest` journeys.

<div class="compare-pair">
  <figure class="showcase-figure">
    <div class="showcase-media">
      <img src="/assets/images/chromecast-player.webp" alt="Sherbet Signal casting player rendered on GPU canvas" width="868" height="1114" loading="lazy">
    </div>
    <figcaption><strong>Sherbet Signal &middot; GPU Canvas</strong> Skinnable artboard backed by parallel state machines and typed accessibility.</figcaption>
  </figure>
  <figure class="video-card">
    <video controls preload="metadata" poster="/assets/videos/osprey-ui-testing-by-label-poster.jpg">
      <source src="/assets/videos/osprey-ui-testing-by-label.mp4" type="video/mp4">
      <track src="/assets/videos/osprey-ui-testing-by-label.en.vtt" kind="captions" srclang="en" label="English" default>
    </video>
    <figcaption><strong>Driven by label with <code>@osprey/uitest</code></strong><span>Real pointer events at control bounds, algebraic effect mocks for the Chromecast wire, zero window needed.</span></figcaption>
  </figure>
</div>

## 7. Tally, Flock, Painting &amp; Proof Workbench

Beyond the flagship apps above, four focused applications exercise cross-platform host parity, GPU throughput, and web compilation on every CI run:

- **Tally** (`src/osprey/examples/tally`) &mdash; the reference cross-platform counter running on **macOS (SwiftUI)**, **Windows (WinUI)**, **iOS (SwiftUI)**, and **Android (native views)**, with a headless suite verifying every drawn row and colour token over `Views::render`.
- **Flock** &mdash; GPU-canvas throughput benchmark streaming **5,000 animated sprites at ~7 ms/frame** including `update` across the shared-memory `SceneShape` bridge (on the retiring GPUI host today, moving to FerroUI).
- **Painting** &mdash; interactive vector painting surface testing pointer capture, hit-testing, and custom scene shapes on desktop.
- **Proof Workbench** &mdash; mathematical proof workbench running on desktop and WebAssembly.

## Every app at a glance

| Application | Rendering Model | Platforms Today | What It Proves |
| --- | --- | --- | --- |
| **Perception** | FerroUI GPU Canvas | macOS (DAW), Windows (patch editor) | Real-time audio + complex custom GPU controls |
| **Osprey Agent** | Native Controls (SwiftUI) | macOS | Rich desktop split views, toolbars, and live transcripts |
| **Storage** | Native Controls (WinUI &amp; SwiftUI) | Windows (MSIX), macOS | Authentic OS controls on both Windows and macOS |
| **Issue Inbox** | Native Controls (SwiftUI &amp; Android Views) | iOS, Android | Native mobile controls with zero JS bridge |
| **Talon Bank** | Native Controls &amp; WebAssembly | Web (Chromium), macOS, Mobile | Shared AOT core targeting native and `wasm32` |
| **Sherbet Signal** | GPU Canvas UI Machine | Desktop (GPUI &rarr; FerroUI) | Framework-enforced accessibility + `@osprey/uitest` |
| **Tally** | Native Controls | macOS, Windows, iOS, Android | Minimal cross-platform reference + headless tests |
| **Flock &amp; Painting** | GPU Canvas | Desktop (GPUI &rarr; FerroUI) | 5,000-sprite throughput (~7 ms/frame) &amp; custom scenes |
| **Proof Workbench** | Native &amp; WebAssembly | Desktop, Web | Complex domain tooling across native and browser |

## Honest scope &amp; what comes next

Common host conformance across every host remains active delivery work (the host contract plan): a few examples (such as Issue Inbox and Talon Bank) still carry app-specific host boundaries while the shared `hosts/kit/app` entry rolls out everywhere. The retiring GPUI host maps UI-machine accessibility trees to AccessKit today; mapping the same tree across FerroUI, WinUI, SwiftUI, and VS Code hosts remains active work.

Ready to build your own? Start with [Build Your First App](/docs/first-app/) or explore [Every Host](/docs/hosts/).
