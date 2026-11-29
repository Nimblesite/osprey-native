---
layout: layouts/docs.njk
title: "Views: Every Control"
lead: "The semantic components @osprey/native offers, each with a short example, and how each host presents it."
section: "Guides"
prevUrl: /docs/install/
prevTitle: "Install Osprey Native"
nextUrl: /docs/state-and-update/
nextTitle: "State and Update"
permalink: /docs/views/
---

A view is a tree of `Node<A>` values built with the `Ui` constructors. `A` is your application's action union, so every control carries a typed action, never a callback. The tree says what each thing is. The host decides how it looks on its platform, and holds no style of its own.

Tones (`Primary`, `Secondary`, `Accent`, `Good`, `Caution`, `Danger`) and text roles (`Display`, `Large`, `Title`, `Heading`, `Lead`, `Headline`, `Body`, `Callout`, `Caption`, `Eyebrow`, `Mono`) are typed unions the theme resolves. See [themes](/docs/themes/).

## A whole screen

This is one page from the package's own suite. It mixes layout, text, status and controls in a split view:

```ospml
built () = Ui::split [Ui::row [
    Ui::styled ("H", ui::Heading, ui::Accent),
    Ui::pair ("Label", "Value"),
    Ui::badge ("Partial", "info", ui::Caution),
    Ui::empty ("inbox", "Nothing", "Why"),
    Ui::action ("Stop", "stop", ui::Destructive, false, Load),
    Ui::toggle ("AI", true, Typed),
    Ui::picker ("Model", [Ui::choice ("a", "A")], "a", Load),
    Ui::rows ([Ui::item ("k", Ui::text "cell")], "k", Load),
]]
```

<figure class="video-card">
  <video controls preload="metadata" poster="/assets/videos/osprey-agent-native-poster.jpg">
    <source src="/assets/videos/osprey-agent-native.mp4" type="video/mp4">
    <track src="/assets/videos/osprey-agent-native.en.vtt" kind="captions" srclang="en" label="English" default>
  </video>
  <figcaption><strong>Native controls, drawn by SwiftUI</strong><span>Osprey Agent on macOS: transcript, activity inspector and syntax-highlighted code, all drawn by native controls with no embedded browser engine.</span></figcaption>
</figure>

## Layout

```ospml
Ui::column [a, b, c]              // children stacked top to bottom
Ui::row [a, b, c]                 // children side by side
Ui::spaced (12, [a, b])           // a column, 12 points between children
Ui::spacedRow (8, [a, b])         // a row, centred on one line
Ui::cluster (8, [a, b])           // a row at its own width
Ui::share a                       // a child that takes the room its row leaves
Ui::layer [page, Ui::slot "alert"] // children drawn over one another
ui::Spacer
ui::Divider
```

`Ui::slot "alert"` is a placeholder the host fills with the region named `alert`. That region refreshes on its own when its signal changes. A zero-size child in a layer, such as an alert, takes no room.

### Section

```ospml
Ui::section ("Limits", "Sizes are in points.", [Ui::pair ("Width", "340"), Ui::pair ("Height", "220")])
```

A bordered surface headed by its title as an eyebrow, with its footer as explanatory text. An empty title or footer draws none.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> a <code>Ui::section</code> card on macOS (SwiftUI) and Windows (WinUI), title, two pairs and a footer</figcaption></figure>

### Screen, split and aside

```ospml
Ui::screen ("Inbox", "3 unread", [Ui::button ("Compose", "edit", Compose), Ui::field ("Search", "", "q", Searched)], [body])
Ui::split [sidebar, detail]                                  // two panes: sidebar and content
Ui::split [sidebar, content, detail]                         // three panes
Ui::aside (list, ui::Trailing, inspector, 340, Resized)      // a list with a resizable inspector
```

A `Split` is the platform's navigation split view. Its first pane is the sidebar, drawn on the theme's `inset` colour. Every other `Screen` is a page on the `canvas` colour. Toolbar buttons join the window toolbar and a toolbar `Field` becomes the platform search field.

A page whose child is a `Rows` list, an `Empty` state, a `Slot` or an `Aside` fits the window and lets that child fill it. Any other page scrolls. No content makes a page taller than its window.

An `Aside` carries its column's width in the store. Dragging the splitter delivers the new width to `Resized`, clamped by `Splitters`: it starts at 340 points and stays between 260 and 640, and the pane beside it never narrows below 340. On a phone the column stacks under the pane, so there is nothing to drag.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> a <code>Split</code> with a sidebar <code>Rows</code> list and an <code>Aside</code> inspector being dragged, light theme, macOS</figcaption></figure>

## Text

```ospml
Ui::text "Body text in the primary tone."
Ui::styled ("Chapter 1", ui::Title, ui::Accent)
Ui::caption "Saved a minute ago"
Ui::rich ([Ui::run ("For all ", "", false), Ui::emphasised ("p", "sourceType", "code")], ui::Lead)
Ui::pair ("Digest", "sha256:ab")
Ui::label ("Recent", "clock")            // text led by a symbol
Ui::icon "globe"                          // a large decorative symbol, hidden from accessibility
Ui::link ("Osprey guide", "https://example.test/guide")
```

`Ui::rich` wraps inline runs as one paragraph. Each `Ui::run (text, ink, italic)` carries its own semantic ink token, so a host never tokenizes the source. A `Link` opens an `https` page in the browser and refuses any other address. It carries no binding.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> every text role from <code>Display</code> to <code>Mono</code> on one page, light and dark</figcaption></figure>

## Status

```ospml
Ui::badge ("Partial", "info", ui::Caution)          // label and symbol carry the meaning
Ui::empty ("inbox", "Nothing here", "Assign a task to see it.")
ui::Progress(label = "Loading", detail = "3 of 10")       // the indeterminate indicator
Ui::meter ("Disk", 30, 120, ui::Caution)              // a bar filled to 30 of 120
ui::Segments(tones = [ui::Good, ui::Danger], label = "2 states")
ui::Swatch(name = "Ink", light = "#111111", dark = "#EEEEEE")
```

A `Meter` is read out by its label, such as the space a folder takes on a disk. The encoder clamps `amount` into `0..total` and makes `total` at least 1, so a host divides safely. `Progress` stays the indeterminate activity indicator. A badge always carries text and a symbol: colour is never the only signal.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> a <code>Progress</code> spinner, two <code>Meter</code> bars and a <code>Segments</code> strip on Android views</figcaption></figure>

## Controls

### Button

```ospml
Ui::button ("Add", "add", Add)                          // a plain, enabled button
Ui::action ("Delete…", "delete", ui::Destructive, true, Delete)
Ui::action ("Save", "check", ui::Prominent, false, Save) // the page's main action, disabled
```

`ButtonRole` is `Prominent`, `Plain`, `Destructive` or `Filled`. `Primary` in a shortcut means Command on Apple systems and Control elsewhere; a typed `Chord` is specified, but `Node` carries none yet.

### Field

```ospml
Ui::field ("Note", store.note, "Type here", Named)     // commits every edit
ui::Field(label = "Password", value = "", prompt = "", secure = true, multiline = false, commit = ui::OnSubmit, bind = Secret)
Ui::multiline ("Draft", store.draft, "Write…", Drafted) // a multiline free-form field
```

`Commit` is `OnEdit` or `OnSubmit`. The host sends the whole text after each edit. A secure field hides its text.

### Toggle and picker

```ospml
Ui::toggle ("Wi-Fi", store.wifi, Switched)
Ui::picker ("Model", [Ui::choice ("a", "A"), Ui::choice ("b", "B")], store.model, Chosen)
```

A toggle delivers the new state as a flag. A picker delivers the chosen key.

### Rows

```ospml
Ui::rows ([
    Ui::entry ("today", "clock", "Today", Ui::text "Stand-up"),
    Ui::entry ("week", "calendar", "This week", Ui::text "Ship 1.4"),
    Ui::item ("done", Ui::text "Done"),
], "today", Selected)
```

Rows have stable keys. A row may lead with a symbol and name a group, and consecutive rows of one group share its heading. In a sidebar, rows are the native source list. Elsewhere they are cards: full-row buttons whose selection shows as an inset tint and an accent outline, never colour alone.

### Tabs

```ospml
ui::Tabs(tabs = [
    Ui::tab ("one", "One", "1.circle", Ui::button ("Go", "play", Go)),
    Ui::tab ("two", "Two", "2.circle", Ui::caption "Second"),
], selected = "two", bind = Tabbed)
```

Each tab carries a key, a label, a symbol and its page. Choosing a tab delivers its key.

### Disclosure

```ospml
Ui::disclosure ("Limits", store.open, Toggled, [Ui::label ("Scope", "info"), Ui::button ("Go", "play", Go)])
```

The expanded flag lives in the store. The host keeps only what it cannot observe, such as an in-progress composition or a scroll offset.

### Alert, dialog and context menu

```ospml
ui::Alert(title = "Delete this note?", message = "This cannot be undone.", visible = store.confirming, dismiss = Dismissed)
Ui::dialog ("Review transcription", Ui::button ("Insert", "", Insert), Dismissed)
Ui::contextMenu (Ui::button ("Select", "package", Select), [Ui::button ("Remove", "delete", Remove)])
```

A presented `Alert` keeps its text until it closes, because a platform cannot rewrite one in place. Newer text waits for the next presentation, and closing sends one dismissal. A `Ui::section` among a context menu's actions becomes one menu of the window's menu bar on a host that has one.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> a destructive <code>Alert</code> over a <code>Dialog</code> on iOS, dark theme</figcaption></figure>

## Frames

`Ui::framed (style, content)` carries layout and presentation from Osprey to every host. Start with `plain` from `Frames` and set named fields:

```ospml
style = Frames::plain
card = style(frameWidth = 430, frameHeight = 440, frameTop = 34, frameRight = 30, frameBottom = 30, frameLeft = 30, frameGap = 24, frameFill = "canvas", frameRadius = 16, frameFont = "serif", frameTextSize = 27, frameShadow = "floating")
Ui::framed (card, Ui::button ("Continue", "", Continue))

Frames::inset (16, 16, 16, 16)        // insets in points, clockwise from the top
Frames::bar 44                        // a fixed-height bar filling its width
Frames::text ("mono", 13, false)      // an intrinsic-width typography frame
```

Zero dimensions take the natural size. `frameHug` keeps intrinsic width, `frameGrow` fills the available space, `frameAlign` positions content vertically (`start`, `center`, `end`) and `frameCross` horizontally (`stretch`, `start`, `center`, `end`). Typography (`frameFont`, `frameTextSize`, `frameItalic`, `frameLineHeight`, `frameTracking`) inherits through nested frames. `frameIconOnly` draws a button's symbol and keeps its accessible label; `frameQuietControls` makes plain buttons transparent; `frameFlatRows` draws rows without cards; `frameScrollY` scrolls a frame's content within its authored bounds. `frameShadow = "floating"` gives a surface a shadow with no horizontal offset, a 20-point vertical offset and a 50-point blur. Unknown names fail explicitly.

## Editors, boards, mathematics and media

```ospml
Editors::editor ("Notes", store.text, store.caret, [Editors::mark (3, true, ui::Danger, "!", "Typo")], Edited, Placed)
Editors::inline ("Search", store.query, 0, Edited, Placed)                 // a compact editor
Editors::focused ("Search", store.query, 0, store.focusEpoch, Edited, Placed) // an epoch increase asks for focus
Boards::board ("strokes", store.strokeCount, true, Stroked, Lassoed)
Maths::typeset (ui::Seq [ui::Sym "α", ui::Sym "<", ui::Num "2"], "α < 2")
Media::image ("cover.png", "The album cover", 120, 80)
Media::video ("reel.mp4", "reel.png", "en", "A demo reel", 12)
```

- **Editor.** A multiline editor with per-line marks and a caret. Each edit delivers the whole text; each caret move delivers its UTF-8 byte offset. A mark names a 1-based line and draws an underline in its tone, a trailing badge and a note.
- **Board.** A writable board. The host holds the strokes in the slices `strokes:0` to `strokes:<count - 1>` and draws them in `chalk` on the `board` token. A finished stroke arrives once, with its width and clock. With the lasso on, the enclosed stroke indices arrive as one message.
- **Mathematics.** `Maths::typeset (tree, spoken)` sends a structured `Math` tree and accessible Unicode text. The Apple host lays it out with bundled STIX Two Math and web hosts render it as MathML.
- **Media.** An image requires alt text. A video shows its poster until the person starts it, never autoplays, turns captions on by default and reports its length on the poster. Neither carries a binding.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> a <code>Boards::board</code> with three strokes and a lasso around two of them, GPUI host, macOS</figcaption></figure>

## Scenes

```ospml
Ui::scene (320.0, 200.0, ["bird"], primitives, Play)   // a unit space, one unit to one pixel
Ui::zoomed (0.5, 1536.0, 828.0, [], primitives, Play)  // a fixed zoom in window pixels per unit
Ui::canvas (primitives, Play)                           // window pixels, origin at the window's top left
Ui::described (scene, elements)                         // attach an accessibility tree
```

A `Scene` is drawn from a list of `Primitive` values: rectangles, discs, line strips, sprites, glyph runs and paths. The host draws one pass per depth and sends keys and pointer positions back through the scene's single binding. The [canvas and scenes](/docs/canvas-and-scenes/) page covers it in full.

## Symbols

Controls accept symbol names as strings. Use the typed `Symbol` union and `Symbols::name`:

```ospml
Ui::button ("Add", Symbols::name ui::Add, Add)     // "add"
Ui::label ("Recent", Symbols::name ui::Clock)      // "clock"
```

`NoSymbol` becomes the empty string. Each host maps the names to its own icon set: Lucide on GPUI, Codicons on the web and VS Code, SF Symbols (or registered artwork) on Apple, Segoe Fluent Icons on WinUI, and Android's own monochrome vector drawables. A symbol a host cannot draw is a visible placeholder, never a guess.

<div class="prose-callout">
  <p><strong>Bundled artwork on Apple.</strong> The Apple host reads an optional <code>symbols.json</code> from the bundled resource root, such as <code>{"moon":"icons/moon.svg"}</code>. Buttons and icons use the registered SVG as template artwork that inherits the surrounding ink. Bundle the artwork's licence with its files.</p>
</div>

## Control numbers

The framework numbers every control that delivers a binding in drawing order, depth first. The host returns only that number and the control's words. Two rules follow from the tree:

- A `Disclosure` binds before the controls it reveals. A `Screen`'s toolbar binds before its children. An `Aside`'s pane binds, then its column, then the splitter. A `Tabs`' page controls bind, then the choice.
- Text, pairs, badges, labels, icons, links, meters, mathematics and media take no number.

The [state and update](/docs/state-and-update/) page shows how a number comes back as a typed message.

## What each host draws

| Host | Draws | Does not draw |
| --- | --- | --- |
| GPUI | Every component kind, one mapping per kind, every colour and space from the theme | Refuses an unknown kind with a visible diagnostic |
| SwiftUI | Every kind, with SF Symbols, STIX Two Math and WebVTT captions | A missing maths font refuses startup |
| WinUI | Every kind, drawn or refused by name, on the system's theme resources | Nothing is guessed: an undrawn kind is a visible diagnostic |
| Android views | text, rich-text, label, icon, badge, pair, link, spacer, divider, progress, meter, segments, swatch, empty, image, scene, button, field, toggle, picker, disclosure, alert, editor, stack, framed, themed, slot, layer, section, screen, split, aside, tabs, dialog, context-menu, rows | math, video and board, each refused visibly |

<img src="/assets/images/macos-agent.png" alt="Osprey Agent running natively on macOS with SwiftUI: a transcript list, a message composer and a toolbar, all native controls" width="2640" height="1720" loading="lazy">

<img src="/assets/images/windows-storage.png" alt="The Storage app running in WinUI on Windows: a sidebar list of folders, a detail pane and a toolbar, drawn with Windows App SDK controls" width="1164" height="741" loading="lazy">

<img src="/assets/images/issue-inbox-ios.png" alt="Issue Inbox running natively on iOS with SwiftUI: a navigation bar, a search field and a list of issue rows" width="1206" height="2622" loading="lazy">

<img src="/assets/images/issue-inbox-android.png" alt="Issue Inbox running natively on Android with Android views: a top app bar, a list of issue rows and a floating action button" width="1080" height="2400" loading="lazy">

<img src="/assets/images/web-bank.png" alt="Talon Bank running in Chromium via WebAssembly: an account list beside a transaction detail, drawn as HTML with Codicons" width="1440" height="960" loading="lazy">

<figure class="media-placeholder"><figcaption><strong>Film to come:</strong> one <code>Ui::split</code> screen with a sidebar, a toolbar, a picker and an alert, drawn in turn by SwiftUI, WinUI, GPUI, Android views and the web host</figcaption></figure>

Next: [State and update →](/docs/state-and-update/)
