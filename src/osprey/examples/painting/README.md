# Painting

![Painting on the FerroUI host, with dashed strokes selected](goldens/ferroui/macos/2-dashed-chosen.png)

A port of the painting example that ships with Zed's GPUI (`examples/painting.rs`). Everything the window shows comes from the Osprey application: the five black quads, the sixteen paths (translucent squares and circles, the Rust logo, a lightning bolt, an Oklab gradient star, a gradient banner, a pie chart, a bevel-joined wave) and the freehand lines you draw.

## Run

```sh
make _ferroui-run APP_DIR=src/osprey/examples/painting   # from this repository's root: the FerroUI host
make -C src/toolchain/targets/windows painting          # from the workspace, Windows: sandboxed on the WinUI host
```

Drag to draw. Hold Shift to draw a straight line from where the drag began. **Dashed** switches every line to a four-on, two-off dash, and **Solid** switches back. **Clear** removes your lines.

## Test

```sh
./target/release/osprey test src/osprey/examples/painting/test
```

Seven tests drive the real `start`/`dispatch` boundary: the original's shape count, drawing, a single press, Shift straightening both ways, dashes and clearing. `make _desktop-app-suites` at this repository's root runs them with the other desktop apps' suites, and `make _ferroui-app-self-test FERROUI_APPS=src/osprey/examples/painting` holds the window to its goldens.
