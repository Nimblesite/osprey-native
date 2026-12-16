# shadcn for Osprey [SHADCN-PACKAGE]

**Status:** proposed. Plans: [design-shadcn-core](../../plans/design-shadcn-core.md), the first deliverable, then [design-components](../../plans/design-components.md). Overview: [design systems](README.md). Core contract: [DesignCore](DesignCore.md). Questions: [review](../../reports/design-system-review.md).

`@osprey/shadcn` is one design system: tokens, variants and styles built on the kit.

## Upstream [SHADCN-PIN]

Pin one shadcn release and take each component's shadow, focus ring, padding and state colours from its source. Record that version in the package. shadcn is [MIT licensed](https://github.com/shadcn-ui/ui/blob/main/LICENSE.md): the package's `NOTICE.md` credits it and links back, and its licence notice ships with any copied code.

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
| Toast | `toast` or `sonner` | `Toaster` | | |

Read from shadcn's [`new-york-v4` source](https://github.com/shadcn-ui/ui/tree/main/apps/v4/registry/new-york-v4/ui) on 16 December 2026. Which of its styles to pin, and so Toast's exact name, is [Q-SHADCN-STYLE](../../reports/design-system-review.md#q-shadcn-style). The pinned release decides every name.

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
| chart-1 | #F54900 | #1447E6 |
| chart-2 | #009689 | #00BC7D |
| chart-3 | #104E64 | #FE9A00 |
| chart-4 | #FFB900 | #AD46FF |
| chart-5 | #FE9A00 | #FF2056 |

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

The base radius is 10 points, giving 6 small, 8 medium, 10 large and 14 extra large. The formula for other bases is open: [Q-RADIUS](../../reports/design-system-review.md#q-radius).

## Shadows [SHADCN-SHADOWS]

shadcn uses Tailwind's shadow scale. All layers are black with the opacity shown ([Tailwind values](https://tailwindcss.com/docs/box-shadow)).

| Shadow | Layer 1: x, y, blur, spread | Layer 2: x, y, blur, spread | Opacity |
| --- | --- | --- | --- |
| xs | 0, 1, 2, 0 | None | 5% |
| sm | 0, 1, 3, 0 | 0, 1, 2, -1 | 10% |
| md | 0, 4, 6, -1 | 0, 2, 4, -2 | 10% |
| lg | 0, 10, 15, -3 | 0, 4, 6, -4 | 10% |

## Button [SHADCN-BUTTON]

Button variants are default, secondary, outline, ghost, destructive and link. Sizes are small (`sm`), default (`default`), large (`lg`) and icon (`icon`). Current shadcn has more sizes: [Q-BUTTON-SIZES](../../reports/design-system-review.md#q-button-sizes).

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
