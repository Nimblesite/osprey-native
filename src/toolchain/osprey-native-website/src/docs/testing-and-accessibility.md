---
layout: layouts/docs.njk
title: "Accessibility & Automated Testing"
lead: "Enforced framework-level accessibility trees designed for screen readers, headless @osprey/uitest journeys, and AI agents."
section: "Architecture & Quality"
prevUrl: /docs/bridge/
prevTitle: "Shared-Memory Bridge"
permalink: /docs/testing-and-accessibility/
nextUrl: /docs/hosts/
nextTitle: "Hosts Overview"
---

Accessibility is usually treated as a late audit: sprinkle ARIA attributes or optional semantics modifiers onto finished screens and hope nothing drifts on the next refactor. That fails screen reader users — and forces AI agents into brittle screenshot-clicking loops.

In Osprey Native, **accessibilitymaxxing** is structural: every interactive control in a UI machine declares its role and live label in `accessibility.td`, and the exact same live tree powers screen readers, headless `@osprey/uitest` suites, and AI agents.

<figure class="video-card">
  <video controls preload="metadata" poster="/assets/videos/osprey-ui-testing-by-label-poster.jpg">
    <source src="/assets/videos/osprey-ui-testing-by-label.mp4" type="video/mp4">
    <track src="/assets/videos/osprey-ui-testing-by-label.en.vtt" kind="captions" srclang="en" label="English" default>
  </video>
  <figcaption><strong>Automated UI testing by label with @osprey/uitest</strong><span>Driving real pointer events at control bounds with deterministic algebraic effect mocks — no window, browser, or simulator.</span></figcaption>
</figure>

## Typed roles in `accessibility.td`

Every control in a UI machine declares an `AccessRole` and a live template label that resolves against the current state on every frame:

| `AccessRole` | Semantics | Example |
| --- | --- | --- |
| `Pressable` | Activatable button or toggle | `"Play"`, `"Pause"`, `"Open file…"` |
| `Slidable` | Continuous value control with normalized `0.0..1.0` value | `"Volume"`, `"Seek"` |
| `Popup` | Control that opens a transient menu or chooser | `"Receiver: Living Room TV"` |
| `MenuItem` | Selectable entry inside an open popup menu | `"Kitchen Speaker"` |
| `Unannounced` | Decorative or structural element omitted from assistive focus | Background panels, dividers |

`Canvases::semantics` emits the live accessibility tree on every frame with each control's role, resolved label, screen bounds, and current slider value. **Hidden or disabled controls are omitted from the tree**, so neither a screen reader user nor an AI agent can discover or invoke an illegal action.

## Driving apps headlessly with `@osprey/uitest`

`@osprey/uitest` calls the application's real `start` and `dispatch` exports in-process — no window server, no browser, no mobile simulator, and no sleeps or coordinate hardcoding.

```ospml
expect (labels (), "Receiver: Living Room TV|Play|Open file…")
tap "Open file…"
picked "/music/Sunroom.mp3"
expect (letters "Sunroom", true)
tap "Play"
tapAt ("Volume", 0.5)
expect (valueOf "Volume", 0.5)
```

| Verb | What it does |
| --- | --- |
| `labels ()` | Returns the pipe-joined list of currently visible, enabled accessible labels |
| `tap "<label>"` | Looks up the control's live bounds and dispatches a real pointer press and release at its center (catching overlapped hit targets) |
| `tapAt ("<label>", fraction)` | Dispatches a pointer press/release at a fractional position (`0.0..1.0`) along a `Slidable` control |
| `picked "<path>"` | Supplies a deterministic file-picker result through the algebraic effect handler |
| `letters "<text>"` | Asserts that `<text>` is actually drawn in the frame's rendered lettering run |
| `valueOf "<label>"` | Reads the live normalized value exposed by a `Slidable` control |

Because platform I/O (network sockets, Chromecast discovery, filesystem reads, timers) sits behind typed algebraic effects, a test replaces hardware and network calls with deterministic in-memory fixtures in one `handle` block.

## Testing native-control views headlessly

Applications built with direct `Ui::*` views (such as `Tally` and `Storage`) can also be tested completely headlessly by handling the `ui::ViewStream` effect around `Views::render`:

```ospml
drawn store =
    handle ui::ViewStream
        place seat => seats := framed (seats, seat)
        size _ => 0
        sketch _ => 0
        ask _ => 0
    rendered store
```

Each test asserts the exact control hierarchy, parent indices, binding ordinals, labels, and resolved theme color tokens, then feeds a binding ordinal back into `Screen::update` to verify every state transition in milliseconds.

## AccessKit and AI agents

On the desktop GPUI host, every entry from `Canvases::semantics` maps directly to **AccessKit** — exposing native **NSAccessibility** on macOS, **UI Automation** on Windows, and **AT-SPI** on Linux. Because `Canvases::act` resolves actions by the same accessible labels tested in CI, both screen readers and AI agents operate controls by name instead of squinting at screenshots.

## Current scope

<div class="prose-callout">
  <p><strong>Active delivery work:</strong> The retiring GPUI host maps the UI-machine accessibility tree to AccessKit today; FerroUI does not expose scene accessibility to assistive technology yet. Mapping the same tree across WinUI, SwiftUI, and VS Code hosts, emitting it from direct <code>Ui::*</code> view code, and shipping an external MCP server over <code>semantics</code>/<code>act</code> remain active delivery work.</p>
</div>

Next: [Hosts Overview &rarr;](/docs/hosts/)
