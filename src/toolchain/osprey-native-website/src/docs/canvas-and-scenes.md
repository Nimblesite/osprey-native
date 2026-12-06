---
layout: layouts/docs.njk
title: "Canvas and Scenes"
lead: "Drawing a scene with rectangles, discs, strips, sprites, lettering and paths in the application's own unit space, taking its keys and pointer back as typed input, animating it from the frame clock, and describing it to assistive technology."
section: "Guides"
prevUrl: /docs/capabilities/
prevTitle: "Capabilities"
nextUrl: /docs/themes/
nextTitle: "Themes"
permalink: /docs/canvas-and-scenes/
---

A `Scene` is a surface your application paints itself. It is a list of `Primitive` values in a unit space you choose, and the host turns each one into a GPU shape. Nothing in it is a platform control, so the same scene looks the same everywhere: a game field, a timeline, a node graph or a piano keyboard.

The scene sits in your view like any other component. It is one node with one binding, and that binding is where its keys and pointer come back.

```ospml
// Three window units per field unit: the app owns this scale, and a resize never changes it.
fieldZoom = 3.0

(** The 320 by 200 field at the app's own scale; every primitive is drawn, so no atlas is needed. *)
export field () = Ui::zoomed (fieldZoom, 320.0, 200.0, [], sceneShapes (worldSlice ()), Play)
```

## Scene constructors

| Constructor | Unit space | Use it for |
| --- | --- | --- |
| `Ui::scene (width, height, atlas, primitives, play)` | One unit is one window pixel, from the region's top left | A surface that should not scale |
| `Ui::zoomed (zoom, width, height, atlas, primitives, play)` | `zoom` window pixels per unit, whatever the window's size | A design drawn at one size and shown at another |
| `Ui::canvas (primitives, play)` | Window pixels | Painting in window coordinates, as GPUI's own painting example does |
| `Ui::described (scene, elements)` | The scene's own, unchanged | Any scene a person should navigate without sight: it attaches an accessibility tree |

Scale is a property of the application, never of the host. The `zoom` you give is the exact scale at every window size. A host never fits, caps or shrinks a scene to its region: a smaller window clips the canvas and a larger one shows more of it.

<div class="prose-callout">
  <p><strong>Known defect.</strong> The GPUI host still shrinks a scene that would clip, which breaks this contract. The other hosts honour it.</p>
</div>

## Shapes

Every primitive carries a position and size in scene units, an angle in radians where it turns, a packed `0xRRGGBBAA` colour and a `depth`. Positions name a shape's centre for a rect, a disc or a sprite, and a baseline's start for glyphs.

```ospml
// Depth layers: 0 ground, 1 markings, 2 birds, 3 hawks and the dog, 4 text.
meadowColour () = Scenes::rgb (24, 44, 33)
penColour () = Scenes::rgba (92, 211, 146, 46)            // a translucent pen
fenceColour () = Scenes::rgb (196, 160, 104)
labelColour () = Scenes::rgba (230, 240, 232, 200)

birdShape b = Scenes::disc (b.birdX, b.birdY, 1.3, birdColour (), 2)

ground () = [Scenes::rect (160.0, 100.0, 320.0, 200.0, 0.0, meadowColour (), 0), Scenes::rect (305.0, 100.0, 30.0, 200.0, 0.0, penColour (), 0), Scenes::strip ([290.0, 0.0, 290.0, 200.0], fenceColour (), 1.2, 1), Scenes::glyphs ("PEN", 294.0, 4.0, 7.0, labelColour (), 4)]
```

| Constructor | Draws |
| --- | --- |
| `Scenes::rect (x, y, w, h, angle, color, depth)` | A filled rectangle `w` by `h`, centred on `x`, `y` and rotated by `angle` |
| `Scenes::disc (x, y, radius, color, depth)` | A filled circle |
| `Scenes::strip (points, color, stroke, depth)` | A polyline through `points`, given flat as `x0, y0, x1, y1, …`, `stroke` units wide |
| `Scenes::sprite (index, x, y, w, h, angle, color, depth)` | The atlas image at `index`, tinted by `color` |
| `Scenes::glyphs (text, x, y, size, color, depth)` | Text with its baseline starting at `x`, `y`, `size` units tall |
| `Scenes::lettering (text, x, y, size, color, anchor, weight, depth)` | A text run in the system font: `anchor` 0 left, 1 centre or 2 right edge at `x`; `weight` 400 regular or 600 semibold |
| `Scenes::path (steps, outline, paint, depth)` | A filled or stroked path |
| `Scenes::moved (steps, outline, paint, moveX, moveY, scale, depth)` | The same path, translated and then scaled |

The host draws one pass per depth, lower layers first. Shapes on one depth keep their list order, so the dog's halo goes before its body:

```ospml
dogShapes player = [Scenes::strip (ring player, playerHalo (), 0.6, 1), Scenes::disc (player.playerX, player.playerY, 4.5, playerHalo (), 3), Scenes::disc (player.playerX, player.playerY, 2.2, playerColour (), 3)]

// The herding radius (forty units) drawn as a 24-segment ring.
ringPoint (player, out, i) =
    turn = toFloat i * 0.261799
    listConcat out [player.playerX + cos turn * 40.0, player.playerY + sin turn * 40.0]

ring player = range (0, 25) |> fold [] (\(out, i) => ringPoint (player, out, i))
```

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> Flock's field in the GPUI host at zoom 3: the meadow and pen on depth 0, the fence on depth 1, birds on depth 2, the dog and its ring on depth 3, "PEN" on depth 4</figcaption></figure>

### Sprites

A scene's atlas is a list of image names. A sprite names one by index, so one list draws five hundred birds from one picture:

```ospml
Ui::scene (40.0, 20.0, ["bird"], [Scenes::disc (5.0, 5.0, 2.0, Scenes::rgb (0, 0, 255), 0), Scenes::sprite (0, 9.0, 9.0, 2.0, 2.0, 0.0, Scenes::rgb (255, 255, 255), 1)], Load)
```

Pass `Scenes::rgb (255, 255, 255)` to draw the image as it is. A sprite whose image a host cannot find is drawn as a visible placeholder in its tint, never skipped.

### Paths

A path is a list of builder steps, an outline and a paint. Curves name their end point first, then their control points, as a path builder takes them.

```ospml
// A translucent square: four corners and a close.
square (left, colour) = fill [ui::MoveTo(toX = left, toY = 50.0), ui::LineTo(toX = left + 80.0, toY = 50.0), ui::LineTo(toX = left + 80.0, toY = 130.0), ui::LineTo(toX = left, toY = 130.0), ui::Close] (solid (Scenes::hex (colour, 0.5)))

// A circle as two half arcs from its right-hand point.
circle centre = fill [ui::MoveTo(toX = centre + 30.0, toY = 85.0), ui::ArcTo(radiusX = 30.0, radiusY = 30.0, rotation = 0.0, large = false, sweep = false, toX = centre - 30.0, toY = 85.0), ui::ArcTo(radiusX = 30.0, radiusY = 30.0, rotation = 0.0, large = false, sweep = false, toX = centre + 30.0, toY = 85.0), ui::Close] (solid (Scenes::hex (16711680, 0.5)))

// A filled polygon with four corners, in the original's exact colour.
bolt () = fill [ui::Polygon(corners = [150.0, 300.0, 200.0, 225.0, 200.0, 275.0, 250.0, 200.0], closed = false)] (solid (Scenes::hex (1920728, 1.0)))
```

| Step | Means |
| --- | --- |
| `MoveTo (toX, toY)` | Start a new subpath here |
| `LineTo (toX, toY)` | A straight line |
| `CurveTo (toX, toY, ctrlX, ctrlY)` | A quadratic curve to the end, bending through one control point |
| `CubicTo (toX, toY, ctrlAX, ctrlAY, ctrlBX, ctrlBY)` | A cubic curve through two control points |
| `ArcTo (radiusX, radiusY, rotation, large, sweep, toX, toY)` | An SVG-style elliptical arc |
| `Polygon (corners, closed)` | Many points at once, flat `x, y` pairs |
| `Close` | Close the subpath |

An `Outline` is `Fill` or `Line (width, dashes, bevel)`. A `Paint` is a solid `Tint` or a two-stop linear gradient. `Rgb` and `Hsl` are both float tints from 0 to 1, so a host keeps the exact value.

```ospml
black () = ui::Hsl(hue = 0.0, saturation = 0.0, lightness = 0.0, opacity = 1.0)
solid tint = ui::Solid(tint = tint)
fill steps paint = Scenes::path (steps, ui::Fill, paint, 1)

// A wave as one stroked line with bevel joins.
wave () = Scenes::path (range (1, 50) |> fold [ui::MoveTo(toX = 40.0, toY = 420.0)] wavePoint, ui::Line(width = 1.0, dashes = [], bevel = true), solid (green ()), 1)

// The star: ten line segments filled with an Oklab gradient.
star () = fill [ui::MoveTo(toX = 350.0, toY = 200.0), ui::LineTo(toX = 370.0, toY = 260.0), …, ui::LineTo(toX = 350.0, toY = 200.0)] (ui::Linear(angle = 180.0, from = Scenes::hex (16436245, 1.0), fromAt = 0.7, to = Scenes::hex (13987084, 1.0), toAt = 1.0, oklab = true))

// The logo, scaled to 0.9 and moved into place.
logo () = Scenes::moved (Logo::steps (), ui::Fill, solid (black ()), 10.0, 200.0, 0.9, 1)
```

`Scenes::rgb` packs an opaque colour, `Scenes::rgba` adds an alpha from 0 to 255, and `Scenes::hex (0xRRGGBB, alpha)` gives a float tint for paints. For plain view rows, `Views::colour "#RRGGBB"` packs the same colour for a `Look`.

<img src="/assets/images/macos-synth.png" alt="Perception, a modular audio studio, on macOS: oscillator, filter, LFO, master and scope modules joined by orange, purple and teal cables, each drawn as a scene with discs for ports and paths for cables, beside a piano keyboard" width="2304" height="1512" loading="lazy">

<img src="/assets/images/chromecast-player.webp" alt="A media player drawn as a light pastel canvas: a translucent disc of overlapping coloured wedges, the lettering Choose an audio file, a picker, a scrubber and an orange play button" width="868" height="1114" loading="lazy">

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the Painting port's window in the GPUI host: five black quads under translucent squares and circles, the gradient star, the pie, the wave, and two freehand lines, one dashed</figcaption></figure>

## Keys and pointer

A scene has one binding. The host sends its input through that binding as `Controlled` messages, and `Inputs::route` takes the `Input` apart:

| Input | Carries | Sent when |
| --- | --- | --- |
| `Key` | the key's name and whether it went down | A key is pressed or released over the scene |
| `Pointer` | `x`, `y` in scene units, whether the button is down, whether Shift is held | The pointer moves, presses or releases over the scene |
| `Viewed` | the region's width and height in scene units | The scene first shows and whenever its region changes size |
| `ContextClick` | `x`, `y` in scene units | A secondary click on the scene |

Positions arrive in scene units, so your rules never see a pixel. Painting straightens a line while Shift is held, exactly as GPUI's original does:

```ospml
// As the original: with Shift held, a drag keeps the start point's y when it moved more across than down, else its x.
straight (sketch, x, y, shift) =
    dx = x - sketch.startX
    dy = y - sketch.startY
    match shift == false
        true => [x, y]
        false => match abs dx > abs dy
            true => [x, sketch.startY]
            false => [sketch.startX, y]

(** Applies one canvas pointer event in window pixels. *)
export pointer (store, x, y, down, shift) = Runtime::step (store(sketch = pressed (store.sketch, x, y, down, shift)))

controlled (store, action, input) = match action
    Draw => Inputs::route (input, \(_, _) => Runtime::step store, \(x, y, down, shift) => Drawing::pointer (store, x, y, down, shift), \(_, _) => Runtime::step store, \(_, _) => Runtime::step store)
    _ => Runtime::step store
```

Flock reads keys the same way: arrow keys move the sheepdog while held, and `P` or Escape pauses:

```ospml
Play => Inputs::route (input, \(name, down) => Simulation::key (store, name, down), \(x, y, down, _) => Simulation::pointer (store, x, y, down), \(_, _) => Runtime::step store, \(_, _) => Runtime::step store)
```

The framework checks each number before your `update` sees it. A scene sent a value that is not finite is refused, the same store is drawn again and the reason goes to the host as a diagnostic. A control that is not a scene refuses scene input, and a scene refuses a control's words:

```ospml
expect (sceneSaid (scene, sceneKeyInput ("ArrowLeft", true)), "key ArrowLeft true")
expect (sceneSaid (scene, scenePointerInput (12.5, 3.0, false, false)), "pointer 12.5 3.0 false false")
expect (sceneSaid (scene, sceneViewInput (1536.0, 1008.0)), "viewed 1536.0 1008.0")
notScene (ui::Tap(action = Load), sceneKeyInput ("ArrowLeft", true))       // "A non-scene control was sent a value of the wrong kind"
```

## Animation

Nothing in the host steps a simulation. Your application asks for the frame clock with the `Animate` capability, and every display refresh then reaches `update` as a `Frame` message carrying the seconds since the previous one. `update` moves the store, and the scene's region refreshes like any other.

```ospml
(** Starts round one, the frame clock and the bounded high-score read. *)
export initial context = Runtime::asking (Simulation::sizedStore (Simulation::launchSize context.arguments), [Requests::ask ("clock", ui::Animate(animated = true)), Requests::ask ("scores:read", ui::StoreRead(readName = "flock-scores.json", readLimit = 4096, readSlice = "scores"))])

// The frame handler: elapsed seconds move the world.
\(elapsed) => Simulation::frame (store, elapsed)
```

Turn the clock off the same way, with `Animate(animated = false)`. A frame event with a negative or non-finite elapsed time is refused.

The frame carries the scene as fixed rows: each shape is one `SceneShape` row of 88 bytes, with its text beside it, written once and read in place. The framework's bench runs 120 frames of 5,000 sprites in 0.87 s on an M-series Mac, about 7 ms a frame with `update` included. `src/toolchain/hosts/gpui/bench` measures the framework's per-frame cost on its own.

<figure class="media-placeholder"><figcaption><strong>Film to come:</strong> Flock at 5,000 birds: the scene repainting on each frame event, with the frame time readout from <code>run.sh --bench</code></figcaption></figure>

## Accessible scene elements

A drawn scene has no controls for a screen reader to find, so a scene can carry its own tree. `Ui::described` attaches a list of `Accessible` elements to a scene, each with its bounds in scene units. Any other node passes through unchanged.

```ospml
// One element: its role, spoken label, box, value, range, and whether it is movable or chosen.
accessibleOf item = ui::Accessible(accessRole = item.role, accessLabel = item.label, accessLeft = item.left, accessTop = item.top, accessWidth = item.wide, accessHeight = item.tall, accessValue = item.value, accessMin = item.least, accessMax = item.most, accessMovable = item.movable, accessSelected = item.chosen)

Ui::described (Ui::scene (40.0, 20.0, ["bird"], [Scenes::disc (5.0, 5.0, 2.0, Scenes::rgb (0, 0, 255), 0), Scenes::sprite (0, 9.0, 9.0, 2.0, 2.0, 0.0, Scenes::rgb (255, 255, 255), 1)], Load), mapList (sceneElements (), accessibleOf))
```

| Role | Announced as | Use it for |
| --- | --- | --- |
| `Pressable` | `button` | A hit area that fires when pressed |
| `Slidable` | `slider` | A hit area with a value between `accessMin` and `accessMax` |
| `Popup` | `popup` | An area that opens a menu |
| `MenuItem` | `menuitem` | One item of an open menu, `accessSelected` when it is the current choice |
| `Unannounced` | `none` | A backdrop the reader should skip |

A host maps the tree to its platform's accessibility API and tests read the same tree by label. A hidden or disabled control is omitted, so neither a person nor an agent can trigger an illegal action. The [accessibility and testing](/docs/testing-and-accessibility/) page shows the tree being driven by label.

<figure class="media-placeholder"><figcaption><strong>Screenshot:</strong> the macOS Accessibility Inspector over a described scene, listing "Play" as a button and "Volume" as a slider at 50%</figcaption></figure>

## Scenes on each host

| Host | Draws a scene with |
| --- | --- |
| GPUI | A painter of quads, paths, strips and glyphs; shapes of one depth share one GPU layer |
| FerroUI | FerroUI's own drawing context: rects, discs, strips, sprites, glyphs, lettering and paths with gradients and dashes |
| SwiftUI | `SharedScene` and `SharedScenePaint`, with sprites, paths, gradients and arcs |
| WinUI | A WinUI `Canvas` painted from the scene rows through `Scenery` and `ScenePaint` |
| Android views | Rects, discs, strips, sprites, glyphs, lettering and paths with fills, strokes, dashes, gradients and SVG arcs |
| Web | The shared renderer's canvas, with relative image sources resolved against the page |

<figure class="video-card">
  <video controls preload="metadata" poster="/assets/videos/osprey-rust-ui-framework-without-rust-poster.jpg">
    <source src="/assets/videos/osprey-rust-ui-framework-without-rust.mp4" type="video/mp4">
    <track src="/assets/videos/osprey-rust-ui-framework-without-rust.en.vtt" kind="captions" srclang="en" label="English" default>
    <track src="/assets/videos/osprey-rust-ui-framework-without-rust.chapters.vtt" kind="chapters" srclang="en" label="Chapters">
  </video>
  <figcaption><strong>Every shape from Osprey</strong><span>GPUI's own painting example, ported: translucent squares, two arcs that make a circle, a gradient star, a pie and freehand lines you draw with the mouse. The chapters jump to the pointer rules and to the shapes as data.</span></figcaption>
</figure>

Next: [Themes →](/docs/themes/)
