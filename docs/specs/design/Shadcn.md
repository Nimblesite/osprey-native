# shadcn for Osprey [SHADCN-PACKAGE]

**Status:** Layer 1 package, C ABI and standalone wasm32 are implemented at `shadcn@4.24.1` (`new-york-v4`); Osprey Native component bindings follow in [design-native](../../plans/design-native.md). Overview: [design systems](README.md). Core contract: [DesignCore](DesignCore.md). Questions: [review](../../reports/design-system-review.md).

`@osprey/shadcn` is one design system: tokens, variants and styles built on the kit.

## Upstream [SHADCN-PIN]

Pinned to **`shadcn@4.24.1` (`new-york-v4`, commit `a3ba5d44947e53034ac124f728e20b3b5b20e53f`)**, recorded in `Shadcn::release ()` and verified by `src/osprey/packages/shadcn/tests/oracle/stage.ospml`. Every component's shadow, focus ring, padding and state colours come from its upstream source and are held pixel-for-pixel against headless Chromium. shadcn is [MIT licensed](https://github.com/shadcn-ui/ui/blob/main/LICENSE.md): `src/osprey/packages/shadcn/NOTICE.md` credits shadcn, sonner and Tailwind and ships in every package and C archive alongside `LICENSE`.

## Gallery [SHADCN-GALLERY]

**[SHADCN-GALLERY-ONLY] The only thing allowed in the gallery is `@osprey/shadcn`, running as Osprey compiled to wasm.** There is no interim version. A component that is not ported is absent.

**[SHADCN-ACCORDION-ROOM] Everything copies shadcn exactly, with one exception, by the user's order of 17 December 2026: the Accordion's focus ring gets room.** Upstream's ring hugs the question and touches the answer. Ours reaches 8 points past the question at each side (`-mx-2 px-2`) and the answer starts 4 points lower (`pt-1`). The golden test gives upstream's file the same two changes, so every other pixel is still held to upstream.

- **A direct port** of shadcn's own gallery, [ui.shadcn.com/docs/components](https://ui.shadcn.com/docs/components): every page, tab, section, preview and word, such as [Radix UI's Popover](https://ui.shadcn.com/docs/components/radix/popover). ❌ our own samples, layout or text.
- **[SHADCN-GALLERY-FERROUI] Painted by FerroUI.** The Osprey app produces scene frames from the library's styles. FerroUI's pinned browser backend runs in WebAssembly and renders those frames to the gallery's canvas. The desktop gallery renders the same frames through the FerroUI desktop host.
- **❌ Imitations.** No gallery component, preview or page drawn in HTML, CSS, JavaScript, React or a picture. The gallery's host page holds the canvas and what loads it. The same holds for every other page of the website: `/shadcn/` is plain prose in the site's own styles.
- **Accessible all the same.** A canvas is silent to a screen reader, so the module also gives the browser its one semantic tree (role, label, value, state, action), as invisible elements kept in step with the canvas. Typing, input methods and paste go through an invisible native field. These elements never draw a component.
- **Held by tests.** The embedded browser journey verifies that FerroUI WebAssembly rendered the canvas and that pointer and keyboard actions change the Accordion on that canvas. The gallery tests enforce the pinned inventory of upstream pages and previews and reject look-alike markup.

### Gallery rules

- **[SHADCN-GALLERY-WHOLE]** Every page, section, preview and word. ❌ invented text, merged samples, "representative" subsets.
  A test lists upstream's pages and previews at the pin, and fails while one is missing here.
- **[SHADCN-GALLERY-OSPREY]** One Osprey program paints the page, the previews and the controls with `@osprey/shadcn`: as wasm on one
  canvas in a browser, and on FerroUI's canvas in a desktop window. ❌ a copy in HTML, CSS, JavaScript or pictures. Beside the canvas
  are only the invisible semantic tree and the invisible field that takes typing.
- **[SHADCN-GALLERY-PAGE]** A page has what upstream's has: the sidebar with every component, title, description, Copy Page, previous
  and next, the Base UI, React Aria and Radix UI tabs, each preview in its frame with View Code, Installation, Usage, Composition, each example's section and the API reference.
  Each page has its own address.
- **[SHADCN-GALLERY-CODE]** View Code shows the Osprey source that draws that preview, read from the file that is compiled.
  Installation and Usage say how to do it in Osprey.
- **[SHADCN-GALLERY-COPY-PAGE]** Copy Page writes the current article's pinned source to the clipboard. On the index it expands both
  component lists, as upstream does. The canvas shows a check once the host confirms the write.
- **[SHADCN-PORT-PROGRESS]** The website's meter and the Components index say how far the port has come, from the same counts: each
  of upstream's previews the gallery shows, and those whose picture matches upstream's. Every component the index lists that upstream
  previews has a chip under its name: Finished (every preview live and matching), Working (every preview live), Partly working N/M
  (N of M live) or Not started (none live). Its link's accessible name says the same in words. The examples suite regenerates the
  counts (`examples_ported.ospml`) and fails while the committed file differs.
- **[SHADCN-GALLERY-SAME]** Each preview is compared with upstream's own, drawn in Chromium at the pin, light and dark, at rest and in
  each state, through `osprey-native goldens`. A person looks at each pair before it is ticked.
- **[SHADCN-GALLERY-MOTION]** Everything that moves upstream moves here the same way: same property, distance, time and curve, on
  the web and FerroUI. A still picture cannot prove it.
- **[SHADCN-GALLERY-WORKS]** Each preview does what upstream's does by pointer, keyboard and touch, and meets WCAG 2.2 AA.
  Where upstream's own look fails WCAG, ours is fixed and the difference is listed here.
  The English and Arabic payment table checkboxes name their own email address so assistive technology can distinguish rows.
- **[SHADCN-GALLERY-PROVED]** `ShippedProofs.lean` and `TilingProofs.lean` are about the code that ships, not a copy of it: colour,
  contrast and page-tile maths, and, as Osprey's proof route reaches them, popup placement and open, closed and focus states. `make design-proofs`
  refuses a shipped function in `ColourMath.lean` that no theorem is about, and prints any that Lean cannot look inside.
- **[SHADCN-GALLERY-CREDIT]** The app and the website name shadcn and its MIT licence.

The three tabs are three React libraries under the same components. Osprey has one implementation, so the same controls draw all
three, and each tab keeps its own pages, words and previews.

Source: `shadcn-ui/ui` (MIT) at `e6e247e855b0a72d056db5645541a39399ddf6da`, folder `apps/v4`. To move the pin, run `make _shadcn-gallery-content UPDATE=1`, then
`UPDATE_EMBEDDED=1 osprey test src/osprey/examples/shadcn_gallery/content/tests --filter "the generated Osprey bundle is current"`.

Plan: [shadcn](../../plans/shadcn.md).

## Typed names [SHADCN-TYPED]

**A string standing in for an enum is illegal.** Components, parts, variants, sizes, tokens, radius scales, states and appearance (`design::Light | design::Dark`) are closed types, generated from the pinned shadcn source through typeDiagram (`catalog.td` -> `src/catalog.ospml`) alongside their upstream spellings (`src/names.ospml`, `src/parts.ospml`). Strings exist only at the C ABI, JSON and standalone wasm32 edge (`capi/src/parse.ospml` and `design::States::named`), where each name is read once into its type and any unknown name is refused.

`@osprey/shadcn` exposes one closed union `shadcn::Element` with 25 cases — one per component — each holding only its own `<Component>Part` union (omitted for single-part components `Label`, `Separator`, `Skeleton`) and its own typed prop fields (`ButtonVariant`, `ButtonSize`, `ToggleVariant`, `ToggleSize`, `BadgeVariant`, `Orientation`, `InputKind`, `SwitchSize`, `SelectSize`, `SelectPosition`, `TabsVariant`, `AlertVariant`, `AlertDialogSize`, `MenuVariant`, `Side`, and booleans). Upstream's `input` prop `type` uses field name `kind` because `type` is an Osprey keyword. Because Osprey 0.43.1 places all union constructors in one flat namespace per namespace and does not yet import individual constructors across namespaces ([Nimblesite/osprey#626](https://github.com/Nimblesite/osprey/issues/626)), constructors in `namespace shadcn` carry their component/group prefix (`ButtonRoot`, `ButtonOutline`, `ButtonSizeDefault`), and callers construct typed elements and states directly:

```osprey
Shadcn::style (
    shadcn::Button(
        part = shadcn::ButtonRoot,
        variant = shadcn::ButtonOutline,
        size = shadcn::ButtonSizeDefault,
        icon = false),
    States::focusVisible,
    design::Dark,
    1280)
```

Public Osprey entry points:

| Function | Signature |
| --- | --- |
| `Shadcn::theme` | `(appearance : design::Appearance) -> Result<Theme, string>` |
| `Shadcn::part` | `(theme : Theme, width : int, element : Element) -> Result<Drawing, string>` |
| `Shadcn::style` | `(element : Element, states : design::State, appearance : design::Appearance, width : int) -> Result<design::BoxStyle, string>` |
| `Themes::from` | `(tokens : List<Token>, radius : float, appearance : design::Appearance) -> Result<Theme, string>` |
| `Themes::standard` | `(appearance : design::Appearance) -> Result<Theme, string>` |
| `Themes::colour` | `(theme : Theme, token : ColourToken) -> Result<design::Rgba, string>` |
| `Themes::radius` | `(theme : Theme, token : RadiusToken) -> float` |

An unknown variant, a part of another component, a variant of another component, or a prop a component lacks fails to compile.

## Names [SHADCN-PACKAGE-NAMES]

Use shadcn's own names, letter for letter. JSON, C and wasm strings are its spelling (`alert-dialog`, `icon-sm`, `muted-foreground`); Osprey types use the same words in PascalCase (`AlertDialog`, `IconSm`). Parts take the value of shadcn's `data-slot`, such as `card-header`.

| Component | String | Upstream parts (exports) | Variants | Sizes |
| --- | --- | --- | --- | --- |
| Button | `button` | `Button` | `default`, `destructive`, `outline`, `secondary`, `ghost`, `link` | `default`, `xs`, `sm`, `lg`, `icon`, `icon-xs`, `icon-sm`, `icon-lg` |
| Toggle | `toggle` | `Toggle` | `default`, `outline` | `default`, `sm`, `lg` |
| Badge | `badge` | `Badge` | `default`, `secondary`, `destructive`, `outline`, `ghost`, `link` | |
| Label | `label` | `Label` | | |
| Separator | `separator` | `Separator` | | |
| Card | `card` | `Card`, `CardHeader`, `CardFooter`, `CardTitle`, `CardAction`, `CardDescription`, `CardContent` | | |
| Alert | `alert` | `Alert`, `AlertTitle`, `AlertDescription` | `default`, `destructive` | |
| Input | `input` | `Input` | | |
| Textarea | `textarea` | `Textarea` | | |
| Checkbox | `checkbox` | `Checkbox` | | |
| Switch | `switch` | `Switch` | | `sm`, `default` |
| Radio Group | `radio-group` | `RadioGroup`, `RadioGroupItem` | | |
| Select | `select` | `Select`, `SelectContent`, `SelectGroup`, `SelectItem`, `SelectLabel`, `SelectScrollDownButton`, `SelectScrollUpButton`, `SelectSeparator`, `SelectTrigger`, `SelectValue` | | `sm`, `default` |
| Progress | `progress` | `Progress` | | |
| Skeleton | `skeleton` | `Skeleton` | | |
| Tabs | `tabs` | `Tabs`, `TabsList`, `TabsTrigger`, `TabsContent` | `default`, `line` | |
| Accordion | `accordion` | `Accordion`, `AccordionItem`, `AccordionTrigger`, `AccordionContent` | | |
| Dialog | `dialog` | `Dialog`, `DialogClose`, `DialogContent`, `DialogDescription`, `DialogFooter`, `DialogHeader`, `DialogOverlay`, `DialogPortal`, `DialogTitle`, `DialogTrigger` | | |
| Alert Dialog | `alert-dialog` | `AlertDialog`, `AlertDialogAction`, `AlertDialogCancel`, `AlertDialogContent`, `AlertDialogDescription`, `AlertDialogFooter`, `AlertDialogHeader`, `AlertDialogMedia`, `AlertDialogOverlay`, `AlertDialogPortal`, `AlertDialogTitle`, `AlertDialogTrigger` | | `default`, `sm` |
| Dropdown Menu | `dropdown-menu` | `DropdownMenu`, and `DropdownMenu` + `Portal`, `Trigger`, `Content`, `Group`, `Label`, `Item`, `CheckboxItem`, `RadioGroup`, `RadioItem`, `Separator`, `Shortcut`, `Sub`, `SubTrigger`, `SubContent` | items: `default`, `destructive` | |
| Context Menu | `context-menu` | `ContextMenu`, and `ContextMenu` + the same 14 names | items: `default`, `destructive` | |
| Popover | `popover` | `Popover`, `PopoverTrigger`, `PopoverContent`, `PopoverAnchor`, `PopoverHeader`, `PopoverTitle`, `PopoverDescription` | | |
| Tooltip | `tooltip` | `Tooltip`, `TooltipTrigger`, `TooltipContent`, `TooltipProvider` | | |
| Table | `table` | `Table`, `TableHeader`, `TableBody`, `TableFooter`, `TableHead`, `TableRow`, `TableCell`, `TableCaption` | | |
| Toast | `sonner` | `Toaster` | | |

Read from pinned `shadcn@4.24.1` [`new-york-v4`](https://github.com/shadcn-ui/ui/tree/shadcn%404.24.1/apps/v4/registry/new-york-v4/ui) ([Q-SHADCN-STYLE](../../reports/design-system-review.md#q-shadcn-style)). Every component, part, prop, size and token name is held equal to upstream by `src/osprey/packages/shadcn/tests`.

## Colours [SHADCN-COLOURS]

The package holds shadcn's neutral theme under shadcn's own token names. These values are converted from its [OKLCH defaults](https://ui.shadcn.com/docs/theming) to sRGB hex, with alpha kept. The last column is the Osprey Native token the adapter sets.

| shadcn token | Light | Dark | Osprey Native token |
| --- | --- | --- | --- |
| background | #FFFFFF | #0A0A0A | `background`, `canvas` |
| foreground | #0A0A0A | #FAFAFA | `text` |
| card, popover | #FFFFFF | #171717 | `surface` |
| primary | #171717 | #E5E5E5 | `accent` |
| primary-foreground | #FAFAFA | #171717 | `onAccent` |
| secondary, muted, accent | #F5F5F5 | #262626 | None |
| muted-foreground | #737373 | #A1A1A1 | `secondary` |
| destructive | #E7000B | #FF6467 | None ([Q-NATIVE-TOKENS](../../reports/design-system-review.md#q-native-tokens)) |
| border | #E5E5E5 | #FFFFFF1A | `border`, `divider` |
| input | #E5E5E5 | #FFFFFF26 | None |
| ring | #A1A1A1 | #737373 | `outline` |
| sidebar | #FAFAFA | #171717 | `sidebar` |

The research doc leaves out the tokens below, although a theme without them is an error. They come from the same shadcn page on 16 December 2026 and are checked again at the pinned release.

| shadcn token | Light | Dark |
| --- | --- | --- |
| card-foreground, popover-foreground | #0A0A0A | #FAFAFA |
| secondary-foreground, accent-foreground | #171717 | #FAFAFA |
| sidebar-foreground | #0A0A0A | #FAFAFA |
| sidebar-primary | #171717 | #1447E6 |
| sidebar-primary-foreground | #FAFAFA | #FAFAFA |
| sidebar-accent | #F5F5F5 | #262626 |
| sidebar-accent-foreground | #171717 | #FAFAFA |
| sidebar-border | #E5E5E5 | #FFFFFF1A |
| sidebar-ring | #A1A1A1 | #737373 |
| chart-1 | #D4D4D4 | #D4D4D4 |
| chart-2 | #737373 | #737373 |
| chart-3 | #525252 | #525252 |
| chart-4 | #404040 | #404040 |
| chart-5 | #262626 | #262626 |

- **Component styles use resolved colours**, not Osprey Native token names. The last column only keeps ordinary Osprey Native controls in the same theme.
- **Name clash:** shadcn's `accent` is a subtle hover fill. Osprey Native's `accent` is the strong action colour. Map by role, never by name.
- **Contrast:** light muted text on a muted fill is about 4.35:1, under the 4.5:1 target for body text. Darken it or avoid that pairing ([Q-CONTRAST](../../reports/design-system-review.md#q-contrast)).
- **Custom themes:** accept any complete token set, including the chart and sidebar tokens. A missing token is a typed error.
- **Derived colours:** shadcn's component source also uses tokens at partial opacity, such as `primary/90` and `ring/50` ([Q-DERIVED-COLOURS](../../reports/design-system-review.md#q-derived-colours)).

### Legible themes [SHADCN-LEGIBLE]

A theme draws exactly what shadcn draws, and shadcn misses WCAG 2.2 in places: its focus ring is 1.54:1 on white, a focused menu item changes by 1.09:1, and seven parts have words below 4.5:1. `Themes::legible` takes any theme and corrects only those:

- A focused control gets a ring in the text colour, as wide as upstream's, or two points wide where upstream draws none.
- Words below 4.5:1 move towards black or white until they can be read. The words of a disabled part stay as they are, as WCAG allows.

Over the C ABI, `style`, `stateStyles` and a `styleWith` theme take an optional `"legible": true`. The conformance suite lists every part shadcn draws too faintly, and passes a legible theme with no fault.

## Radius [SHADCN-RADIUS]

The base radius is 10 points (`0.625rem`). Named radii multiply the base radius (`Themes::radius`): `sm` = `0.6×` (6), `md` = `0.8×` (8), `lg` = `1.0×` (10), `xl` = `1.4×` (14), matching pinned `shadcn@4.24.1` `globals.css` ([Q-RADIUS](../../reports/design-system-review.md#q-radius)).

## Shadows [SHADCN-SHADOWS]

shadcn uses Tailwind's shadow scale. All layers are black with the opacity shown ([Tailwind values](https://tailwindcss.com/docs/box-shadow)).

| Shadow | Layer 1: x, y, blur, spread | Layer 2: x, y, blur, spread | Opacity |
| --- | --- | --- | --- |
| xs | 0, 1, 2, 0 | None | 5% |
| sm | 0, 1, 3, 0 | 0, 1, 2, -1 | 10% |
| md | 0, 4, 6, -1 | 0, 2, 4, -2 | 10% |
| lg | 0, 10, 15, -3 | 0, 4, 6, -4 | 10% |

## Button [SHADCN-BUTTON]

Button variants are `default`, `destructive`, `outline`, `secondary`, `ghost` and `link`. Sizes are `default`, `xs`, `sm`, `lg`, `icon`, `icon-xs`, `icon-sm` and `icon-lg` ([Q-BUTTON-SIZES](../../reports/design-system-review.md#q-button-sizes)). Pressed falls back to hover where upstream defines no distinct active style.

## Icons [SHADCN-ICONS]

`shadcn_ui::Icon` is the closed union of Lucide and Tabler artwork referenced by shadcn's pinned Base UI components and gallery examples. The generation test resolves named imports and icon placeholders through the pinned icon releases, including aliases that share a drawing. It uses Chromium to measure the SVG geometry. `Icons::art` returns artwork for the scene renderer to colour and scale.

## Components [SHADCN-COMPONENTS]

Version 1 covers 25 components. On Osprey Native all of them use `Styled` ([DesignNative](DesignNative.md#styled-node-design-native-styled)); the table shows what else each needs.

| Component | Osprey Native base | Extra work |
| --- | --- | --- |
| Button, Toggle | `Button` | All state styles |
| Badge, Label, Separator | `Text`, `Divider` | None |
| Card, Alert (inline) | `Stack` | None |
| Input, Textarea | `Field` | Focus and invalid styles |
| Checkbox, Switch | `Toggle` | A checkbox form of the control |
| Radio Group | `Picker` | A radio form of the control |
| Select | `Picker` | `Anchored` list |
| Progress, Skeleton | `Progress`, `Stack` | Pulse animation |
| Tabs, Accordion | `Tabs`, `Disclosure` | Styled parts inside the control |
| Dialog, Alert Dialog | `Dialog` | Modal backdrop on FerroUI |
| Dropdown Menu, Context Menu | `Anchored`, `ContextMenu` | Menu keyboard movement |
| Popover, Tooltip | `Anchored` | Open and close delay |
| Table | `Grid` | Table semantics |
| Toast | `Layer` | Timed dismissal, announcement |

Calendar, Combobox, Command, Chart, Data Table and the rest wait until version 1 passes on desktop, web, iOS and Android.
