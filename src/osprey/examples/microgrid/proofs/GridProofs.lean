import GridMath

/-! # Formal proofs for Helios Microgrid physics [MATH-CODE] [REVIEW-PROOFS-MODEL]

Every shipped definition in `../src/GridMath.lean` (`microgrid::GridMath`) is proved over
exact IEEE-754 doubles (rounding, signed zeros, infinities and `NaN` included).
Audited by `src/osprey/packages/uitest/tests/proofs/Axioms.lean` with zero `sorry`,
zero `axiom`, and zero `native_decide`.
-/

namespace GridProofs
open microgrid.GridMath Float.Model

/-! ## Exact IEEE-754 order lemmas -/

private def order (a b : Float) : Option Ordering := a.toModel.unpack.compare b.toModel.unpack

private theorem lt_iff {a b : Float} : a < b ↔ order a b = some .lt :=
  decide_eq_true_iff.trans beq_iff_eq

private theorem le_iff {a b : Float} : a ≤ b ↔ (order a b).any (·.isLE) = true :=
  decide_eq_true_iff

private theorem sign_swap (s t : UnpackedFloat.Sign) : compare t s = (compare s t).swap := by
  cases s <;> cases t <;> rfl

private theorem size_swap (e f : Int) (m n : Nat) :
    (compare f e).then (compare n m) = ((compare e f).then (compare m n)).swap := by
  rw [Ordering.swap_then, ← Int.compare_swap, ← Nat.compare_swap]

private theorem order_swap (a b : Float) : order b a = (order a b).map Ordering.swap := by
  unfold order
  rcases a.toModel.unpack with s | _ | s | ⟨s, m, e, _⟩ <;> rcases b.toModel.unpack with t | _ | t | ⟨t, n, f, _⟩ <;>
    (try cases s) <;> (try cases t) <;> first
    | rfl
    | exact congrArg some (size_swap e f m n)
    | exact congrArg some (congrArg Ordering.swap (size_swap e f m n))

private def Number (a : Float) : Prop := a.toModel.unpack ≠ .notANumber

private theorem number_of_le {a b : Float} (h : a ≤ b) : Number a ∧ Number b := by
  rw [le_iff] at h
  constructor <;> intro nan <;> unfold order at h <;> rw [nan] at h
  · exact absurd h (by simp [UnpackedFloat.compare])
  · revert h; cases a.toModel.unpack <;> simp [UnpackedFloat.compare]

private theorem order_of_numbers {a b : Float} (left : Number a) (right : Number b) : ∃ o, order a b = some o := by
  unfold Number at left right
  unfold order
  revert left right
  rcases a.toModel.unpack with s | _ | s | ⟨s, m, e, _⟩ <;> rcases b.toModel.unpack with t | _ | t | ⟨t, n, f, _⟩ <;>
    (try cases s) <;> (try cases t) <;> simp [UnpackedFloat.compare]

private theorem le_self {a : Float} (number : Number a) : a ≤ a := by
  obtain ⟨o, found⟩ := order_of_numbers number number
  have turned := order_swap a a
  rw [le_iff]
  rw [found] at turned ⊢
  revert turned; cases o <;> decide

private theorem le_of_lt {a b : Float} (h : a < b) : a ≤ b := by
  rw [le_iff, lt_iff.mp h]; rfl

private theorem le_of_not_gt {a b : Float} (left : Number a) (right : Number b) (h : ¬ a > b) : a ≤ b := by
  obtain ⟨o, found⟩ := order_of_numbers right left
  have other : o ≠ .lt := fun g => h (lt_iff.mpr (g ▸ found))
  rw [le_iff, order_swap, found]
  revert other; cases o <;> decide

/-! ## Shipped function invariants -/

/-- `clamp` always produces a value in `[lo, hi]` whenever `lo ≤ hi`, even for `NaN` and `±∞`. -/
theorem clamp_within (x : Float) {lo hi : Float} (bounds : lo ≤ hi) :
    lo ≤ clamp x lo hi ∧ clamp x lo hi ≤ hi := by
  unfold clamp
  split
  · exact ⟨bounds, le_self (number_of_le bounds).2⟩
  · split
    · next above inside => exact ⟨inside, le_of_not_gt (number_of_le inside).2 (number_of_le bounds).2 above⟩
    · exact ⟨le_self (number_of_le bounds).1, bounds⟩

private theorem zero_le_hundred : (0.0 : Float) ≤ 100.0 := by decide
private theorem freq_bounds : (47.5 : Float) ≤ 52.5 := by decide
private theorem freq_nominal_lo : (47.5 : Float) ≤ 50.0 := by decide
private theorem freq_nominal_hi : (50.0 : Float) ≤ 52.5 := by decide
private theorem dev_bounds : (0.0 : Float) ≤ 2.5 := by decide
private theorem zero_le_zero : (0.0 : Float) ≤ 0.0 := by decide
private theorem zero_le_one : (0.0 : Float) ≤ 1.0 := by decide
private theorem one_le_two : (1.0 : Float) ≤ 2.0 := by decide
private theorem zero_le_two : (0.0 : Float) ≤ 2.0 := by decide
private theorem two_le_two : (2.0 : Float) ≤ 2.0 := by decide

/-- Battery state-of-charge never leaves `[0.0, 100.0]` regardless of discharge rate or capacity. -/
theorem nextSoc_within (socPct batteryMw dtHours capacityMwh : Float) :
    0.0 ≤ nextSoc socPct batteryMw dtHours capacityMwh ∧
    nextSoc socPct batteryMw dtHours capacityMwh ≤ 100.0 := by
  unfold nextSoc
  split
  · exact clamp_within socPct zero_le_hundred
  · exact clamp_within _ zero_le_hundred

/-- AC bus frequency is always safely bounded within `[47.5, 52.5]` Hz for all inputs. -/
theorem gridFrequency_within (genMw demandMw inertia : Float) :
    47.5 ≤ gridFrequency genMw demandMw inertia ∧
    gridFrequency genMw demandMw inertia ≤ 52.5 := by
  unfold gridFrequency
  split
  · exact ⟨freq_nominal_lo, freq_nominal_hi⟩
  · exact clamp_within _ freq_bounds

/-- Frequency deviation from 50.0 Hz is always within `[0.0, 2.5]` Hz. -/
theorem frequencyDeviation_within (hz : Float) :
    0.0 ≤ frequencyDeviation hz ∧ frequencyDeviation hz ≤ 2.5 := by
  unfold frequencyDeviation
  exact clamp_within _ dev_bounds

/-- Renewable generation share is always within `[0.0, 100.0]`%. -/
theorem renewableShare_within (renewableMw totalGenMw : Float) :
    0.0 ≤ renewableShare renewableMw totalGenMw ∧
    renewableShare renewableMw totalGenMw ≤ 100.0 := by
  unfold renewableShare
  split
  · exact ⟨zero_le_zero, zero_le_hundred⟩
  · exact clamp_within _ zero_le_hundred

/-- Spinning reserve margin is always non-negative (`≥ 0.0` MW). -/
theorem reserveMargin_nonneg (availableMw demandMw : Float) :
    0.0 ≤ reserveMargin availableMw demandMw := by
  unfold reserveMargin
  dsimp only
  split
  · next h => exact le_of_lt h
  · exact zero_le_zero

/-- Grid carbon intensity is always non-negative (`≥ 0.0` gCO2/kWh). -/
theorem carbonIntensity_nonneg (totalGrams totalMwh : Float) :
    0.0 ≤ carbonIntensity totalGrams totalMwh := by
  unfold carbonIntensity
  split
  · exact zero_le_zero
  · dsimp only
    split
    · next h => exact le_of_lt h
    · exact zero_le_zero

/-- Operating severity rank is always bounded within `[0.0, 2.0]`. -/
theorem severityRank_within (hz : Float) :
    0.0 ≤ severityRank hz ∧ severityRank hz ≤ 2.0 := by
  unfold severityRank
  split
  · exact ⟨zero_le_two, two_le_two⟩
  · split
    · exact ⟨zero_le_one, one_le_two⟩
    · exact ⟨zero_le_zero, zero_le_two⟩

/-- Nominal 50.0 Hz frequency classifies as normal (`0.0`). -/
theorem severityRank_nominal : severityRank 50.0 = 0.0 := by decide

end GridProofs
