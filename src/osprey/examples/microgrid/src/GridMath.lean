/-! # Microgrid frequency, storage and emissions mathematics [MATH-CODE]

The Osprey module `microgrid::GridMath` is compiled directly from this Lean 4 source by
`osprey math`, so the shipped frequency droop, battery state-of-charge clamping, renewable
share, reserve margin, carbon intensity and operating-band classification are identical
in Lean and Osprey.

`../proofs/GridProofs.lean` proves safety invariants about every function below over exact
IEEE-754 doubles (including `NaN`, signed zeros and infinities), audited with zero axioms.
-/

namespace microgrid.GridMath

/-- Clamps `x` to `[lo, hi]`; `NaN` becomes `lo`. -/
def clamp (x lo hi : Float) : Float :=
  if x > hi then hi else if x >= lo then x else lo

/-- Next battery state-of-charge (%) after discharging `batteryMw` (negative = charging)
for `dtHours` from a bank of `capacityMwh`, always clamped to `[0.0, 100.0]`. -/
def nextSoc (socPct batteryMw dtHours capacityMwh : Float) : Float :=
  if capacityMwh <= 0.0 then clamp socPct 0.0 100.0
  else clamp (socPct - (batteryMw * dtHours / capacityMwh) * 100.0) 0.0 100.0

/-- AC bus frequency (Hz) under linear droop around 50.0 Hz, clamped to `[47.5, 52.5]`. -/
def gridFrequency (genMw demandMw inertia : Float) : Float :=
  if inertia <= 0.0 then 50.0
  else clamp (50.0 + (genMw - demandMw) / inertia) 47.5 52.5

/-- Absolute frequency deviation from nominal 50.0 Hz, clamped to `[0.0, 2.5]`. -/
def frequencyDeviation (hz : Float) : Float :=
  let diff := hz - 50.0
  let mag := if diff < 0.0 then 0.0 - diff else diff
  clamp mag 0.0 2.5

/-- Renewable share of total generation (%), clamped to `[0.0, 100.0]`. -/
def renewableShare (renewableMw totalGenMw : Float) : Float :=
  if totalGenMw <= 0.0 then 0.0
  else clamp (renewableMw / totalGenMw * 100.0) 0.0 100.0

/-- Non-negative spinning reserve margin (MW) above current demand. -/
def reserveMargin (availableMw demandMw : Float) : Float :=
  let spare := availableMw - demandMw
  if spare > 0.0 then spare else 0.0

/-- Non-negative grid carbon intensity (`gCO2 / kWh`), returning `0.0` when output is zero. -/
def carbonIntensity (totalGrams totalMwh : Float) : Float :=
  if totalMwh <= 0.0 then 0.0
  else
    let raw := totalGrams / totalMwh
    if raw > 0.0 then raw else 0.0

/-- Operating severity rank from bus frequency: `0.0` normal (`49.8..50.2`), `1.0` advisory
(`49.5..50.5`), `2.0` emergency (`< 49.5` or `> 50.5`). -/
def severityRank (hz : Float) : Float :=
  if hz < 49.5 || hz > 50.5 then 2.0
  else if hz < 49.8 || hz > 50.2 then 1.0
  else 0.0

end microgrid.GridMath
