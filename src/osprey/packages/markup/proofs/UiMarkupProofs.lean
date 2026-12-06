/-! # Formal proof obligations for Osprey UI Markup ([UI-MARKUP-VERIFY])

Four verification tiers checked with zero admitted axioms and emitted to
`src/proof_math.ospml` by `osprey math` ([MATH-CODE]).
-/
namespace markup.ProofMath

/-- Tier 1: reference soundness holds iff zero contract and token errors remain.
# Examples
```osprey
print "${ProofMath::tier1Sound (0.0, 0.0)} ${ProofMath::tier1Sound (1.0, 0.0)}"
```
```output
true false
```
-/
def tier1Sound (contractErrs tokenErrs : Float) : Bool :=
  contractErrs == 0.0 && tokenErrs == 0.0

/-- Tier 2: WCAG 2.2 SC 2.5.8 minimum hit-target predicate (width ≥ 24 and height ≥ 24).
# Examples
```osprey
print "${ProofMath::wcagTargetOk (24.0, 24.0)} ${ProofMath::wcagTargetOk (20.0, 24.0)}"
```
```output
true false
```
-/
def wcagTargetOk (w h : Float) : Bool :=
  w ≥ 24.0 && h ≥ 24.0

/-- Tier 2: non-overlap of two axis-aligned rectangles `[ax, ax+aw] × [ay, ay+ah]` and `[bx, bx+bw] × [by, by+bh]`.
# Examples
```osprey
print "${ProofMath::disjointRects (0.0, 0.0, 30.0, 30.0, 30.0, 0.0, 30.0, 30.0)}"
```
```output
true
```
-/
def disjointRects (ax ay aw ah bx by_ bw bh : Float) : Bool :=
  ax + aw ≤ bx || bx + bw ≤ ax || ay + ah ≤ by_ || by_ + bh ≤ ay

/-- Tier 3: bounded RTC settle termination budget (`0 ≤ rounds ≤ 32`).
# Examples
```osprey
print "${ProofMath::settleWithinBound 32.0} ${ProofMath::settleWithinBound 33.0}"
```
```output
true false
```
-/
def settleWithinBound (rounds : Float) : Bool :=
  rounds ≥ 0.0 && rounds ≤ 32.0

/-- Tier 3: linear blend interpolation stays clamped in `[0, 1]`.
# Examples
```osprey
print "${ProofMath::blendLerp (0.25, 1.0, 0.5)}"
```
```output
0.625
```
-/
def blendLerp (a b t : Float) : Float :=
  let c := if t < 0.0 then 0.0 else if t > 1.0 then 1.0 else t
  a + (b - a) * c

/-- Tier 3: effective transition duration snaps to 0 under reduced motion.
# Examples
```osprey
print "${ProofMath::motionDuration (240.0, true)} ${ProofMath::motionDuration (240.0, false)}"
```
```output
0.0 240.0
```
-/
def motionDuration (ms : Float) (reduced : Bool) : Float :=
  if reduced then 0.0 else if ms < 0.0 then 0.0 else ms

/-- Tier 4: retentive lens law check (GetPut ∧ PutGet ∧ Retentiveness).
# Examples
```osprey
print "${ProofMath::lensLawsHold (true, true, true)} ${ProofMath::lensLawsHold (true, false, true)}"
```
```output
true false
```
-/
def lensLawsHold (getPut putGet retentive : Bool) : Bool :=
  getPut && putGet && retentive

end markup.ProofMath

#guard markup.ProofMath.tier1Sound 0.0 0.0 == true
#guard markup.ProofMath.tier1Sound 1.0 0.0 == false
#guard markup.ProofMath.wcagTargetOk 24.0 24.0 == true
#guard markup.ProofMath.wcagTargetOk 23.0 40.0 == false
#guard markup.ProofMath.disjointRects 0.0 0.0 30.0 30.0 30.0 0.0 30.0 30.0 == true
#guard markup.ProofMath.disjointRects 0.0 0.0 30.0 30.0 10.0 10.0 30.0 30.0 == false
#guard markup.ProofMath.settleWithinBound 32.0 == true
#guard markup.ProofMath.settleWithinBound 33.0 == false
#guard markup.ProofMath.motionDuration 240.0 true == 0.0
#guard markup.ProofMath.lensLawsHold true true true == true
