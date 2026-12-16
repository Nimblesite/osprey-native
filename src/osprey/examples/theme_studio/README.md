# Theme Studio

Make a shadcn theme and see at once whether people can read it. Choose a hue, a strength, a lightness and a corner radius. Sixteen real shadcn components redraw in your theme, with no browser.

When text is too faint, Theme Studio says which components fail and by how much. **Make it readable** moves your colour to the nearest lightness that meets WCAG AA, and keeps its hue and strength. Then paste the CSS it shows into your project.

## Run it

From this folder:

```sh
osprey test test          # the suite: no window, no host
osprey . --check          # type-check the app
```

`self-test.json` drives the app through a real host by label and takes the pictures in `goldens/`.

## How it is built

| File | What it does |
| --- | --- |
| [`src/recipes.ospml`](src/recipes.ospml) | Your choices, the shadcn theme they make, its CSS and the mend |
| [`src/board.ospml`](src/board.ospml) | The components: styled by `@osprey/shadcn`, drawn as shapes and checked for contrast |
| [`src/view.ospml`](src/view.ospml) | The page: the board, the choices and the report |
| [`src/app.ospml`](src/app.ospml) | What each control does |

## Accessible by design

- Every component on the board is a named button in the accessibility tree, at least 24 units high.
- The component you pick has an outline, never colour alone. Every verdict is written out beside its symbol.
- The studio's own text meets WCAG AA in light and dark, whatever theme you make.

The suite works out each contrast again with WCAG's formula, so the app never marks its own work.
