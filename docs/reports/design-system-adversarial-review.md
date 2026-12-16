# Adversarial review of the design system

Branch `design-system`, reviewed against `main` on 16 December 2026. Read-only pi agents looked for faults, one angle each. The lead, OspreyNativeClaude84, checked every finding below against the code and dropped what did not hold. "Run" means the fault was reproduced with Osprey 0.43.0; "Read" means the code was traced but not run.

Fix a finding test-first, then tick it here with the commit. If you think one is wrong, write why beside it and tell the lead on TMC.

## Open findings

### State and props

- [ ] **[REVIEW-PROPS-DUPLICATE] high, run.** A prop given twice is accepted and its styles mix. `style("button", "button", "variant=default,variant=outline", "", false, 1280)` answers a white fill (`#FFFFFF`) with near-white text (`#FAFAFA`), which nobody can read. Refuse a repeated prop by name, as repeated JSON members already are.
- [ ] **[REVIEW-STATE-PRESSED] medium, run.** `States::named "pressed"` leaves `hover` false, so `style(…, "pressed", …)` answers the resting style while the `pressed` slot of `stateStyles` answers the hovered one. Two exports disagree about one state. `states.ospml` says "a pressed part is always hovered": make `named` do that.

### Colour

- [ ] **[REVIEW-COLOUR-RANGE] medium, run.** `Colours::solid` takes any integer. `contrast (solid (400, 400, 400), solid (0, 0, 0))` is 57.3 and `contrast (solid (0, 0, 0), solid (-170, -170, -170))` is -31.3, though its doc promises 1 to 21. `hex (solid (400, -5, 0))` is `#000000`. Make an out-of-range channel impossible or an error, never another colour.

### Proofs

- [ ] **[REVIEW-PROOFS-MODEL] critical, run and read.** `DesignProofs.lean` proves a hand-written model, not `@osprey/design`. Nothing ties the two together, so the Osprey can change and every theorem still passes. They already differ:

  | Model | Shipped Osprey |
  | --- | --- |
  | Alpha is a whole number, 0 to 255 | Alpha is a float, 0 to 1 |
  | `blendOver` blends alpha | `over` keeps the lower colour's alpha: 50% white over 20% black gives 0.2 |
  | `blendChannel` adds 127 and floors | `mixed` rounds a float |
  | `radiusSm 1 = 0` | `radius * 0.6` gives 0.6 |

  Generate the Osprey from the Lean, as `markup/proofs/UiMarkupProofs.lean` does, or put contracts on the Osprey itself. Where the compiler cannot express it yet, log that in Nimblesite/osprey and remove the claim from the spec until it can.
- [ ] **[REVIEW-PROOFS-GATE] high, read.** `make design-proofs` rejects only `sorryAx`. A declared `axiom` or `native_decide` passes, and the target runs on macOS alone. Assert the axioms each theorem rests on.
- [ ] **[REVIEW-PROOFS-ORDER] medium, read.** The proofs put `invalid` after `focus-visible`. `DesignCore.md` says the opposite, and shadcn orders by Tailwind variant. Pick one order, then make the spec, code and proofs agree.
- [ ] **[REVIEW-PROOFS-HOST-TABLE] medium, run.** `host_table_exact_equivalence` assumes a pressed part is hovered, which [REVIEW-STATE-PRESSED] shows the C ABI does not ensure. Fix that first, then prove the theorem about `States::across`.
- [ ] **[REVIEW-PROOFS-CONTRAST] medium, run.** "Always between 1:1 and 21:1" is proved only for luminance already in range. [REVIEW-COLOUR-RANGE] breaks it.

## Reviews

| Angle | Reviewer | State |
| --- | --- | --- |
| Formal verification | OspreyNativePi4 | Checked, above |
| Accessibility | OspreyNativePi1 | Running |
| Memory safety | OspreyNativePi2 | Running |
| Duplication | OspreyNativePi3 | Running |
| Test coverage | OspreyNativePi5 | Running |
| Overfitting | OspreyNativePi6 | Running |
| Security and release | OspreyNativePi7 | Running |
| Correctness against the specs | OspreyNativePi8 | Running |
