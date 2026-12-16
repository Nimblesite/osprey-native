import ColourMath

/-! # What is proved about the colour maths users run [DESIGN-CORE-VERIFY] [REVIEW-PROOFS-MODEL]

Every theorem here is about a function in `../src/ColourMath.lean` itself, the source `osprey math` compiles into
`@osprey/design`, over the exact IEEE-754 doubles it runs on: rounding, signed zero, infinities and `NaN` included.
`src/osprey/packages/uitest/tests/proofs/Axioms.lean` refuses a shipped function that no theorem names.

Lean cannot look inside `Float.floor` and `Float.pow`, so `roundHalfUp` is unproved and the transfer curves `linear`
and `encoded` are proved only where they take no power. -/

namespace ShippedProofs
open design.ColourMath Float.Model

/-! ## Order on doubles -/

/-- How two doubles compare: nothing when either is `NaN`. -/
def order (a b : Float) : Option Ordering := a.toModel.unpack.compare b.toModel.unpack

theorem lt_iff {a b : Float} : a < b ↔ order a b = some .lt := decide_eq_true_iff.trans beq_iff_eq

theorem le_iff {a b : Float} : a ≤ b ↔ (order a b).any (·.isLE) = true := decide_eq_true_iff

theorem sign_swap (s t : UnpackedFloat.Sign) : compare t s = (compare s t).swap := by
  cases s <;> cases t <;> rfl

theorem size_swap (e f : Int) (m n : Nat) :
    (compare f e).then (compare n m) = ((compare e f).then (compare m n)).swap := by
  rw [Ordering.swap_then, ← Int.compare_swap, ← Nat.compare_swap]

/-- Comparing two doubles the other way round gives the opposite answer. -/
theorem order_swap (a b : Float) : order b a = (order a b).map Ordering.swap := by
  unfold order
  rcases a.toModel.unpack with s | _ | s | ⟨s, m, e, _⟩ <;> rcases b.toModel.unpack with t | _ | t | ⟨t, n, f, _⟩ <;>
    (try cases s) <;> (try cases t) <;> first
    | rfl
    | exact congrArg some (size_swap e f m n)
    | exact congrArg some (congrArg Ordering.swap (size_swap e f m n))

/-- Not `NaN`. -/
def Number (a : Float) : Prop := a.toModel.unpack ≠ .notANumber

theorem number_of_le {a b : Float} (h : a ≤ b) : Number a ∧ Number b := by
  rw [le_iff] at h
  constructor <;> intro nan <;> unfold order at h <;> rw [nan] at h
  · exact absurd h (by simp [UnpackedFloat.compare])
  · revert h; cases a.toModel.unpack <;> simp [UnpackedFloat.compare]

/-- Two numbers always compare. -/
theorem order_of_numbers {a b : Float} (left : Number a) (right : Number b) : ∃ o, order a b = some o := by
  unfold Number at left right
  unfold order
  revert left right
  rcases a.toModel.unpack with s | _ | s | ⟨s, m, e, _⟩ <;> rcases b.toModel.unpack with t | _ | t | ⟨t, n, f, _⟩ <;>
    (try cases s) <;> (try cases t) <;> simp [UnpackedFloat.compare]

theorem le_self {a : Float} (number : Number a) : a ≤ a := by
  obtain ⟨o, found⟩ := order_of_numbers number number
  have turned := order_swap a a
  rw [le_iff]
  rw [found] at turned ⊢
  revert turned; cases o <;> decide

/-- Strictly below means at or below. -/
theorem le_of_lt {a b : Float} (h : a < b) : a ≤ b := by
  rw [le_iff, lt_iff.mp h]; rfl

/-- At or below rules out strictly above. -/
theorem not_gt_of_le {a b : Float} (h : a ≤ b) : ¬ a > b := by
  intro g
  rw [le_iff, order_swap, lt_iff.mp g] at h
  exact absurd h (by decide)

/-- Of two numbers, the one not above the other is at or below it. -/
theorem le_of_not_gt {a b : Float} (left : Number a) (right : Number b) (h : ¬ a > b) : a ≤ b := by
  obtain ⟨o, found⟩ := order_of_numbers right left
  have other : o ≠ .lt := fun g => h (lt_iff.mpr (g ▸ found))
  rw [le_iff, order_swap, found]
  revert other; cases o <;> decide

/-! ## Clamping: an opacity is always between 0 and 1 -/

/-- Whatever comes in, `NaN` and the infinities included, a clamped value lies within its bounds. -/
theorem clamp_within (x : Float) {lo hi : Float} (bounds : lo ≤ hi) :
    lo ≤ clamp x lo hi ∧ clamp x lo hi ≤ hi := by
  unfold clamp
  split
  · exact ⟨bounds, le_self (number_of_le bounds).2⟩
  · split
    · next above inside => exact ⟨inside, le_of_not_gt (number_of_le inside).2 (number_of_le bounds).2 above⟩
    · exact ⟨le_self (number_of_le bounds).1, bounds⟩

/-- A value already within the bounds comes back untouched, to the last bit. -/
theorem clamp_inside {x lo hi : Float} (low : lo ≤ x) (high : x ≤ hi) : clamp x lo hi = x := by
  simp [clamp, not_gt_of_le high, low]

theorem unit_range (v : Float) : 0.0 ≤ unit v ∧ unit v ≤ 1.0 :=
  clamp_within v (by decide)

theorem unit_settles (v : Float) : unit (unit v) = unit v :=
  clamp_inside (unit_range v).1 (unit_range v).2

/-- Something that is no number counts as fully transparent. -/
theorem unit_nan : unit Float.nan = 0.0 := by decide +kernel

/-- Fading never leaves 0 to 1, even for an infinite share of nothing. -/
theorem fadeAlpha_range (alpha share : Float) : 0.0 ≤ fadeAlpha alpha share ∧ fadeAlpha alpha share ≤ 1.0 :=
  unit_range _

theorem fadeAlpha_infinite : fadeAlpha 0.0 Float.inf = 0.0 := by decide +kernel

/-! ## Laying one colour over another -/

theorem blendAlpha_range (upper lower : Float) : 0.0 ≤ blendAlpha upper lower ∧ blendAlpha upper lower ≤ 1.0 :=
  unit_range _

theorem blendAlpha_ends : blendAlpha 0.0 0.0 = 0.0 ∧ blendAlpha 1.0 0.0 = 1.0 ∧ blendAlpha 0.0 1.0 = 1.0 ∧
    blendAlpha 1.0 1.0 = 1.0 ∧ blendAlpha 0.5 0.2 = 0.6 := by decide +kernel

/-- Nothing laid over nothing leaves the lower channel as it was, whatever the two channels hold. -/
theorem blendOver_nothing (upper lower : Float) : blendOver upper lower 0.0 0.0 = lower := by
  have empty : unit 0.0 + unit 0.0 * (1.0 - unit 0.0) ≤ 0.0 := by decide +kernel
  simp [blendOver, empty]

/-- A channel's number, from 0 to 255. -/
def byte (n : Fin 256) : Float := n.val.toUInt64.toFloat

/-- Over an opaque colour, only the upper layer's alpha is left in the sum. -/
theorem blendOver_parts {upper lower u rest whole : Float} (share : unit u = u) (left : 1.0 - u = rest)
    (total : u + unit 1.0 * rest = whole) (some : ¬ whole ≤ 0.0) :
    blendOver upper lower u 1.0 = (upper * u + lower * unit 1.0 * rest) / whole := by
  simp [blendOver, share, left, total, some]

def zero : Float := .ofBits 0
def one : Float := .ofBits 0x3FF0000000000000
def white : Float := .ofBits 0x406FE00000000000

theorem names : zero = 0.0 ∧ one = 1.0 ∧ white = 255.0 ∧ unit 1.0 = one := by decide +kernel

theorem nothing_left : zero * zero = zero ∧ white * zero = zero ∧ zero * one * zero = zero ∧
    white * one * zero = zero := by decide +kernel

/-- Multiplying by one, adding nothing and dividing by one keep a channel to the last bit. -/
theorem byte_kept : ∀ n : Fin 256, byte n * one = byte n ∧ byte n + zero = byte n ∧ zero + byte n = byte n ∧
    byte n / one = byte n := by decide +kernel

/-- Every opaque channel hides black and white beneath it exactly. -/
theorem blendOver_opaque (n : Fin 256) : blendOver (byte n) 0.0 1.0 1.0 = byte n ∧
    blendOver (byte n) 255.0 1.0 1.0 = byte n := by
  have parts := fun lower => @blendOver_parts (byte n) lower 1.0 zero one
    (by decide +kernel) (by decide +kernel) (by decide +kernel) (by decide +kernel)
  rw [parts, parts, names.2.2.2, ← names.1, ← names.2.1, ← names.2.2.1]
  simp [nothing_left, byte_kept]

/-- Every channel shows through a clear layer of black or white exactly. -/
theorem blendOver_clear (n : Fin 256) : blendOver 0.0 (byte n) 0.0 1.0 = byte n ∧
    blendOver 255.0 (byte n) 0.0 1.0 = byte n := by
  have parts := fun upper => @blendOver_parts upper (byte n) 0.0 one one
    (by decide +kernel) (by decide +kernel) (by decide +kernel) (by decide +kernel)
  rw [parts, parts, names.2.2.2, ← names.1, ← names.2.2.1]
  simp [nothing_left, byte_kept]

/-! ## Contrast -/

/-- Which colour is the text and which the background makes no difference. -/
theorem contrastRatio_swap {a b : Float} (known : a < b ∨ b < a) : contrastRatio a b = contrastRatio b a := by
  rcases known with h | h <;>
    simp [contrastRatio, le_of_lt h, show ¬ _ ≤ _ from fun g => not_gt_of_le g h]

theorem contrastRatio_ends : contrastRatio 0.0 1.0 = 21.0 ∧ contrastRatio 0.0 0.0 = 1.0 ∧
    contrastRatio 1.0 1.0 = 1.0 := by decide +kernel

theorem luminance_ends : luminance 0.0 0.0 0.0 = 0.0 ∧ luminance 1.0 1.0 1.0 = 1.0 := by decide +kernel

/-- Each channel counts for its WCAG weight. -/
theorem luminance_weights : luminance 1.0 0.0 0.0 = 0.2126 ∧ luminance 0.0 1.0 0.0 = 0.7152 ∧
    luminance 0.0 0.0 1.0 = 0.0722 := by decide +kernel

/-! ## Transfer curves, where they are straight lines -/

theorem linear_straight {v : Float} (low : v ≤ 0.04045) : linear v = v / 12.92 := by simp [linear, low]

theorem encoded_straight {v : Float} (low : v ≤ 0.0031308) : encoded v = 12.92 * v := by simp [encoded, low]

theorem black_stays_black : linear 0.0 = 0.0 ∧ encoded 0.0 = 0.0 := by decide +kernel

end ShippedProofs
