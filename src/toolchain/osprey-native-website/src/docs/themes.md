---
layout: layouts/docs.njk
title: "Themes"
lead: "A theme is an Osprey value: colour tokens with a light and a dark value, a spacing scale and two motion durations. How the framework resolves roles against it, how an appearance change redraws without a message, and how each host maps a token to its own native styling."
section: "Guides"
prevUrl: /docs/canvas-and-scenes/
prevTitle: "Canvas and Scenes"
permalink: /docs/themes/
nextUrl: /docs/bridge/
nextTitle: "The Shared-Memory Bridge"
---

A host holds no style of its own. Every colour, size and space an application shows is decided in Osprey before the frame is written, and a theme is where those decisions live. The host reads the tokens the frame carries and applies them with its native controls.

```ospml
type Token =
    tokenName : string
    tokenLight : string
    tokenDark : string

type Theme =
    tokens : List<Token>
    spacing : List<int>
    feedback : int
    settle : int
```

A `Token` is one semantic colour role as `#RRGGBB` in each appearance. `spacing` is a scale in points. `feedback` and `settle` are durations in milliseconds.

## Give the program its theme

`Surfaces::themed` takes the application's `init`, `update` and regions, and the theme its store is drawn with. The frame tells the theme first, then every region, so a host has the palette before it draws a row.

```ospml
token (name, light, dark) = ui::Token(tokenName = name, tokenLight = light, tokenDark = dark)

(** Flock's light/dark semantic colours, spacing and motion durations. *)
export theme () = ui::Theme(tokens = [token ("accent", "#2F6FED", "#7FA7FF"), token ("caution", "#B86E00", "#FFB454"), token ("good", "#1E7F4F", "#5CD392"), token ("danger", "#C62828", "#FF6B6B"), token ("background", "#F4F6FA", "#14161B"), token ("text", "#111111", "#EEEEEE")], spacing = [4, 8, 12, 20, 28, 36], feedback = 120, settle = 220)

(** Flock as its boundary runs it: the store drawn with its semantic theme. *)
export program () = ui::Surfaces::themed (initial, update, regions, theme ())
```

The theme is asked for on every frame with the current store, so an application may choose it from state: a high-contrast mode, a brand, or a skin a person picked.

## Colour roles

A tone is a semantic role, never a colour. `Text` carries one, and so do a badge, a meter, an editor's mark and a rich text run's ink. The theme resolves each name to a token:

| Tone | Use it for |
| --- | --- |
| `Primary` | Body text and the main ink |
| `Secondary` | Captions, labels beside values, a meter's track |
| `Accent` | The tint: a prominent button, a selected row's outline, a focused field, an active splitter |
| `Good` | Success: a passed check, a positive amount |
| `Caution` | A warning badge, a mark worth a second look |
| `Danger` | A destructive button, a failing mark, a negative amount |

Name your ink token `text`. SwiftUI and Android draw the `Primary` tone with it and fall back to the system ink when it is absent. GPUI looks for a token named `primary` first and then `text`. A tone with no token of its own falls back to the platform's secondary ink.

### The tokens hosts read

Several tokens have a meaning beyond the six tones. A host looks them up by name, and a theme without one keeps the platform's own styling.

| Token | Drawn by the host as |
| --- | --- |
| `text` | The ink of body text and `Primary` text |
| `background` | The fill of a `Ui::themed` subtree |
| `canvas` | The page canvas on Android when there is no `background`; a board's slate when there is no `board` |
| `accent`, `onAccent` | The tint, and the words on a prominent or filled button |
| `secondary` | Muted text and a meter's track |
| `sidebar` | The tint over a split view's first pane |
| `divider` | The seam of a splitter and a rule |
| `surface`, `border` | A text field's fill and its border |
| `outline` | A badge's outline |
| `codeFill` | The background of an inline code run |
| `board`, `chalk` | A writable board's slate and its strokes; `Themes::boardTokens` names them in that order |

```ospml
ink = Themes::named (theme, "text")           // Success (Token …) or Error "…"
```

`Views::colour "#RRGGBB"` packs a token's colour for a plain view row's `Look`, so Tally can keep both its palettes in one function and let the store choose:

```ospml
palette night = match night
    true => Palette(paper = "#10141F", words = "#F2F4FA", accent = "#7AD7F0", onAccent = "#06222B", quiet = "#232A3B")
    false => Palette(paper = "#FBFAF7", words = "#1B2230", accent = "#0B6E8A", onAccent = "#FFFFFF", quiet = "#E8E6E0")

page colours = ui::Look(ink = Views::colour colours.words, fill = Views::colour colours.paper, points = 0.0, inset = 32.0, gap = 18.0, corner = 0.0, heft = 400)
```

<div class="prose-grid-2">
  <div class="prose-card">
    <p><strong>Light</strong></p>
    <p><code>#F4F6FA</code> paper, <code>#111111</code> ink, <code>#2F6FED</code> accent. A theme's <code>tokenLight</code> values.</p>
  </div>
  <div class="prose-card">
    <p><strong>Dark</strong></p>
    <p><code>#14161B</code> paper, <code>#EEEEEE</code> ink, <code>#7FA7FF</code> accent. The same tokens' <code>tokenDark</code> values.</p>
  </div>
</div>

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> one page, the probe's counter and note, in light and dark on macOS (SwiftUI), from the same theme</figcaption></figure>

## Scope a palette to a subtree

`Ui::themed` gives part of the screen its own palette. The frame tells the subtree as a `themed` record carrying a whole theme, and hosts draw what is inside with those tokens instead of the root's.

```ospml
scoped = Ui::themed (ui::Theme(tokens = [ui::Token(tokenName = "text", tokenLight = "#000000", tokenDark = "#FFFFFF")], spacing = [4, 10, 16], feedback = 140, settle = 240), Ui::text "Scoped")
```

The frame tells it as `{kind="themed",theme={tokens=[{name="text",light="#000000",dark="#FFFFFF"}],spacing=[#4,#10,#16],feedback=#140,settle=#240},body={kind="text",…}}`. The scoped theme replaces the root's for that subtree, so name in it every token its content uses.

## Check the contrast

Contrast is computed in Osprey, with the WCAG 2 relative luminance and ratio, so a test can hold a palette to a standard:

```ospml
expect (Contrast::ratio ("#000000", "#FFFFFF") > 20.99, true)
expect (Contrast::ratio ("#777777", "#777777") < 1.0001, true)

(** The contrast between a tone and the paper it is read on, in the light appearance. *)
onPaper (theme, tone) =
    ink = Themes::named (theme, tone)
    paper = Themes::named (theme, "background")
    match ink
        Error _ => 0.0
        Success words => match paper
            Error _ => 0.0
            Success page => Contrast::ratio (words.tokenLight, page.tokenLight)
```

A ratio of 4.5 or more passes WCAG 2 AA for body text, and 3 or more for large text. Meaning never rests on colour alone: a badge always carries text and a symbol, and a selected row shows an inset tint and an accent outline.

## Type roles

A `TextRole` names a place in the type scale; the host resolves it to its platform's fonts. A frame's typography (`frameFont`, `frameTextSize`, `frameItalic`, `frameLineHeight`, `frameTracking`) inherits through nested frames and applies to text, editors and mathematics.

| Role | SwiftUI, points and weight | WinUI style |
| --- | --- | --- |
| `Display` | 34, semibold | `DisplayTextBlockStyle` |
| `Large` | 28, semibold | `TitleLargeTextBlockStyle` |
| `Title` | 20, semibold | `TitleTextBlockStyle` |
| `Heading` | 16, semibold | `SubtitleTextBlockStyle` |
| `Lead` | 15, regular | `SubtitleTextBlockStyle` |
| `Headline` | 13, semibold | `BodyStrongTextBlockStyle` |
| `Body` | 13, regular | `BodyTextBlockStyle` |
| `Callout` | 12, regular | `BodyTextBlockStyle` |
| `Caption` | 11, regular | `CaptionTextBlockStyle` |
| `Eyebrow` | 11, semibold, uppercased on Android | `CaptionTextBlockStyle` |
| `Mono` | 12, the platform's monospaced face | Cascadia Mono or Consolas |

GPUI keeps to its kit: a `Title` is extra large and semibold, a `Caption` small, and the rest the base size. A frame may also name a family, `serif`, `sans` or `mono`, and on Apple an application can bundle its own faces in a `fonts` folder.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> every text role from <code>Display</code> to <code>Mono</code> on one page, side by side on macOS and Windows</figcaption></figure>

## Spacing and motion

`spacing` is a list of steps in points. Hosts read the second step (`spacing[1]`) as their default gap between stacked children, and fall back to 8 when a theme gives none. A `Framed` node's `frameGap` sets its own gap in points and overrides the scale for that frame.

`feedback` and `settle` are motion durations in milliseconds, told beside the tokens. The web host writes them as CSS custom properties, `--osp-motion` and `--osp-settle`, and uses the first for its button, switch and disclosure transitions. The system's Reduce Motion preference always wins in the host.

## Light and dark

Both appearances travel in one frame, so the application never tracks which one is showing. Each token carries its light and its dark value, and a host picks by the current system appearance:

- GPUI reads the window's appearance, `Dark` or `VibrantDark`.
- SwiftUI reads the environment's `colorScheme`.
- Android reads the configuration and sends an appearance event when it changes.
- The web host writes each token as a CSS `light-dark()` colour.

When the appearance changes, the host sends an `appearance` event. The framework records it in `surfaceDark` and draws the same store again. No message reaches `update`, and nothing changes in the store. `init` receives the appearance as `Context.hostDark`; every later `update` gets that same context with the clock advanced.

```ospml
night = Probes::sent (Probes::started (), touchOf (Hosting::appearance, 0, "", true))
expect (night.surfaceDark, true)
```

An application may still keep an appearance flag in its store, as Tally's `Restyled` action does, to restyle on demand. With a theme, it does not need to.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the Storage app on macOS switching from light to dark as the system appearance changes, with the store unchanged</figcaption></figure>

<img src="/assets/images/talon-mac.webp" alt="Talon Bank on macOS in dark mode with a lime accent: a balance heading, Deposit, Withdraw and Transfer buttons, a tabs bar and an activity list with green and red amounts, all drawn with native controls from the theme's tokens" width="1400" height="937" loading="lazy">

<img src="/assets/images/storage-macos.png" alt="The Storage app on macOS in dark mode: a disk usage card with a red meter, a segmented bar in blue, purple, orange and red, and a list of the largest items, each with a coloured rule" width="1920" height="1080" loading="lazy">

## How each host maps a token

| Host | Maps a token to |
| --- | --- |
| GPUI | An `Rgba` looked up by name in the current appearance; a missing token falls back to the kit theme's colours |
| SwiftUI | A `Color` from the token's `#RRGGBB`; tones map to tokens as above, and a destructive button reads `danger`, a prominent one `onAccent` |
| WinUI | A tone maps to a system theme resource: `Secondary` to `TextFillColorSecondaryBrush`, `Accent` to `AccentTextFillColorPrimaryBrush`, `Good` to `SystemFillColorSuccessBrush`, `Caution` to `SystemFillColorCautionBrush`, `Danger` to `SystemFillColorCriticalBrush`; a themed subtree reads its `background` and `text` tokens |
| Android views | An `Int` colour looked up by name; the page canvas is `background`, else `canvas`, else the system background |
| Web | A CSS custom property `--osp-brand-<name>` holding `light-dark(light, dark)`, with aliases: `primary` to `text`, `secondary` to `muted`, `outline` to `border`, `surface` to `surface` and `raised`, `accent` to `accent` and `accent-strong` |

A malformed value draws nothing rather than a colour of the host's choosing. Every host accepts exactly `#RRGGBB`; the web host also requires a token name to start with a lowercase letter and to stay within 32 characters, and a duration to lie between 0 and 10,000 milliseconds.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the browser's developer tools over the web host, showing the <code>--osp-brand-accent</code>, <code>--osp-text</code> and <code>--osp-motion</code> declarations the theme produced</figcaption></figure>

## Show a palette with a swatch

`ui::Swatch(name, light, dark)` draws one token in both appearances, so a settings page can show the palette it offers:

```ospml
ui::Swatch(name = "Ink", light = "#111111", dark = "#EEEEEE")
```

It carries no binding, like every other piece of static content.

<figure class="video-card">
  <video controls preload="metadata" poster="/assets/videos/osprey-native-bridge-poster.jpg">
    <source src="/assets/videos/osprey-native-bridge.mp4" type="video/mp4">
    <track src="/assets/videos/osprey-native-bridge.en.vtt" kind="captions" srclang="en" label="English" default>
    <track src="/assets/videos/osprey-native-bridge.chapters.vtt" kind="chapters" srclang="en" label="Chapters">
  </video>
  <figcaption><strong>Every colour decided in Osprey</strong><span>The bridge film shows a frame of rows in which every colour, size, space and flag is already decided, and each host applying them while holding no style of its own. The chapters jump to the rows being written and to each host reading them.</span></figcaption>
</figure>

<figure class="media-placeholder"><figcaption><strong>Film to come:</strong> one theme edited in Osprey, a token renamed, a dark value changed and a spacing step widened, then the same page redrawn on SwiftUI, WinUI, GPUI, Android views and the web</figcaption></figure>
