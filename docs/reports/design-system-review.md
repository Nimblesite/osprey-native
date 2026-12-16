# Review: the shadcn research doc [DESIGN-SYSTEM-REVIEW]

Reviewed 16 December 2026: [Osprey shadcn UI: findings and build spec](https://claude.ai/artifact/9R1oFNL94YsDmqyKgRFKmV), revision 34, against this repository at `d10d423`, ospreylang v0.43.0 and shadcn's site and `main` branch that day. The specs keep what the doc says; this page questions it. Specs: [design systems](../specs/design/README.md).

A **working answer** is a recommendation, not a decision, until the specs change to match it.

## Blocks the first deliverable

### Q-STATE-COMBINATIONS

**The doc contradicts itself.** `StateStyles` holds one full `BoxStyle` for each of eight states, the host "only picks one", and yet the core must resolve combinations such as selected plus hover. One style per state has nowhere to put a combination. Layering full styles does not help either: a later full style erases everything the earlier ones set.

**Working answer:** the app already knows selected, open, invalid and disabled when it builds a frame, so the core resolves those first. Only the states the host tracks need sending: rest, hover and pressed, each with and without focus-visible. That is at most six styles, covers every combination and makes frames smaller. Inside a design system, states are partial changes, not full styles.

### Q-INVALID-FOCUS

The doc layers focus-visible over invalid, so focusing an invalid field would replace its red ring with the grey one. shadcn's [button source](https://github.com/shadcn-ui/ui/blob/main/apps/v4/registry/new-york-v4/ui/button.tsx) gives invalid controls their own border and ring colour (`aria-invalid:border-destructive`, `aria-invalid:ring-destructive/20`), which suggests red should survive focus.

**Working answer:** swap them, so invalid wins over focus-visible and focus adds only the ring's width. Confirm in a browser at the pinned release. The order is also a design system's choice, so the kit should not fix it for Material.

### Q-TREE-TYPE

The core returns "a component tree with resolved styles", and wasm and C callers "receive styles and a tree", but the style model has no tree type. Typed messages are a second problem: an app's message type cannot cross C.

**Working answer:** the first C release returns styles and the list of parts, not a tree. Define the tree type with the adapter, where messages stay typed.

### Q-CABI-SHAPE

The doc says only "scalar functions and strings with a generated header" returning versioned JSON. Still to decide:

- **Custom themes.** The kit accepts any complete token set, but the sketched functions reach only the neutral theme. Working answer: a later `styleWith(themeJson, …)`; no stored handles, because the core has no mutable state.
- **Errors.** `Result` cannot cross C. Working answer: the one-envelope form in [DESIGN-CORE-CABI](../specs/design/DesignCore.md#c-abi-design-core-cabi).
- **Linking limits.** The archive contains the Osprey runtime and `osprey_main`, so a program that already links another Osprey archive will probably clash. Untested; test it before documenting support.
- **Static only.** Apple, Android and Linux give a static archive and Windows a DLL. Callers that load libraries at run time, such as Python or Node, need a shared library on the others.
- **Intel Macs** have no target.

### Q-BUTTON-SIZES

The doc lists small, default, large and icon. shadcn spells the first and third `sm` and `lg`, and the specs use its spelling. shadcn's `main` also has `xs`, `icon-xs`, `icon-sm` and `icon-lg`. It has no pressed style for Button at all, though the doc requires one for every state. **Working answer:** take the pinned release's full list; pressed falls back to hover where shadcn defines none.

### Q-SHADCN-STYLE

The doc says "pin one shadcn release", but a release now holds several looks. shadcn's site documents Radix, Base UI and React Aria versions of each component, and several styles besides `new-york`. They can differ in names too: `new-york-v4` has `sonner` and no `toast`, while the Base UI and React Aria docs have `toast`. **Working answer:** pin `new-york-v4`, the one this review read, as well as the release. Then Toast's string is `sonner` upstream, and the doc's name Toast stays as the label.

### Q-DERIVED-COLOURS

shadcn styles use tokens at partial opacity (`primary/90`, `ring/50`, `dark:bg-input/30`) and a literal white on destructive buttons. The doc's token table cannot express the first, and the second breaks "colour literals appear only in the token file". **Working answer:** the kit gets one function that scales a colour's alpha; white becomes a named value in the token file.

### Q-RADIUS

6, 8, 10 and 14 are right for a base of 10. shadcn's theming page now computes them by multiplying (0.6, 0.8, 1, 1.4) and adds 2xl to 4xl. The same four numbers also fit adding and subtracting 2 and 4, and the two rules differ for any other base. **Working answer:** multiply, as the page does, and confirm at the pin.

### Q-GAMUT

Several of shadcn's colours, including light `destructive` and most chart colours, fall slightly outside sRGB. Clamping each channel reproduces the doc's `#E7000B`, so the doc did that without saying so. **Working answer:** state clamping as the rule and test it.

### Q-CONTRAST

The doc's 4.35:1 is correct. It is not the only low pair:

| Pair | Contrast |
| --- | --- |
| Light muted text on the sidebar, `#737373` on `#FAFAFA` | 4.54:1 |
| White on dark `destructive`, `#FF6467`, undimmed | 2.89:1 |
| White on dark `destructive` at 60% over the background, as shadcn's button draws it | 6.47:1 |
| Light `ring` on white, at full strength | 2.58:1 |
| Light `ring` on white at 50%, as shadcn draws it | 1.54:1 |
| Light `border` on white | 1.26:1 |

If the suite applies WCAG's 3:1 target to focus rings and control borders, shadcn fails its own conformance suite. If it does not, the suite must say so. Darkening a colour also means no longer matching the pinned release. **Working answer:** require 4.5:1 for text, report rings and borders without failing, and list each deliberate difference from shadcn in the package.

### Q-DUPLICATE-CONTRAST

`@osprey/native` already has a `Contrast` module ([`theme.ospml`](../../src/osprey/packages/native/src/theme.ospml)), and the core may not import that package. Writing it again is a duplicate, which this repository treats as a bug. **Working answer:** move it into `@osprey/design` and have `@osprey/native` depend on the kit, if a package that low in the stack may gain the dependency.

### Q-TOKEN-LOADER

The doc reuses the W3C loader in `@osprey/markup` "at build time". That loader is inside a whole markup compiler, returns every value as text, and does not convert colours ([`tokens.ospml`](../../src/osprey/packages/markup/src/tokens.ospml)). There is also no build step yet that would run it. **Working answer:** leave token import out of the first deliverable. When it is needed, move the loader into its own small package.

## Blocks the Osprey Native work

### Q-WEB-RENDERER

The web target is required, its renderer lives in ospreylang, and ospreylang's `AGENTS.md` is in "stabilization mode", which bans new features. The doc notes the extra release but not the ban. [web-host](../plans/web-host.md) already plans to extract that renderer into its own package. **Working answer:** move the renderer into this repository first, so web styling needs no compiler release. This is the user's decision.

### Q-FERROUI-HOST

The doc styles the Rust FerroUI host and calls the Osprey one a later target. [Spec 0047](../specs/applications/0047-OspreyNativeHosts.md) says the reverse direction: the desktop host is moving to the Osprey one. Styling the Rust host may be thrown away. **Working answer:** check how far [ferroui-capi-host](../plans/ferroui-capi-host.md) has come when the Native work starts, and style only the host that will survive.

### Q-FERROUI-STATES

The doc maps state styles to "styles that select pseudo-classes" and motion to FerroUI transitions. The host writes frames with calls that set text, numbers and flags ([`cabi.rs`](../../src/toolchain/hosts/ferroui/cabi.rs)). Style classes, style sheets and transitions are separate calls that need a live element (`ferro_style_class_add`, `ferro_styles_add`, `ferro_transition_add`), and the host does not bind them yet. `ferro_draw_shadow` works only inside a custom control's drawing callback. **Working answer:** prove it with one Button before writing the contract.

### Q-STYLED-PARTS

`Styled` carries one style around one child, but the kit styles named parts: a switch has a track and a thumb, a tab bar has a list and tabs, a select has a trigger and items. One box cannot style those. **Working answer:** `Styled` carries a map from part name to state styles, and a host refuses a part it does not know.

### Q-MISSING-EXTENSIONS

"Five additions" is too few. The doc's own component table also needs checkbox and radio forms, a pulse animation, styled parts inside tabs and disclosures, a modal backdrop, menu keyboard movement, open and close delays, timed dismissal and announcements. FerroUI's dialog needs more than a backdrop: today it is a card drawn in place with a Close button, not a window over the page ([`view_layout.rs`](../../src/toolchain/hosts/ferroui/view_layout.rs)).

### Q-STABLE-KEYS

Every interactive component takes a stable key, but Osprey Native's `Button`, `Field`, `Toggle` and `Picker` nodes have none ([`node.ospml`](../../src/osprey/packages/native/src/node.ospml)). **Working answer:** `Styled` and `Anchored` carry the key. Say what hosts use it for: keeping focus, hover and open overlays across frames.

### Q-TOOLTIP-STATE

Three statements do not fit together: the app owns every open flag, components hold no hidden state, and hovering needs no round trip. A tooltip opens on hover after a delay, so either the app gets a message for every hover or the host holds the state. **Working answer:** the host owns tooltip visibility, like hover itself; the app owns every other open flag.

### Q-ALPHA-SILENT

"Hosts already refuse unknown kinds" is true on all four hosts. It is not true of colours. SwiftUI and FerroUI treat any colour that is not `#RRGGBB` as missing and carry on ([`Style.swift`](../../src/toolchain/hosts/swift/Sources/OspreyShared/Nodes/Style.swift), [`theme.rs`](../../src/toolchain/hosts/ferroui/theme.rs)), and `Contrast::hexByte` reads a bad digit as 0. An older host would hide an alpha colour, which breaks [DESIGN-SYSTEM-RULES](../specs/design/README.md#rules-design-system-rules). **Working answer:** refuse malformed colours out loud in the same change.

### Q-NATIVE-TOKENS

The doc maps `destructive` to no Osprey Native token, but the FerroUI, SwiftUI and Android hosts read `danger`. SwiftUI, Android and web also read `selection`, which the doc never mentions, and web's floating shadow reads `primary`. `@osprey/native` has no list of token names. **Working answer:** map `destructive` to `danger`, write the list into the theme spec, then finish the table.

### Q-PHONE-SHADOWS

The host mapping covers only web and FerroUI. SwiftUI's shadow has no spread, and its radius is not CSS's blur. Android's elevation shadow has no offsets, blur or layers to set. Both hosts probably have to draw shadows themselves. **Working answer:** add SwiftUI and Android columns before `Styled` is specified, and define blur as CSS does.

### Q-REDUCED-MOTION

The doc requires it only in the browser. iOS, Android and desktop systems have the same setting. **Working answer:** make it a rule for every host.

### Q-REFERENCE-GOLDENS

The web output must "match the reference goldens", but nothing says where they come from. Goldens made by our own hosts prove only that nothing changed, not that it looks like shadcn. **Working answer:** render the pinned shadcn components in Chromium and compare the web gallery's computed CSS values with theirs; keep per-host goldens for regressions.

### Q-CI-COST

Three browsers, an iOS simulator and an Android emulator "on every change" is expensive. **Working answer:** run the core on every change, and the gallery on hosts only when the design packages, `@osprey/native` or that host change.

## Corrected or added

- **Order.** The doc starts with four hosts and puts the C library last. The user put the shadcn package and its C ABI first on 16 December 2026. The plans follow that. The kit's shape is therefore settled before any host draws it, so the Material check moves into the first plan.
- **"No open questions block the work"** no longer holds: see above.
- **Missing tokens.** The colour table omits the foreground, chart and sidebar tokens while calling a missing token an error. [Shadcn](../specs/design/Shadcn.md#colours-shadcn-colours) adds them.
- **C export source.** The doc cites the iOS target spec, read as a search extract. The rules are in `iOSCodegen.md`, `[IOS-HOST-ABI]`.
- **Core without `extern fn`.** Standalone wasm replies through `osprey_web_render`, an `extern fn`, so that wrapper must sit outside the core.
- **Repository rules the doc leaves out:** models in typeDiagram, proofs where possible, new folders in `paths`, and a registry project and grant for each new package, which only the user can create.
- **GPUI** will not gain the new nodes: it is being deleted ([ferroui-retarget](../plans/ferroui-retarget.md)).
- **Android's `run.sh`** needs `OSPREY_ANDROID_APP` too; without it, it runs Tally.

## Checked and correct

- The Osprey Native, FerroUI, web, SwiftUI and Android findings, at the commits the doc names.
- iOS 18 and API 30, the host scripts and flags, and the wasm limits on FFI, `once` and GC.
- Every colour in the table, recomputed from OKLCH; 25 components in both the table and the build plan.
- Component nodes cross as named records, so `native.td` should not change.

Tailwind's shadow values were not checked against its site. Nothing on the hosts was built or run for this review.

## Where each section went

| Research doc section | Now in |
| --- | --- |
| Decision, choices, rules | [design systems](../specs/design/README.md) |
| Findings | [DESIGN-NATIVE-TODAY](../specs/design/DesignNative.md#what-exists-today-design-native-today) |
| Architecture and diagram | [DESIGN-SYSTEM-LAYERS](../specs/design/README.md#layers-design-system-layers) |
| Layer 1: style model, states, outputs | [DesignCore](../specs/design/DesignCore.md) |
| Layer 2: five additions, host mapping, where changes go | [DesignNative](../specs/design/DesignNative.md) |
| Template for other design systems | [DESIGN-SYSTEM-TEMPLATE](../specs/design/README.md#template-for-other-design-systems-design-system-template) |
| Web target | [DESIGN-NATIVE-WEB](../specs/design/DesignNative.md#web-target-required-design-native-web) |
| iOS and Android targets | [DESIGN-NATIVE-MOBILE](../specs/design/DesignNative.md#ios-and-android-targets-required-design-native-mobile) and the host table in [DESIGN-NATIVE-TODAY](../specs/design/DesignNative.md#what-exists-today-design-native-today) |
| Theme and components: colours, radius, shadows, component table | [Shadcn](../specs/design/Shadcn.md) |
| Component contract | [DESIGN-CORE-COMPONENTS](../specs/design/DesignCore.md#component-contract-design-core-components); Button's variants in [SHADCN-BUTTON](../specs/design/Shadcn.md#button-shadcn-button) |
| Build plan phase 1 and 3 | [design-native-styled](../plans/design-native-styled.md) |
| Build plan phase 2 and 8 | [design-shadcn-core](../plans/design-shadcn-core.md) |
| Build plan phase 4 | [design-shadcn-core](../plans/design-shadcn-core.md) for the core, [design-native-styled](../plans/design-native-styled.md) for the hosts |
| Build plan phase 5 and 6 | [design-shadcn-core](../plans/design-shadcn-core.md) for styles, [design-components](../plans/design-components.md) for the hosts |
| Build plan phase 7 | [design-release](../plans/design-release.md) |
| Tests | [DESIGN-CORE-VERIFY](../specs/design/DesignCore.md#verification-design-core-verify), [DESIGN-NATIVE-VERIFY](../specs/design/DesignNative.md#verification-design-native-verify) |
| Risks, sources | [DESIGN-SYSTEM-RISKS](../specs/design/README.md#risks-design-system-risks), [DESIGN-SYSTEM-SOURCES](../specs/design/README.md#sources-design-system-sources) |
