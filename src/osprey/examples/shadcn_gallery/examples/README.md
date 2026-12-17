# Gallery examples

Each file in `src` is one of upstream's `examples/base/<name>.tsx`, built only from `@osprey/shadcn` components. `tests` holds every one to upstream's own page: where each part stands, what it says and how it looks.

## Write a component

One module per upstream file: `base/ui/dialog.tsx` is `packages/shadcn/ui/src/dialog.ospml`, `module Dialog`. `button.ospml` and `item.ospml` are the pattern.

- A part drops the component's name: `DialogTitle` is `Dialog::title`, and `Dialog` itself is `Dialog::root`.
- A part takes `kids`, or `(props, kids)` when it has typed props. Each prop value is a function: `Button::outline ()`.
- The classes come from `Slot` and `BaseProp`. Never copy a class list from a `cn-*` style into a module.
- `render={<Button />}` is `Elements::also (button, SlotDialogTrigger)`.
- State is data: `Elements::keeping` holds it, `pressing` changes it, `marked` and `opened` show it, `floating` draws a popup while it is on.

## Write an example

- File `button_demo.ospml`, `module ButtonDemo`, one `export view ()`, in upstream's order with upstream's words and classes.
- Something missing from a component goes into the component, never into the example.
- Icons are `Elements::icon (shadcn_ui::IconArrowUp, "size-4")`. An icon-only control needs `Elements::called (control, "Submit")`.

## Check

```sh
UPDATE=1 osprey test src/osprey/examples/shadcn_gallery/examples/tests  # writes the registry
ONLY=button osprey test src/osprey/examples/shadcn_gallery/examples/tests
```
