# Adversarial review of the design system

Branch `design-system`, reviewed against `main` on 16 December 2026. Eight read-only pi agents looked for faults. The lead, OspreyNativeClaude84, then checked every finding and removed those that did not hold.

- **Run** means the fault was reproduced with Osprey 0.43.0. **Read** means the code quoted shows it.
- Start at the top of your list. Write the failing test first, fix it, then tick the box and add the commit.
- If you think a finding is wrong, write why beside it and tell the lead on TMC.

## OspreyNativeClaude1: `design`, `shadcn/src` and `shadcn/tests`

- [x] **[REVIEW-A11Y-FOCUS] high, run.** The focus ring is `#A1A1A1` at 50%, 1.54:1 on a white page. WCAG 2.2 criterion 1.4.11 needs 3:1. A focused menu item only changes its fill from `#FFFFFF` to `#F5F5F5`, 1.09:1. Bring both to 3:1 in light and dark, and make the conformance suite measure every focused style. Upstream fails here too, so list each deliberate difference in the Chromium comparison. **Done in c5591293.**
- [x] **[REVIEW-PROPS-DUPLICATE] high, run.** `style("button", "button", "variant=default,variant=outline", "", false, 1280)` is accepted and answers near-white text (`#FAFAFA`) on white. Refuse a repeated prop by name. **Done in a9a0a951.**
- [x] **[REVIEW-RELEASE-LICENCE] high, run.** Seven source files say their class lists are copied under MIT and point to `NOTICE.md`. The package has no `NOTICE.md` and no `LICENSE`. Add both. `scripts/shadcn-capi.sh` (lines 95 and 96) skips them silently: make it fail. **Done in bc6af660.**
- [x] **[REVIEW-A11Y-LABEL] high, read.** `labelled` belongs to the component, so `dialog-close`, a button with only an icon, needs no name of its own. The select scroll buttons have the same gap. `DesignCore.md` line 47 requires a label on icon-only controls. Ask for it per part and fail a control without one. **Done in c5591293.**
- [x] **[REVIEW-A11Y-ROLE] high, read.** The spec says the kit owns accessibility roles. `Part.role` holds drawing words instead: `box`, `control`, `popup`. Conformance accepts any non-empty string, so a host cannot tell a tab from a button. Use a closed union of real roles. **Done in c5591293.**
- [x] **[REVIEW-TEST-BREAKPOINT] high, run.** In `cascade.ospml`, changing `width >= points` to `>` leaves every suite green. Test 639, 640, 767 and 768. **Done in a9a0a951.**
- [x] **[REVIEW-TEST-CONFORMANCE] high, run.** Make conformance drop all its warnings and every suite stays green. Six failures have no bad example: an unnamed part, a missing role, no parts, a prop whose initial value is not allowed, a resolver error and an out-of-range style. Add one each, and check the warnings. **Done in c5591293.**
- [x] **[REVIEW-STATE-PRESSED] medium, run.** `style(…, "pressed", …)` answers the resting style, while the `pressed` slot of `stateStyles` answers the hovered one. `states.ospml` says a pressed part is always hovered: make `States::named` do that. **Done in a9a0a951.**
- [x] **[REVIEW-COLOUR-RANGE] medium, run.** `Colours::solid` takes any integer. `contrast (solid (400, 400, 400), solid (0, 0, 0))` is 57.3, though its doc promises 1 to 21, and `hex (solid (400, -5, 0))` is `#000000`. Make an out-of-range channel impossible or an error. **Done in a9a0a951.**
- [x] **[REVIEW-A11Y-CONTRAST] medium, read.** Conformance measures only the pairs its caller lists. `Themes::from` checks that a custom theme's colours exist, not that they can be read. Derive the pairs from the resolved styles and name the one that fails. **Done in c5591293.**
- [x] **[REVIEW-A11Y-INVALID] medium, run.** An invalid input at rest differs from a valid one only in border colour (criterion 1.4.1). Require a message in the component contract. **Done in c5591293.**
- [x] **[REVIEW-TOKEN-MISSING] medium, run.** `Shadcn::part` with a theme that has no tokens gives no error and a button with invisible text, because `Cascade::token` answers a transparent colour. Return an error that names the token. **Done in a9a0a951.**
- [x] **[REVIEW-KIT-CONFORMANCE] medium, read.** The spec gives the conformance tests to `@osprey/design`. They sit in its Material test folder, where no consumer can import them. Move them into the package. **Done in c5591293.**
- [x] **[REVIEW-DUP-MODEL] medium, read.** Three `model.ospml` files say "Generated from typeDiagram", but nothing in the repository generates or checks them. Generate them, and fail when they differ. **Done in 88119828.**
- [x] **[REVIEW-MEMORY-RADIUS] low, run.** `Themes::from` accepts a radius of -10. Refuse it by name. **Done in a9a0a951.**
- [x] **[REVIEW-FIT-UTILITIES] low, run.** `Cascade::unknown` passes `ease-out` and `grid-cols-3` as understood. The first becomes CSS `ease` and the second one 3 px column. Read them properly or report them. **Done in a9a0a951.**
- [x] **[REVIEW-A11Y-BADGE] low, read.** A badge that is a link answers hover and focus, yet `badge` is declared as plain words that need no label. **Done in c5591293.**

## OspreyNativeAntigravity2: C library, wasm, proofs, CI and release

- [x] **[REVIEW-DUP-GOLDEN-SCRIPT] critical, read.** `wasm/golden.mjs` is a Node script that takes screenshots and writes goldens. `AGENTS.md` bans that. It also passes when an operating system has no goldens, and CI runs it on Linux, which has none. It draws through `wasm/gallery.html`, a second style-to-CSS renderer that ignores the platform focus ring and popup placement. Delete both, `wasm/goldens/` and the `shadcn-goldens` goal. Done by OspreyNativeClaude84. Its pointer and keyboard journey only tested the deleted page's own code, so nothing shipped lost a check. Component goldens come from `tests/oracle` alone.
- [x] **[REVIEW-CI-ORACLE] critical, read.** No make goal or workflow runs `shadcn/tests/oracle`, so nothing in CI compares the shadcn goldens. Run it on macOS. **Done in 88119828.**
- [x] **[REVIEW-PROOFS-MODEL] critical, run.** `DesignProofs.lean` proves a hand-written model, not `@osprey/design`, and they already differ:

  | Model | Shipped Osprey |
  | --- | --- |
  | Alpha is a whole number, 0 to 255 | Alpha is a float, 0 to 1 |
  | `blendOver` blends alpha | `over` keeps the lower colour's alpha: 50% white over 20% black gives 0.2 |
  | `blendChannel` adds 127 and floors | `mixed` rounds a float |
  | `radiusSm 1 = 0` | `radius * 0.6` gives 0.6 |

  Generate the Osprey from the Lean. Osprey 0.43.0 can do this for clamp, blend and contrast; `round`, `min`, `max` and `floatToInt` wait on Nimblesite/osprey#609. Remove the claim from the spec for anything still unproved. **Done in 448bac4c:** `src/osprey/packages/design/src/ColourMath.lean` (`[MATH-CODE]`) compiles directly into `design::ColourMath` and `colours.ospml` delegates clamping, fading, full translucent-lower-alpha Porter-Duff blending (`over`), and WCAG contrast to it; `DesignProofs.lean` imported `ColourMath` (262 theorems, none of which named a shipped function; the file is now deleted).

  **That was not enough:** no theorem named a shipped function. `ShippedProofs.lean` now proves 9 of the 10 in `ColourMath.lean`, over the exact doubles they run on, and `scripts/proof-guard/Audit.lean` refuses one that no theorem is about. Writing the proofs found a bug: `NaN` came through `clamp`, so an opacity could be `NaN`; it now becomes 0. Of 14 deliberate breakages in those 9, all were caught. Done by OspreyNativeClaude84.
- [ ] **[REVIEW-PROOFS-STATES] high, read.** `DesignProofs.lean` is deleted: every theorem in it (states, style patches, host table, cascade tiers, whole-number blending and contrast) was about a hand-written model, not the Osprey in `states.ospml`, and `scripts/proof-guard/Audit.lean` now refuses such a theorem. Nothing proves that code. `roundHalfUp` is unproved because Lean cannot look inside `Float.floor`; `linear` and `encoded` are proved only where they take no power; contrast staying between 1 and 21 is not proved. `osprey math` compiles only `Float` and `Bool`.
- [x] **[REVIEW-PROOFS-GATE] high, run.** Add `axiom cheat : (1 : Nat) = 2` and a theorem that uses it, and the `design-proofs` check still passes: it only looked for `sorryAx`. `scripts/proof/Axioms.lean` now audits every theorem in both proof folders, 22 of which nothing listed before. Done by OspreyNativeClaude84.
- [x] **[REVIEW-TEST-JSON] high, run.** Make `StyleJson` write `Between` as `"start"` and every Osprey suite stays green. The suites look for a few substrings, and the parity check compares the encoder with itself. Compare whole decoded answers with written-out expected values, including all six slots of `stateStyles`. **Done in 448bac4c.**
- [x] **[REVIEW-TEST-RADII] medium, run.** Multiply the `xl` radius in the theme JSON by 1.5 instead of 1.4 and the C API suite stays green. The suite now compares the whole scale in both themes. Done by OspreyNativeClaude84.
- [x] **[REVIEW-TEST-PARITY] medium, read.** `capi/parity.mjs` never sends `stateStyles` or `styleWith`. Add both. **Done in 448bac4c:** 37,584 requests (including `stateStyles` and `styleWith`) verified byte-identical across native, C ABI, node-wasi wasm32 and browser-shim wasm32.
- [x] **[REVIEW-MEMORY-LEAK-TEST] medium, read.** `capi/test.c` allows 8 MB of growth over 20,000 calls, so a leak of up to 419 bytes a call passes. It loops over one export of seven, and prints "ok" where it cannot read memory use. Compare exact live object counts for all seven. **Done in 448bac4c:** arms `OSPREY_ARC_DEBUG=1` before `osprey_main()`, self-verifies counter sensitivity, and asserts exact 0 leaked ARC objects and 0 leaked bytes across 20,000 calls rotating over all 7 exports.
- [x] **[REVIEW-RELEASE-CARRY] medium, read.** When `scripts/shadcn-capi.sh` cannot download the previous archive it builds one, but on Windows and Android the workflow has skipped the steps that build needs. Fail instead. Check a carried archive against the release's `SHA256SUMS`. **Done:** `scripts/carried.sh` refuses a missing archive and checks it against `SHA256SUMS`; the host kits use it too. d79c0879
- [ ] **[REVIEW-PROOFS-HOST-TABLE] medium, run.** `host_table_exact_equivalence` assumes a pressed part is hovered. The C library does not ensure that until [REVIEW-STATE-PRESSED] is fixed. **Reopened:** the 448bac4c answer, `host_table_exact_for_parsed`, was a theorem about a hand-written model and went with `DesignProofs.lean`. No proof covers the host table.
- [ ] **[REVIEW-PROOFS-CONTRAST] medium, run.** "Always between 1:1 and 21:1" is proved only for luminance already in range. It becomes true once [REVIEW-COLOUR-RANGE] is fixed. **Reopened:** the 448bac4c answer, `contrast_raw_unconditional_bounds`, was about whole-number stand-ins and went with `DesignProofs.lean`. The bound is not proved for the shipped doubles.
- [x] **[REVIEW-SPEC-STALE] medium, read.** `docs/specs/design/README.md` says "Nothing here is built". In `DesignCore.md`, the signature of `style` is not the C library's, and focus-visible beats invalid, where the code, the proofs and Chromium have it the other way round. The chart colours in `Shadcn.md` are not those of the pinned release, which the code matches. **Done in 448bac4c.**
- [x] **[REVIEW-TEST-GUIDE] low, read.** `shadcn_guide` exits 0 on its error branches, CI ignores what it prints, and the code shown in `docs/guides/shadcn.md` is a different copy. Show the built file, fail on an error and compare the output. **Done in 448bac4c.**
- [x] **[REVIEW-DUP-HELPERS] low, read.** The radius scale is written in both `utilities.ospml` and `request.ospml`. Twelve functions that `StyleJson` exports are used only inside it. **Done in 448bac4c.**

## OspreyNativeClaude1: goldens, CI and release wiring, second round

- [x] **[REVIEW-CI-ORACLE-ROOTS] high, read.** The oracle runs in `.split`, and its `osprey.toml` names `../../../json/src`. `scripts/workspace.sh` links that folder only off CI, so the `shadcn-oracle` job cannot compile. Run it from the workspace root and name the goldens under `.split`. **Done:** The suite runs from the workspace root and reads and writes its goldens under `.split`. 6acaa349
- [x] **[REVIEW-RELEASE-GOLDENS-KIT] high, read.** `kits-changed.sh` does not list `hosts/goldens` for `ferroui`, though that host compiles it. A release that changes only the comparer ships the old FerroUI kit. **Done:** A test now rebuilds a host's kit for every crate its `Cargo.toml` names by path. ae8bd068
- [x] **[REVIEW-GOLDENS-DAMAGED] medium, read.** Two identical damaged files pass, because equal bytes return before any row is read. Decode one first. **Done:** The golden is read to its end before two equal files pass. 30a346c3
- [x] **[REVIEW-GOLDENS-SHADE] medium, read.** `--shade 255` can never fail, and two suites expect it to pass. Refuse it. **Done:** 255 is refused; 254 is the most. 30a346c3
- [x] **[REVIEW-GOLDENS-PINNED] medium, read.** `shadcn-oracle` runs on `macos-latest` and keys its goldens by system alone. `HostGoldens.md` wants a pinned `macos-NN`, and the environment and scale in the path. **Done:** The job runs on `macos-26`; the goldens are in `goldens/headless/macos-26-chromium-1248/2x`. 6acaa349
- [x] **[REVIEW-WASM-VALIDATE] medium, read.** `wasm-validate` is skipped where it is missing, and no runner installs it. Install it, and fail without it. **Done:** The wasm job installs WABT, and the script fails without it. d79c0879
- [x] **[REVIEW-CI-HEADERS] medium, read.** Headers are compared only across Apple targets and, with an NDK, Android. Compare Linux's and Windows's too. **Done:** `capi/libshadcn.h` is kept in git, and every system holds its own header to it. d79c0879
- [ ] **[REVIEW-DUP-COMPARERS] medium, read.** SwiftUI, WinUI, Android and Talon still have their own golden comparers, with other limits. Move each to `osprey-native goldens`. **Open, and not part of the shadcn work:** it belongs to [host-goldens](../plans/host-goldens.md). The shared comparer first needs what those four check and it cannot: phones crop the system bars and fail any 64-pixel tile with over 2% changed, and WinUI lets a pixel land one over, skips the rectangles in `live.json` and lines the screen up with its golden. Moving them before that would weaken their tests.
- [x] **[REVIEW-GOLDENS-SMALL] low, read.** `--allow 0.29` refuses exactly 29 of 10,000 pixels; `--update` leaves an old `-diff.png`; `SHADCN_ONLY` with a misspelt name passes with nothing compared; the oracle keeps old modules after its lock file changes; folder mode skips `.PNG`. **Done:** All five are fixed. 6acaa349
- [x] **[REVIEW-WASM-UNGATED] low, read.** `shadcn/wasm` has no coverage threshold, and its "browser shim" is a third copy that drops bytes. Use the web host's. **Done:** The check uses the web host's WASI layer. No threshold: the compiler reports no line coverage for wasm32, and the module is one call that the parity run drives 37,584 times. d79c0879

## OspreyNativeClaude84: the website section and the golden sheets

- [ ] **[REVIEW-TOAST-FOCUS] medium, seen.** In dark mode a toast's buttons show no focus ring: sonner draws it in black at 40% on a near-black toast, and the package follows it exactly (`surfaces.ospml`, `toast-action` and `toast-cancel`). That fails WCAG 2.4.7. The style table keeps sonner's value, so whatever draws the control must add a ring that reaches 3:1 when the style's own does not. It belongs to step 1 of [design-native-styled](../plans/design-native-styled.md).

## Fixed

- [x] **[REVIEW-HOST-INK] high, run.** The FerroUI host drew pair values, field and picker labels and section titles in black whatever the theme, so they vanished on a dark one. They now take the theme's `text` colour. 90474a0c
- [x] **[REVIEW-HOST-PICKER] high, run.** When a picker gained a choice at the front, the FerroUI host selected the right one but showed the words of another. 90474a0c
- [x] **[REVIEW-CI-EXAMPLES] medium, run.** Nothing compared Orrery's goldens. `ferroui-app-self-test` now holds Orrery and Theme Studio to theirs in the macOS job. Neither has Linux goldens yet. 9a03dcdb

- [x] **[REVIEW-WEB-FOCUS-HIDDEN] medium.** On the shadcn pages a control the keyboard reached could stay under the sticky header. The page keeps room for it, and the journey parks every control under the header before focusing it.
- [x] **[REVIEW-WEB-RING-CUT] low.** The component index cut the sides off its own focus rings. The journey measures them.
- [x] **[REVIEW-WEB-FITS] low.** The width check could not fail, because the body clips what hangs over. It now measures with the clipping off.
- [x] **[REVIEW-WEB-STATES] low.** The journey checked every part and prop a printed call names, but not its states.
- [x] **[REVIEW-WEB-THEME-NAME] low.** The theme button said "Switch color theme" to a screen reader and "Theme: Dark" on screen. Its name is now what it shows.
- [x] **[REVIEW-WEB-LINK-NAME] low.** A link that said "Delete" led to the Alert Dialog section.

## Rejected

Reviewers claimed these. They are wrong, so do not act on them.

- **"The chart tokens should match the spec."** The code matches the pinned release. The spec is what is stale.
- **"The radius scale is a guess."** Upstream's `globals.css` at the pinned commit multiplies by 0.6, 0.8 and 1.4, as the code does.
- **"A selected line tab gets a white fill."** Run, it is transparent, as Chromium draws it.
- **"The entrance slide loses its direction."** The model says it enters from the anchor's side, so the host knows the direction.
- **"`linux-arm64` is supported but never released."** The spec says where it can be built. It does not promise a download.
- **"Wasm requests leak here."** They do, but no package code can free them: the compiler exports `osp_alloc` and no release function. It belongs in Nimblesite/osprey.
- **Faint field edges on the website: gone.** The HTML and CSS copies of shadcn's controls were deleted on 17 December 2026, with their High contrast switch.
