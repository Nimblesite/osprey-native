/-! # Colour and blending mathematics of `@osprey/design` [DESIGN-CORE-OKLCH] [DESIGN-CORE-VERIFY]

The Osprey module `design::ColourMath` is generated directly from this Lean 4 source by the
compiler (`[MATH-CODE]`), so the shipped colour clamping, Porter-Duff source-over blending, sRGB
transfer, relative luminance and WCAG contrast formulas are identical in Lean and Osprey.

Exact range and algebraic invariants of these formulas are proved in `../proofs/DesignProofs.lean`
over exact arithmetic; IEEE-754 `Float` rounding and float-to-integer channel conversion at the
call site wait on Nimblesite/osprey#609.
-/
open Float (pow floor)

namespace design.ColourMath

/-- Clamps `x` to the closed interval `[lo, hi]`.
# Examples
```osprey
print "${ColourMath::clamp (-0.5, 0.0, 1.0)} ${ColourMath::clamp (0.4, 0.0, 1.0)} ${ColourMath::clamp (2.0, 0.0, 1.0)}"
```
```output
0.0 0.4 1.0
```
-/
def clamp (x lo hi : Float) : Float :=
  if x < lo then lo else if x > hi then hi else x

/-- Clamps `v` into the unit interval `[0.0, 1.0]`.
# Examples
```osprey
print "${ColourMath::unit (-1.0)} ${ColourMath::unit 0.5} ${ColourMath::unit 3.0}"
```
```output
0.0 0.5 1.0
```
-/
def unit (v : Float) : Float := clamp v 0.0 1.0

/-- Scales an alpha channel by `share` and clamps to `[0.0, 1.0]`.
# Examples
```osprey
print "${ColourMath::fadeAlpha (0.5, 0.5)} ${ColourMath::fadeAlpha (0.5, 9.0)}"
```
```output
0.25 1.0
```
-/
def fadeAlpha (alpha share : Float) : Float := unit (alpha * share)

/-- Porter-Duff source-over output alpha for `upper` over `lower`, clamped to `[0.0, 1.0]`.
# Examples
```osprey
print "${ColourMath::blendAlpha (0.5, 0.2)} ${ColourMath::blendAlpha (0.5, 1.0)}"
```
```output
0.6 1.0
```
-/
def blendAlpha (upper lower : Float) : Float :=
  let u := unit upper
  let l := unit lower
  unit (u + l * (1.0 - u))

/-- Porter-Duff source-over channel value for `upper` (at `upperAlpha`) over `lower` (at `lowerAlpha`).
When `lowerAlpha = 1.0`, this reduces to `upper * u + lower * (1 - u)`.
# Examples
```osprey
print "${ColourMath::blendOver (0.0, 255.0, 0.5, 1.0)} ${ColourMath::blendOver (255.0, 0.0, 0.5, 0.2)}"
```
```output
127.5 212.5
```
-/
def blendOver (upper lower upperAlpha lowerAlpha : Float) : Float :=
  let u := unit upperAlpha
  let l := unit lowerAlpha
  let out := u + l * (1.0 - u)
  if out <= 0.0 then lower else (upper * u + lower * l * (1.0 - u)) / out

/-- Rounds a non-negative float to the nearest whole number, halves upward (`floor (x + 0.5)`).
# Examples
```osprey
print "${ColourMath::roundHalfUp 127.5} ${ColourMath::roundHalfUp 25.4}"
```
```output
128.0 25.0
```
-/
def roundHalfUp (x : Float) : Float := floor (x + 0.5)

/-- Encodes a linear-light sRGB component into gamma-encoded sRGB (IEC 61966-2-1).
# Examples
```osprey
print "${ColourMath::encoded 0.0} ${ColourMath::encoded 1.0}"
```
```output
0.0 0.9999999999999999
```
-/
def encoded (v : Float) : Float :=
  if v <= 0.0031308 then 12.92 * v else 1.055 * pow v (1.0 / 2.4) - 0.055

/-- Decodes a gamma-encoded sRGB component into linear light (IEC 61966-2-1).
# Examples
```osprey
print "${ColourMath::linear 0.0} ${ColourMath::linear 1.0}"
```
```output
0.0 1.0
```
-/
def linear (v : Float) : Float :=
  if v <= 0.04045 then v / 12.92 else pow ((v + 0.055) / 1.055) 2.4

/-- WCAG 2.x relative luminance from linear-light sRGB channels `r`, `g`, `b` in `[0, 1]`.
# Examples
```osprey
print "${ColourMath::luminance (0.0, 0.0, 0.0)} ${ColourMath::luminance (1.0, 1.0, 1.0)}"
```
```output
0.0 1.0
```
-/
def luminance (r g b : Float) : Float :=
  0.2126 * r + 0.7152 * g + 0.0722 * b

/-- WCAG 2.x contrast ratio of two relative luminances `a` and `b` in `[0, 1]`, symmetric in `[1, 21]`.
# Examples
```osprey
print "${ColourMath::contrastRatio (0.0, 1.0)} ${ColourMath::contrastRatio (1.0, 0.0)}"
```
```output
21.0 21.0
```
-/
def contrastRatio (a b : Float) : Float :=
  if a >= b then (a + 0.05) / (b + 0.05) else (b + 0.05) / (a + 0.05)

end design.ColourMath
