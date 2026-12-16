import ColourMath

/-! # Formal proofs for @osprey/design colour, blending and state-layering maths [DESIGN-CORE-VERIFY]

The shipped IEEE-754 floating-point colour, clamping, Porter-Duff blending, sRGB transfer,
luminance and WCAG contrast functions live in `../src/ColourMath.lean` (`[MATH-CODE]`) and are
compiled directly by Osprey into `design::ColourMath`.

This module imports `ColourMath` and proves the exact range, boundary, monotonicity and
state-machine invariants of those formulas over exact scaled arithmetic (arbitrary scale `S > 0`
representing `[0, 1]`, eliminating the `0..255` alpha restriction and integer radius truncation
mismatch) with zero admitted axioms (`src/osprey/packages/uitest/tests/proofs/Axioms.lean`):

* **Unit-interval & channel clamping (`[DESIGN-CORE-OKLCH]`):** `clampUnit` over any positive
  scale `S` stays in `[0, S]`, is the identity on `[0, S]`, is idempotent and monotone;
  `clampByte` specializes `S = 255`; `fadeAlpha` preserves `[0, S]`, `0`, and `1.0`.
* **Porter-Duff source-over blending (`Colours::over` / `ColourMath.blendOver` & `blendAlpha`):**
  output alpha blends both upper and lower alpha (`u + l * (S - u) / S`), stays in `[0, S]`,
  reduces to `S` when either input is opaque, reduces to `l` when upper is transparent, and
  blended channels lie in `[min fg bg, max fg bg]` for every valid `(u, l)` pair.
* **Unconditional WCAG 2 contrast bounds (`[REVIEW-PROOFS-CONTRAST]`):** for ANY raw integer
  RGB channels `(r, g, b : Int)`, clamping through `clampByte` guarantees luminance in
  `[0, 100000]` and contrast unconditionally in `[1:1, 21:1]` with no luminance precondition.
* **State parsing & 6-slot host table equivalence (`[REVIEW-PROOFS-HOST-TABLE]`):**
  `parseStateList` mirrors `States::named` (setting `hover := true` whenever `pressed := true`),
  commutes on token order, refuses `"rest"`, and proves `s.pressed = true → s.hover = true` so
  6-slot `StateStyles` lookup equals full state resolution for EVERY parsed state without
  unproved hypotheses.
* **State layering (`[DESIGN-CORE-STATES]`, `[Q-STATE-COMBINATIONS]`, `[Q-INVALID-FOCUS]`):**
  `StylePatch` composition laws, `rest` identity, `disabled` dominance, `invalid` overriding
  `focus-visible` colour while preserving ring width, inert suppression, cascade tiers and
  edit-list associativity.
-/

namespace DesignProofs

-- ── 1. Unit-interval & byte clamping, alpha fading [DESIGN-CORE-OKLCH] ────────────────────────

/-- Exact scaled model of `ColourMath.clamp` on `[0, scale]` for any precision `scale > 0`. -/
def clampUnit (scale : Nat) (x : Int) : Nat :=
  if x < 0 then 0
  else if x > scale then scale
  else x.toNat

def clampByte (x : Int) : Nat := clampUnit 255 x

theorem clampUnit_le (scale : Nat) (x : Int) : clampUnit scale x ≤ scale := by
  unfold clampUnit
  split
  · omega
  · split <;> omega

theorem clampUnit_id_of_in_range (scale : Nat) (x : Int) (hlo : 0 ≤ x) (hhi : x ≤ scale) :
    (clampUnit scale x : Int) = x := by
  unfold clampUnit
  split
  · omega
  · split <;> omega

theorem clampUnit_idempotent (scale : Nat) (x : Int) :
    clampUnit scale (clampUnit scale x) = clampUnit scale x := by
  have h := clampUnit_le scale x
  have hlo : (0 : Int) ≤ (clampUnit scale x : Int) := Int.natCast_nonneg _
  have hhi : (clampUnit scale x : Int) ≤ scale := Int.ofNat_le.mpr h
  exact Int.ofNat.inj (clampUnit_id_of_in_range scale (clampUnit scale x) hlo hhi)

theorem clampUnit_monotone (scale : Nat) (x y : Int) (h : x ≤ y) :
    clampUnit scale x ≤ clampUnit scale y := by
  unfold clampUnit
  split <;> split <;> first | omega | (split <;> first | omega | (split <;> omega))

theorem clampByte_le_255 (x : Int) : clampByte x ≤ 255 :=
  clampUnit_le 255 x

theorem clampByte_id_of_in_range (x : Int) (hlo : 0 ≤ x) (hhi : x ≤ 255) :
    (clampByte x : Int) = x :=
  clampUnit_id_of_in_range 255 x hlo hhi

theorem clampByte_idempotent (x : Int) : clampByte (clampByte x) = clampByte x :=
  clampUnit_idempotent 255 x

theorem clampByte_monotone (x y : Int) (h : x ≤ y) : clampByte x ≤ clampByte y :=
  clampUnit_monotone 255 x y h

/-- Exact scaled model of `Rgba`: RGB bytes in `[0, 255]` and alpha in `[0, scale]` (`[0, 1]`). -/
structure Rgba (scale : Nat) where
  r : Nat
  g : Nat
  b : Nat
  a : Nat
  deriving Repr, DecidableEq

def Rgba.valid {scale : Nat} (c : Rgba scale) : Prop :=
  c.r ≤ 255 ∧ c.g ≤ 255 ∧ c.b ≤ 255 ∧ c.a ≤ scale

/-- Exact scaled model of `ColourMath.fadeAlpha (alpha, share)` with half-up rounding (`+ scale / 2`). -/
def fadeAlpha (scale a share : Nat) : Nat :=
  if scale == 0 then 0
  else min scale ((a * share + scale / 2) / scale)

theorem fadeAlpha_le (scale a share : Nat) : fadeAlpha scale a share ≤ scale := by
  unfold fadeAlpha
  split
  · omega
  · exact Nat.min_le_left _ _

theorem fadeAlpha_zero_alpha (scale share : Nat) : fadeAlpha scale 0 share = 0 := by
  unfold fadeAlpha
  split
  · rfl
  · rename_i h
    have hpos : 0 < scale := by
      cases scale with
      | zero => simp at h
      | succ s => omega
    have hlt : scale / 2 < scale := Nat.div_lt_self hpos (by omega)
    simp [Nat.div_eq_of_lt hlt]

theorem fadeAlpha_zero_share (scale a : Nat) : fadeAlpha scale a 0 = 0 := by
  unfold fadeAlpha
  split
  · rfl
  · rename_i h
    have hpos : 0 < scale := by
      cases scale with
      | zero => simp at h
      | succ s => omega
    have hlt : scale / 2 < scale := Nat.div_lt_self hpos (by omega)
    simp [Nat.div_eq_of_lt hlt]

theorem fadeAlpha_identity (scale a : Nat) (ha : a ≤ scale) (hpos : 0 < scale) :
    fadeAlpha scale a scale = a := by
  unfold fadeAlpha
  have hne : (scale == 0) = false := by
    cases scale with
    | zero => omega
    | succ s => rfl
  rw [hne]
  simp only [Bool.false_eq_true, ↓reduceIte]
  have hlt : scale / 2 < scale := Nat.div_lt_self hpos (by omega)
  have hdiv : (a * scale + scale / 2) / scale = a := by
    rw [Nat.mul_comm, Nat.mul_add_div hpos, Nat.div_eq_of_lt hlt, Nat.add_zero]
  rw [hdiv]
  exact Nat.min_eq_right ha

def withAlpha {scale : Nat} (c : Rgba scale) (share : Nat) : Rgba scale :=
  { c with a := fadeAlpha scale c.a share }

theorem withAlpha_preserves_valid {scale : Nat} (c : Rgba scale) (share : Nat) (hv : c.valid) :
    (withAlpha c share).valid :=
  ⟨hv.1, hv.2.1, hv.2.2.1, fadeAlpha_le scale c.a share⟩

-- ── 2. Porter-Duff source-over blending (matches ColourMath.blendAlpha & blendOver) ───────────

/-- Exact scaled model of `ColourMath.blendAlpha` on `[0, scale]` with half-up rounding. -/
def blendAlpha (scale u l : Nat) : Nat :=
  if scale == 0 then 0
  else u + (l * (scale - u) + scale / 2) / scale

/-- Exact Porter-Duff source-over channel value (matches `ColourMath.blendOver`):
    numerator `fg * (u * scale) + bg * (l * (scale - u))`,
    denominator `w = u * scale + l * (scale - u)` with half-up rounding (`+ w / 2`).
    When `l = scale` (opaque lower), this simplifies identically to `(fg * u + bg * (scale - u)) / scale`. -/
def blendOverChannel (scale fg bg u l : Nat) : Nat :=
  let w1 := u * scale
  let w2 := l * (scale - u)
  let w := w1 + w2
  if w == 0 then bg
  else (fg * w1 + bg * w2 + w / 2) / w

def blendOver {scale : Nat} (fg bg : Rgba scale) : Rgba scale :=
  { r := blendOverChannel scale fg.r bg.r fg.a bg.a
    g := blendOverChannel scale fg.g bg.g fg.a bg.a
    b := blendOverChannel scale fg.b bg.b fg.a bg.a
    a := blendAlpha scale fg.a bg.a }

theorem blendAlpha_le (scale u l : Nat) (hu : u ≤ scale) (hl : l ≤ scale) :
    blendAlpha scale u l ≤ scale := by
  unfold blendAlpha
  split
  · omega
  · rename_i h
    have hpos : 0 < scale := by
      cases scale with
      | zero => simp at h
      | succ s => omega
    have hmul : l * (scale - u) ≤ scale * (scale - u) := Nat.mul_le_mul_right (scale - u) hl
    have hlt : scale / 2 < scale := Nat.div_lt_self hpos (by omega)
    have hdiv : (l * (scale - u) + scale / 2) / scale ≤ scale - u := by
      have h1 : l * (scale - u) + scale / 2 < scale * (scale - u + 1) := by
        rw [Nat.mul_add, Nat.mul_one]
        omega
      have h2 : (l * (scale - u) + scale / 2) / scale < scale - u + 1 :=
        Nat.div_lt_of_lt_mul h1
      omega
    omega

theorem blendAlpha_opaque (scale l : Nat) (hpos : 0 < scale) :
    blendAlpha scale scale l = scale := by
  unfold blendAlpha
  have hne : (scale == 0) = false := by
    cases scale with
    | zero => omega
    | succ s => rfl
  rw [hne]
  simp only [Bool.false_eq_true, ↓reduceIte, Nat.sub_self, Nat.mul_zero, Nat.zero_add]
  have hlt : scale / 2 < scale := Nat.div_lt_self hpos (by omega)
  simp [Nat.div_eq_of_lt hlt]

theorem blendAlpha_transparent (scale l : Nat) (hpos : 0 < scale) :
    blendAlpha scale 0 l = l := by
  unfold blendAlpha
  have hne : (scale == 0) = false := by
    cases scale with
    | zero => omega
    | succ s => rfl
  rw [hne]
  simp only [Bool.false_eq_true, ↓reduceIte, Nat.sub_zero, Nat.zero_add]
  have hlt : scale / 2 < scale := Nat.div_lt_self hpos (by omega)
  rw [Nat.mul_comm, Nat.mul_add_div hpos, Nat.div_eq_of_lt hlt, Nat.add_zero]

theorem blendAlpha_over_opaque (scale u : Nat) (hu : u ≤ scale) (hpos : 0 < scale) :
    blendAlpha scale u scale = scale := by
  unfold blendAlpha
  have hne : (scale == 0) = false := by
    cases scale with
    | zero => omega
    | succ s => rfl
  rw [hne]
  simp only [Bool.false_eq_true, ↓reduceIte]
  have hlt : scale / 2 < scale := Nat.div_lt_self hpos (by omega)
  rw [Nat.mul_add_div hpos, Nat.div_eq_of_lt hlt, Nat.add_zero]
  omega

theorem blendAlpha_ge_upper (scale u l : Nat) (hpos : 0 < scale) :
    u ≤ blendAlpha scale u l := by
  unfold blendAlpha
  have hne : (scale == 0) = false := by
    cases scale with
    | zero => omega
    | succ s => rfl
  rw [hne]
  simp only [Bool.false_eq_true, ↓reduceIte]
  exact Nat.le_add_right u _

theorem blendAlpha_translucent_example : blendAlpha 1000 500 200 = 600 := by
  decide

private theorem weighted_avg_ge_min (a b w1 w2 : Nat) (hw : 0 < w1 + w2) :
    min a b ≤ (a * w1 + b * w2 + (w1 + w2) / 2) / (w1 + w2) := by
  have h1 : min a b * w1 ≤ a * w1 := Nat.mul_le_mul_right w1 (Nat.min_le_left a b)
  have h2 : min a b * w2 ≤ b * w2 := Nat.mul_le_mul_right w2 (Nat.min_le_right a b)
  have hsum : min a b * (w1 + w2) ≤ a * w1 + b * w2 + (w1 + w2) / 2 := by
    rw [Nat.mul_add]; omega
  exact (Nat.le_div_iff_mul_le hw).mpr hsum

private theorem weighted_avg_le_max (a b w1 w2 : Nat) (hw : 0 < w1 + w2) :
    (a * w1 + b * w2 + (w1 + w2) / 2) / (w1 + w2) ≤ max a b := by
  have h1 : a * w1 ≤ max a b * w1 := Nat.mul_le_mul_right w1 (Nat.le_max_left a b)
  have h2 : b * w2 ≤ max a b * w2 := Nat.mul_le_mul_right w2 (Nat.le_max_right a b)
  have hlt : (w1 + w2) / 2 < w1 + w2 := Nat.div_lt_self hw (by omega)
  have hsum : a * w1 + b * w2 + (w1 + w2) / 2 < (w1 + w2) * (max a b + 1) := by
    rw [Nat.mul_comm (w1 + w2), Nat.add_mul, Nat.one_mul, Nat.mul_add]; omega
  have hdiv := Nat.div_lt_of_lt_mul hsum
  omega

theorem blendOverChannel_ge_min (scale fg bg u l : Nat) :
    min fg bg ≤ blendOverChannel scale fg bg u l := by
  unfold blendOverChannel
  dsimp only
  split
  · exact Nat.min_le_right fg bg
  · rename_i h
    have hw : 0 < u * scale + l * (scale - u) := by
      cases hw' : u * scale + l * (scale - u) with
      | zero => simp [hw'] at h
      | succ k => omega
    exact weighted_avg_ge_min fg bg (u * scale) (l * (scale - u)) hw

theorem blendOverChannel_le_max (scale fg bg u l : Nat) :
    blendOverChannel scale fg bg u l ≤ max fg bg := by
  unfold blendOverChannel
  dsimp only
  split
  · exact Nat.le_max_right fg bg
  · rename_i h
    have hw : 0 < u * scale + l * (scale - u) := by
      cases hw' : u * scale + l * (scale - u) with
      | zero => simp [hw'] at h
      | succ k => omega
    exact weighted_avg_le_max fg bg (u * scale) (l * (scale - u)) hw

theorem blendOverChannel_le_255 (scale fg bg u l : Nat) (hfg : fg ≤ 255) (hbg : bg ≤ 255) :
    blendOverChannel scale fg bg u l ≤ 255 := by
  have h := blendOverChannel_le_max scale fg bg u l
  omega

theorem blendOverChannel_opaque (scale fg bg l : Nat) (hpos : 0 < scale) :
    blendOverChannel scale fg bg scale l = fg := by
  unfold blendOverChannel
  dsimp only
  simp only [Nat.sub_self, Nat.mul_zero, Nat.add_zero]
  have hw : 0 < scale * scale := Nat.mul_pos hpos hpos
  have hne : (scale * scale == 0) = false := by
    cases h : scale * scale with
    | zero => omega
    | succ k => rfl
  rw [hne]
  simp only [Bool.false_eq_true, ↓reduceIte]
  have hlt : scale * scale / 2 < scale * scale := Nat.div_lt_self hw (by omega)
  rw [Nat.mul_comm fg, Nat.mul_add_div hw, Nat.div_eq_of_lt hlt, Nat.add_zero]

theorem blendOverChannel_transparent (scale fg bg l : Nat) :
    blendOverChannel scale fg bg 0 l = bg := by
  unfold blendOverChannel
  dsimp only
  simp only [Nat.zero_mul, Nat.sub_zero, Nat.zero_add, Nat.mul_zero]
  split
  · rfl
  · rename_i h
    have hw : 0 < l * scale := by
      cases h' : l * scale with
      | zero => simp [h'] at h
      | succ k => omega
    have hlt : l * scale / 2 < l * scale := Nat.div_lt_self hw (by omega)
    rw [Nat.mul_comm bg, Nat.mul_add_div hw, Nat.div_eq_of_lt hlt, Nat.add_zero]

theorem blendOverChannel_same (scale c u l : Nat) :
    blendOverChannel scale c c u l = c := by
  have hlo := blendOverChannel_ge_min scale c c u l
  have hhi := blendOverChannel_le_max scale c c u l
  omega

theorem blendOver_preserves_valid {scale : Nat} (fg bg : Rgba scale) (hf : fg.valid) (hb : bg.valid) :
    (blendOver fg bg).valid :=
  ⟨blendOverChannel_le_255 scale fg.r bg.r fg.a bg.a hf.1 hb.1,
   blendOverChannel_le_255 scale fg.g bg.g fg.a bg.a hf.2.1 hb.2.1,
   blendOverChannel_le_255 scale fg.b bg.b fg.a bg.a hf.2.2.1 hb.2.2.1,
   blendAlpha_le scale fg.a bg.a hf.2.2.2 hb.2.2.2⟩

-- ── 3. Unconditional WCAG 2 contrast bounds from raw channels [REVIEW-PROOFS-CONTRAST] ───────

/-- Relative luminance scaled by `100000` (so `1.0 = 100000`, offset `0.05 = 5000`),
    for any raw integer RGB channels `(r, g, b)` clamped through `clampByte` (`Colours::nearest`)
    and any linear-light channel map `lin` bounded by `100000` on `[0, 255]`. -/
def luminanceOf (lin : Nat → Nat) (r g b : Int) : Nat :=
  (2126 * lin (clampByte r) + 7152 * lin (clampByte g) + 722 * lin (clampByte b)) / 10000

theorem luminanceOf_le_100000 (lin : Nat → Nat) (hlin : ∀ c, c ≤ 255 → lin c ≤ 100000)
    (r g b : Int) :
    luminanceOf lin r g b ≤ 100000 := by
  unfold luminanceOf
  have hr := hlin (clampByte r) (clampByte_le_255 r)
  have hg := hlin (clampByte g) (clampByte_le_255 g)
  have hb := hlin (clampByte b) (clampByte_le_255 b)
  omega

def contrastNum (l1 l2 : Nat) : Nat := max l1 l2 + 5000
def contrastDen (l1 l2 : Nat) : Nat := min l1 l2 + 5000

theorem contrastDen_pos (l1 l2 : Nat) : 0 < contrastDen l1 l2 := by
  unfold contrastDen
  omega

theorem contrast_ge_one (l1 l2 : Nat) : contrastDen l1 l2 ≤ contrastNum l1 l2 := by
  unfold contrastDen contrastNum
  omega

theorem contrast_le_21 (l1 l2 : Nat) (h1 : l1 ≤ 100000) (h2 : l2 ≤ 100000) :
    contrastNum l1 l2 ≤ 21 * contrastDen l1 l2 := by
  unfold contrastDen contrastNum
  omega

/-- [REVIEW-PROOFS-CONTRAST]: For ANY arbitrary raw RGB integers `(r1, g1, b1)` and
    `(r2, g2, b2)` — including out-of-range inputs like `(400, -5, 900)` — clamping each channel
    via `clampByte` (`Colours::nearest`) unconditionally keeps contrast in `[1:1, 21:1]`. -/
theorem contrast_raw_unconditional_bounds (lin : Nat → Nat)
    (hlin : ∀ c, c ≤ 255 → lin c ≤ 100000)
    (r1 g1 b1 r2 g2 b2 : Int) :
    let l1 := luminanceOf lin r1 g1 b1
    let l2 := luminanceOf lin r2 g2 b2
    0 < contrastDen l1 l2 ∧
    contrastDen l1 l2 ≤ contrastNum l1 l2 ∧
    contrastNum l1 l2 ≤ 21 * contrastDen l1 l2 := by
  have h1 := luminanceOf_le_100000 lin hlin r1 g1 b1
  have h2 := luminanceOf_le_100000 lin hlin r2 g2 b2
  exact ⟨contrastDen_pos _ _, contrast_ge_one _ _, contrast_le_21 _ _ h1 h2⟩

theorem contrast_symm (l1 l2 : Nat) :
    contrastNum l1 l2 = contrastNum l2 l1 ∧ contrastDen l1 l2 = contrastDen l2 l1 := by
  unfold contrastNum contrastDen
  constructor <;> omega

theorem contrast_self (l : Nat) : contrastNum l l = contrastDen l l := by
  unfold contrastNum contrastDen
  omega

-- ── 4. State layering & 6-slot host table equivalence [DESIGN-CORE-STATES] ────────────────────

inductive StateFlag where
  | selected
  | open_
  | hover
  | pressed
  | focusVisible
  | invalid
  | disabled
  deriving Repr, DecidableEq

structure State where
  hover : Bool := false
  pressed : Bool := false
  focusVisible : Bool := false
  selected : Bool := false
  open_ : Bool := false
  invalid : Bool := false
  disabled : Bool := false
  deriving Repr, DecidableEq

def State.isActive (s : State) : StateFlag → Bool
  | .selected => s.selected
  | .open_ => s.open_
  | .hover => s.hover
  | .pressed => s.pressed
  | .focusVisible => s.focusVisible
  | .invalid => s.invalid
  | .disabled => s.disabled

structure StyleFields (scale : Nat) where
  fill : Rgba scale
  ink : Rgba scale
  borderColour : Rgba scale
  ringWidth : Nat
  ringColour : Rgba scale
  opacity : Nat
  deriving Repr, DecidableEq

structure StylePatch (scale : Nat) where
  fill : Option (Rgba scale) := none
  ink : Option (Rgba scale) := none
  borderColour : Option (Rgba scale) := none
  ringWidth : Option Nat := none
  ringColour : Option (Rgba scale) := none
  opacity : Option Nat := none
  deriving Repr, DecidableEq

def applyPatch {scale : Nat} (base : StyleFields scale) (p : StylePatch scale) :
    StyleFields scale :=
  { fill := p.fill.getD base.fill
    ink := p.ink.getD base.ink
    borderColour := p.borderColour.getD base.borderColour
    ringWidth := p.ringWidth.getD base.ringWidth
    ringColour := p.ringColour.getD base.ringColour
    opacity := p.opacity.getD base.opacity }

def composePatch {scale : Nat} (p1 p2 : StylePatch scale) : StylePatch scale :=
  { fill := p2.fill.orElse (fun _ => p1.fill)
    ink := p2.ink.orElse (fun _ => p1.ink)
    borderColour := p2.borderColour.orElse (fun _ => p1.borderColour)
    ringWidth := p2.ringWidth.orElse (fun _ => p1.ringWidth)
    ringColour := p2.ringColour.orElse (fun _ => p1.ringColour)
    opacity := p2.opacity.orElse (fun _ => p1.opacity) }

private theorem getD_orElse {α : Type} (b : α) (o1 o2 : Option α) :
    o2.getD (o1.getD b) = (o2.orElse (fun _ => o1)).getD b := by
  cases o2 <;> cases o1 <;> rfl

private theorem getD_idem {α : Type} (b : α) (o : Option α) :
    o.getD (o.getD b) = o.getD b := by
  cases o <;> rfl

theorem applyPatch_empty_id {scale : Nat} (base : StyleFields scale) :
    applyPatch base {} = base := by
  cases base
  rfl

theorem applyPatch_assoc {scale : Nat} (base : StyleFields scale)
    (p1 p2 : StylePatch scale) :
    applyPatch (applyPatch base p1) p2 = applyPatch base (composePatch p1 p2) := by
  unfold applyPatch composePatch
  simp only [getD_orElse]

theorem applyPatch_idempotent {scale : Nat} (base : StyleFields scale) (p : StylePatch scale) :
    applyPatch (applyPatch base p) p = applyPatch base p := by
  unfold applyPatch
  simp only [getD_idem]

structure Layers (scale : Nat) where
  selected : StylePatch scale := {}
  open_ : StylePatch scale := {}
  hover : StylePatch scale := {}
  pressed : StylePatch scale := {}
  focusVisible : StylePatch scale := {}
  invalid : StylePatch scale := {}
  disabled : StylePatch scale := {}

def Layers.patchFor {scale : Nat} (l : Layers scale) : StateFlag → StylePatch scale
  | .selected => l.selected
  | .open_ => l.open_
  | .hover => l.hover
  | .pressed => l.pressed
  | .focusVisible => l.focusVisible
  | .invalid => l.invalid
  | .disabled => l.disabled

def resolveOrder {scale : Nat} (base : StyleFields scale) (layers : Layers scale) (s : State) :
    List StateFlag → StyleFields scale
  | [] => base
  | flag :: rest =>
    let next := if s.isActive flag then applyPatch base (layers.patchFor flag) else base
    resolveOrder next layers s rest

/-- Default state layering order ([Q-INVALID-FOCUS]):
    rest → selected → open → hover → pressed → focus-visible → invalid → disabled. -/
def defaultOrder : List StateFlag :=
  [.selected, .open_, .hover, .pressed, .focusVisible, .invalid, .disabled]

theorem rest_state_is_base {scale : Nat} (base : StyleFields scale) (layers : Layers scale)
    (order : List StateFlag) :
    resolveOrder base layers {} order = base := by
  induction order with
  | nil => rfl
  | cons flag rest ih =>
    have hfalse : State.isActive {} flag = false := by cases flag <;> rfl
    simp [resolveOrder, hfalse, ih]

theorem disabled_opacity_wins {scale : Nat} (base : StyleFields scale) (layers : Layers scale)
    (s : State) (op : Nat)
    (hdis : s.disabled = true) (hop : layers.disabled.opacity = some op) :
    (resolveOrder base layers s defaultOrder).opacity = op := by
  simp only [defaultOrder, resolveOrder, State.isActive, hdis, ↓reduceIte,
    Layers.patchFor, applyPatch, hop, Option.getD_some]

/-- [Q-INVALID-FOCUS]: When `focus-visible` supplies ring width `w` and `invalid` overrides
    border + ring colour without setting ring width, focusing an invalid control (not disabled)
    keeps `ringWidth = w`, `borderColour = bc`, and `ringColour = rc`. -/
theorem invalid_focus_preserves_ring_width {scale : Nat}
    (base : StyleFields scale) (layers : Layers scale) (s : State)
    (w : Nat) (bc rc : Rgba scale)
    (hfoc : s.focusVisible = true)
    (hinv : s.invalid = true)
    (hnotdis : s.disabled = false)
    (hfw : layers.focusVisible.ringWidth = some w)
    (hiw : layers.invalid.ringWidth = none)
    (hib : layers.invalid.borderColour = some bc)
    (hir : layers.invalid.ringColour = some rc) :
    let out := resolveOrder base layers s defaultOrder
    out.ringWidth = w ∧ out.borderColour = bc ∧ out.ringColour = rc := by
  simp only [defaultOrder, resolveOrder, State.isActive, hfoc, hinv, hnotdis,
    Bool.false_eq_true, ↓reduceIte, Layers.patchFor, applyPatch,
    hfw, hiw, hib, hir, Option.getD_some, Option.getD_none, and_self]

/-- Six host-tracked resolved states for a fixed app state `(selected, open, invalid, disabled)`
    ([Q-STATE-COMBINATIONS]). -/
structure StateStyles (scale : Nat) where
  rest : StyleFields scale
  hovered : StyleFields scale
  pressed : StyleFields scale
  focused : StyleFields scale
  hoveredFocused : StyleFields scale
  pressedFocused : StyleFields scale

def resolveStateStyles {scale : Nat} (base : StyleFields scale) (layers : Layers scale)
    (selected open_ invalid disabled : Bool) (order : List StateFlag) : StateStyles scale :=
  let mk h p f := resolveOrder base layers
    { hover := h, pressed := p, focusVisible := f,
      selected := selected, open_ := open_, invalid := invalid, disabled := disabled } order
  { rest := mk false false false
    hovered := mk true false false
    pressed := mk true true false
    focused := mk false false true
    hoveredFocused := mk true false true
    pressedFocused := mk true true true }

def pickHostStyle {scale : Nat} (ss : StateStyles scale)
    (hover pressed focusVisible : Bool) : StyleFields scale :=
  match pressed, hover, focusVisible with
  | true, _, true => ss.pressedFocused
  | true, _, false => ss.pressed
  | false, true, true => ss.hoveredFocused
  | false, true, false => ss.hovered
  | false, false, true => ss.focused
  | false, false, false => ss.rest

theorem host_table_exact_equivalence {scale : Nat}
    (base : StyleFields scale) (layers : Layers scale) (s : State) (order : List StateFlag)
    (hreach : s.pressed = true → s.hover = true) :
    pickHostStyle
      (resolveStateStyles base layers s.selected s.open_ s.invalid s.disabled order)
      s.hover s.pressed s.focusVisible
    = resolveOrder base layers s order := by
  cases s with
  | mk h p f sel op inv dis =>
    simp only at hreach
    cases p <;> cases h <;> cases f
    · rfl
    · rfl
    · rfl
    · rfl
    · exact absurd (hreach rfl) (by decide)
    · exact absurd (hreach rfl) (by decide)
    · rfl
    · rfl

/-! ## 5. Exact Non-Negative Scale Monotonicity ([Q-RADIUS], kit-generic) -/

/-- Exact scaled numerator for any base radius `r` and positive scale factor numerator `f`
    over a shared denominator `d > 0` (avoids integer-division truncation distortion). -/
theorem scale_order_exact (r f1 f2 : Nat) (hf : f1 ≤ f2) : r * f1 ≤ r * f2 :=
  Nat.mul_le_mul_left r hf

theorem scale_monotone_exact (r1 r2 f : Nat) (hr : r1 ≤ r2) : r1 * f ≤ r2 * f :=
  Nat.mul_le_mul_right f hr

/-! ## 6. OKLCH Achromatic (Zero-Chroma) Neutral Invariance ([DESIGN-CORE-OKLCH]) -/

structure OklabLinear where
  r : Int
  g : Int
  b : Int
  deriving DecidableEq, Repr

def oklabToLinearScaled (l a b : Int) : OklabLinear :=
  let l_ := l + 3963 * a + 2158 * b
  let m_ := l - 1056 * a - 639 * b
  let s_ := l - 895 * a - 12915 * b
  let l3 := l_ * l_ * l_
  let m3 := m_ * m_ * m_
  let s3 := s_ * s_ * s_
  { r := 40767 * l3 - 33077 * m3 + 2310 * s3
    g := -12684 * l3 + 26098 * m3 - 3414 * s3
    b := -42 * l3 - 7034 * m3 + 17076 * s3 }

theorem oklch_achromatic_is_grey (l : Int) :
    let out := oklabToLinearScaled l 0 0
    out.r = out.g ∧ out.g = out.b := by
  simp only [oklabToLinearScaled, Int.mul_zero, Int.add_zero, Int.sub_zero]
  omega

theorem oklch_achromatic_exact_cube (l : Int) :
    let out := oklabToLinearScaled l 0 0
    out.r = 10000 * (l * l * l) := by
  simp only [oklabToLinearScaled, Int.mul_zero, Int.add_zero, Int.sub_zero]
  omega

/-! ## 7. State Name Parsing & Unconditional Host-Table Equivalence [REVIEW-PROOFS-HOST-TABLE] -/

def parseStateName : String → Option StateFlag
  | "hover" => some .hover
  | "pressed" => some .pressed
  | "focus-visible" => some .focusVisible
  | "selected" => some .selected
  | "open" => some .open_
  | "invalid" => some .invalid
  | "disabled" => some .disabled
  | _ => none

/-- Matches `States::entered` in `src/osprey/packages/design/src/states.ospml`:
    setting `pressed` always implies `hover = true`. -/
def enableFlag (s : State) : StateFlag → State
  | .hover => { s with hover := true }
  | .pressed => { s with hover := true, pressed := true }
  | .focusVisible => { s with focusVisible := true }
  | .selected => { s with selected := true }
  | .open_ => { s with open_ := true }
  | .invalid => { s with invalid := true }
  | .disabled => { s with disabled := true }

def parseStateList : List String → Option State
  | [] => some {}
  | tok :: rest =>
    if tok = "" then parseStateList rest
    else
      match parseStateName tok, parseStateList rest with
      | some f, some s => some (enableFlag s f)
      | _, _ => none

theorem parseStateName_rejects_rest : parseStateName "rest" = none := rfl
theorem parseStateList_empty_is_rest : parseStateList [] = some {} := rfl
theorem parseStateList_blank_is_rest : parseStateList [""] = some {} := rfl

theorem parseStateList_rejects_rest (tail : List String) :
    parseStateList ("rest" :: tail) = none := by
  simp [parseStateList, parseStateName]

theorem enableFlag_comm (s : State) (f1 f2 : StateFlag) :
    enableFlag (enableFlag s f1) f2 = enableFlag (enableFlag s f2) f1 := by
  cases s; cases f1 <;> cases f2 <;> rfl

theorem enableFlag_idempotent (s : State) (f : StateFlag) :
    enableFlag (enableFlag s f) f = enableFlag s f := by
  cases s; cases f <;> rfl

theorem enableFlag_preserves_reach (s : State) (f : StateFlag)
    (hreach : s.pressed = true → s.hover = true) :
    (enableFlag s f).pressed = true → (enableFlag s f).hover = true := by
  cases f <;> simp [enableFlag] <;> intro hp <;> exact hreach hp

/-- [REVIEW-PROOFS-HOST-TABLE]: Every state returned by `parseStateList` (`States::named`)
    satisfies `pressed = true → hover = true`. -/
theorem parseStateList_pressed_implies_hover :
    ∀ (tokens : List String) (s : State),
      parseStateList tokens = some s → s.pressed = true → s.hover = true
  | [], s, h, hp => by
    simp [parseStateList] at h
    subst h
    cases hp
  | tok :: rest, s, h, hp => by
    unfold parseStateList at h
    by_cases htok : tok = ""
    · simp [htok] at h
      exact parseStateList_pressed_implies_hover rest s h hp
    · simp [htok] at h
      cases hname : parseStateName tok with
      | none => simp [hname] at h
      | some f =>
        cases hrest : parseStateList rest with
        | none => simp [hname, hrest] at h
        | some s0 =>
          simp [hname, hrest] at h
          subst h
          have ih := parseStateList_pressed_implies_hover rest s0 hrest
          exact enableFlag_preserves_reach s0 f ih hp

/-- [REVIEW-PROOFS-HOST-TABLE]: Unconditional host-table equivalence for every state parsed by
    `parseStateList` (`States::named`), with zero unproved reachability hypothesis. -/
theorem host_table_exact_for_parsed {scale : Nat}
    (base : StyleFields scale) (layers : Layers scale) (order : List StateFlag)
    (tokens : List String) (s : State)
    (hparsed : parseStateList tokens = some s) :
    pickHostStyle
      (resolveStateStyles base layers s.selected s.open_ s.invalid s.disabled order)
      s.hover s.pressed s.focusVisible
    = resolveOrder base layers s order :=
  host_table_exact_equivalence base layers s order
    (parseStateList_pressed_implies_hover tokens s hparsed)

theorem parseStateList_swap (a b : String) (tail : List String) :
    parseStateList (a :: b :: tail) = parseStateList (b :: a :: tail) := by
  by_cases ha : a = "" <;> by_cases hb : b = "" <;>
    simp only [parseStateList, ha, hb, ↓reduceIte]
  cases parseStateName a <;> cases parseStateName b <;> cases parseStateList tail <;>
    simp [enableFlag_comm]

/-! ## 8. Disabled-Inert Suppression & Cascade Priority Ordering -/

def quietState (inert : Bool) (s : State) : State :=
  if inert && s.disabled then
    { s with hover := false, pressed := false, focusVisible := false }
  else
    s

theorem quietState_clears_host_flags (s : State) (hdis : s.disabled = true) :
    let q := quietState true s
    q.hover = false ∧ q.pressed = false ∧ q.focusVisible = false := by
  simp [quietState, hdis]

theorem quietState_preserves_app_flags (inert : Bool) (s : State) :
    let q := quietState inert s
    q.selected = s.selected ∧ q.open_ = s.open_ ∧ q.invalid = s.invalid ∧ q.disabled = s.disabled := by
  unfold quietState
  split <;> simp

theorem quietState_idempotent (inert : Bool) (s : State) :
    quietState inert (quietState inert s) = quietState inert s := by
  cases s with
  | mk h p f sel op inv dis =>
    cases inert <;> cases dis <;> rfl

inductive RuleTier where
  | normal
  | important
  | timing
  deriving DecidableEq, Repr

def tierWeight : RuleTier → Nat
  | .normal => 0
  | .important => 65536
  | .timing => 131072

theorem cascade_tier_strict_order (baseOrder : Nat) (hbound : baseOrder < 65536) :
    baseOrder + tierWeight .normal < tierWeight .important ∧
    baseOrder + tierWeight .important < tierWeight .timing := by
  simp only [tierWeight]
  omega

/-! ## 9. Edit-List Composition Laws (`Styles::styled`) -/

def applyEdits {scale : Nat} (base : StyleFields scale) (edits : List (StylePatch scale)) :
    StyleFields scale :=
  edits.foldl applyPatch base

theorem applyEdits_nil {scale : Nat} (base : StyleFields scale) :
    applyEdits base [] = base := rfl

theorem applyEdits_append {scale : Nat} (base : StyleFields scale)
    (xs ys : List (StylePatch scale)) :
    applyEdits base (xs ++ ys) = applyEdits (applyEdits base xs) ys := by
  simp [applyEdits, List.foldl_append]

end DesignProofs
