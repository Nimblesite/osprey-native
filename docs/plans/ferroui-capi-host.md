# The FerroUI host on FerroUI's C ABI, written in Osprey [FERROUI-CAPI-HOST]

The FerroUI host is ~7,500 lines of Rust (`src/toolchain/hosts/ferroui`) that reads the shared bridge rows
and maps them onto FerroUI controls through FerroUI's Rust crates. FerroUI now has a universal C ABI
(`ferroui.h`, crate `ferroui-capi`, [docs/c-abi.md](https://github.com/wieslawsoltes/FerroUI/blob/main/docs/c-abi.md))
with **frames** (`ferro_frame_*`): a tree described again on every update and reconciled by the library.
FerroUI also generates Osprey bindings for it (`bindings/osprey`, docs/osprey.md).

The new host is an Osprey program, not Rust. The application's `ViewStream` effect (`place`, `size`,
`sketch`, `ask`) is handled **in process** by the host entry, so there is no shared bridge or JSON, and no
Rust of ours:

```
Hosting::opened / touched ──ViewStream.place/size/sketch──▶ host entry (Osprey)
   ▲                                                         │ ferro_frame_open/str/f64/on … commit(0)
   └── ferro_frame_dispatcher(tag = binding ordinal) ◀────── libferroui (C ABI)
```

## Checklist

- [x] Build `ferroui-capi` from FerroUI main (`0.7.0-preview.1`); the prebuilt `ferroui-capi-<ver>-<target>.tar.gz`
      archives arrive with FerroUI 0.7
- [ ] Generate the Osprey selection (`ferroui.json`: Window, StackPanel, Grid, TextBlock, Button, TextBox,
      ToggleSwitch, ComboBox, Border, ScrollViewer, Separator, Image) and check it with Osprey 0.38
- [ ] `src/toolchain/hosts/ferroui-capi/entry.ospml`: handles `ViewStream` into rows, writes the rows as a
      frame (one element per row, children by `placedParent`), commits root 0; the dispatcher turns a tag into
      `Hosting::touched` (kind `control`, ordinal, `ferro_frame_event_text`)
- [ ] Map every control kind of `Views` (column, line, label, phrase, press, entry, gap, scroll, layer, toggle,
      picker, option, rule, image, canvas, editor, menu, sheet) and every `Look`/`Fit` field
- [ ] Scenes: a control class registered through `ferro_class_register` that draws `Sketch` primitives
- [ ] Capabilities (`ask`): animate (frame clock), store-read/write/list/delete, cancel
- [ ] Probe, tally, painting and flock run; their `smoke.jsonl` replay passes
- [ ] Kit: `build-kit.sh` links `libferroui` + the Osprey archive; no Rust build of ours
- [ ] Delete `src/toolchain/hosts/ferroui` (Rust), its Cargo workspace entries, CI jobs and caches
- [ ] Switch to the prebuilt FerroUI 0.7 C ABI archive when it is released
