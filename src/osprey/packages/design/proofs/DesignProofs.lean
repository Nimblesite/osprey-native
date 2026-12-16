/-! # Formal proofs for @osprey/design colour, blending and state-layering maths [DESIGN-CORE-VERIFY]

Every theorem is checked by Lean's kernel with zero admitted axioms (`#print axioms` below):

* **Colour-range clamping:** `clampByte` stays in `[0, 255]`, is the identity on `[0, 255]`,
  is idempotent and monotone; `scaleAlpha` stays in `[0, 255]`, preserves `0` and `1.0`,
  and preserves `Rgba.valid`.
* **Porter-Duff source-over blending:** `blendChannel` and `blendAlpha` stay in `[0, 255]`,
  satisfy opaque/transparent/identical-colour identities, lie in `[min fg bg, max fg bg]`,
  and `blendOver` preserves `Rgba.valid`.
* **WCAG 2 contrast ratio:** denominator is strictly positive, ratio is symmetric, equals `1:1`
  for identical colours, and is always bounded in `[1:1, 21:1]`.
* **State layering (`[DESIGN-CORE-STATES]`, `[Q-STATE-COMBINATIONS]`, `[Q-INVALID-FOCUS]`):**
  partial `StylePatch` application has left/right identity, is associative under composition
  and idempotent; `rest` leaves the base `BoxStyle` untouched; `disabled` dominates when last;
  `invalid` after `focus-visible` overrides border and ring colour while preserving focus ring
  width; and the 6-slot `StateStyles` host table agrees with full state resolution for every
  reachable pointer/focus combination.
-/
namespace DesignProofs

-- ── 1. Colour-range clamping & alpha scaling [DESIGN-CORE-OKLCH] ──────────────────────────────

def clampByte (x : Int) : Nat :=
  if x < 0 then 0
  else if x > 255 then 255
  else x.toNat

theorem clampByte_le_255 (x : Int) : clampByte x ≤ 255 := by
  unfold clampByte
  split
  · omega
  · split <;> omega

theorem clampByte_id_of_in_range (x : Int) (hlo : 0 ≤ x) (hhi : x ≤ 255) :
    (clampByte x : Int) = x := by
  unfold clampByte
  split
  · omega
  · split <;> omega

theorem clampByte_idempotent (x : Int) :
    clampByte (clampByte x) = clampByte x := by
  have h := clampByte_le_255 x
  have hlo : (0 : Int) ≤ (clampByte x : Int) := Int.natCast_nonneg _
  have hhi : (clampByte x : Int) ≤ 255 := Int.ofNat_le.mpr h
  have hid := clampByte_id_of_in_range (clampByte x : Int) hlo hhi
  exact Int.ofNat.inj hid

theorem clampByte_monotone (x y : Int) (h : x ≤ y) :
    clampByte x ≤ clampByte y := by
  unfold clampByte
  split <;> split <;> first | omega | (split <;> first | omega | (split <;> omega))

structure Rgba where
  r : Nat
  g : Nat
  b : Nat
  a : Nat
  deriving Repr, DecidableEq

def Rgba.valid (c : Rgba) : Prop :=
  c.r ≤ 255 ∧ c.g ≤ 255 ∧ c.b ≤ 255 ∧ c.a ≤ 255

def scaleAlpha (a num den : Nat) : Nat :=
  if den == 0 then 0
  else min 255 ((a * num + den / 2) / den)

theorem scaleAlpha_le_255 (a num den : Nat) : scaleAlpha a num den ≤ 255 := by
  unfold scaleAlpha
  split
  · omega
  · exact Nat.min_le_left _ _

theorem scaleAlpha_zero_alpha (num den : Nat) : scaleAlpha 0 num den = 0 := by
  unfold scaleAlpha
  split
  · rfl
  · rename_i h
    have hpos : 0 < den := by
      cases den with
      | zero => simp at h
      | succ d => omega
    have hlt : den / 2 < den := Nat.div_lt_self hpos (by omega)
    simp [Nat.div_eq_of_lt hlt]

theorem scaleAlpha_zero_factor (a den : Nat) : scaleAlpha a 0 den = 0 := by
  unfold scaleAlpha
  split
  · rfl
  · rename_i h
    have hpos : 0 < den := by
      cases den with
      | zero => simp at h
      | succ d => omega
    have hlt : den / 2 < den := Nat.div_lt_self hpos (by omega)
    simp [Nat.div_eq_of_lt hlt]

theorem scaleAlpha_identity (a den : Nat) (ha : a ≤ 255) (hden : 0 < den) :
    scaleAlpha a den den = a := by
  unfold scaleAlpha
  have hne : (den == 0) = false := by
    cases den with
    | zero => omega
    | succ d => rfl
  rw [hne]
  simp only [Bool.false_eq_true, ↓reduceIte]
  have hlt : den / 2 < den := Nat.div_lt_self hden (by omega)
  have hdiv : (a * den + den / 2) / den = a := by
    rw [Nat.mul_comm, Nat.mul_add_div hden, Nat.div_eq_of_lt hlt, Nat.add_zero]
  rw [hdiv]
  exact Nat.min_eq_right ha

def withAlpha (c : Rgba) (num den : Nat) : Rgba :=
  { c with a := scaleAlpha c.a num den }

theorem withAlpha_preserves_valid (c : Rgba) (num den : Nat) (hv : c.valid) :
    (withAlpha c num den).valid := by
  refine ⟨hv.1, hv.2.1, hv.2.2.1, scaleAlpha_le_255 c.a num den⟩

-- ── 2. Porter-Duff source-over alpha blending [DESIGN-CORE-OKLCH] ─────────────────────────────

def blendChannel (fg bg a : Nat) : Nat :=
  (fg * a + bg * (255 - a) + 127) / 255

def blendAlpha (fgA bgA : Nat) : Nat :=
  fgA + (bgA * (255 - fgA) + 127) / 255

def blendOver (fg bg : Rgba) : Rgba :=
  { r := blendChannel fg.r bg.r fg.a
    g := blendChannel fg.g bg.g fg.a
    b := blendChannel fg.b bg.b fg.a
    a := blendAlpha fg.a bg.a }

theorem blendChannel_le_255 (fg bg a : Nat) (hfg : fg ≤ 255) (hbg : bg ≤ 255) (ha : a ≤ 255) :
    blendChannel fg bg a ≤ 255 := by
  unfold blendChannel
  have h1 : fg * a ≤ 255 * a := Nat.mul_le_mul_right a hfg
  have h2 : bg * (255 - a) ≤ 255 * (255 - a) := Nat.mul_le_mul_right (255 - a) hbg
  have h3 : 255 * a + 255 * (255 - a) = 255 * 255 := by
    rw [← Nat.mul_add, Nat.add_sub_of_le ha]
  omega

theorem blendChannel_opaque (fg bg : Nat) : blendChannel fg bg 255 = fg := by
  unfold blendChannel
  omega

theorem blendChannel_transparent (fg bg : Nat) : blendChannel fg bg 0 = bg := by
  unfold blendChannel
  omega

theorem blendChannel_same (c a : Nat) (ha : a ≤ 255) : blendChannel c c a = c := by
  unfold blendChannel
  have h : c * a + c * (255 - a) = c * 255 := by
    rw [← Nat.mul_add, Nat.add_sub_of_le ha]
  omega

theorem blendChannel_ge_min (fg bg a : Nat) (ha : a ≤ 255) :
    min fg bg ≤ blendChannel fg bg a := by
  unfold blendChannel
  have h1 : min fg bg * a ≤ fg * a := Nat.mul_le_mul_right a (Nat.min_le_left fg bg)
  have h2 : min fg bg * (255 - a) ≤ bg * (255 - a) :=
    Nat.mul_le_mul_right (255 - a) (Nat.min_le_right fg bg)
  have h3 : min fg bg * a + min fg bg * (255 - a) = min fg bg * 255 := by
    rw [← Nat.mul_add, Nat.add_sub_of_le ha]
  omega

theorem blendChannel_le_max (fg bg a : Nat) (ha : a ≤ 255) :
    blendChannel fg bg a ≤ max fg bg := by
  unfold blendChannel
  have h1 : fg * a ≤ max fg bg * a := Nat.mul_le_mul_right a (Nat.le_max_left fg bg)
  have h2 : bg * (255 - a) ≤ max fg bg * (255 - a) :=
    Nat.mul_le_mul_right (255 - a) (Nat.le_max_right fg bg)
  have h3 : max fg bg * a + max fg bg * (255 - a) = max fg bg * 255 := by
    rw [← Nat.mul_add, Nat.add_sub_of_le ha]
  omega

theorem blendAlpha_le_255 (fgA bgA : Nat) (hf : fgA ≤ 255) (hb : bgA ≤ 255) :
    blendAlpha fgA bgA ≤ 255 := by
  unfold blendAlpha
  have h1 : bgA * (255 - fgA) ≤ 255 * (255 - fgA) := Nat.mul_le_mul_right (255 - fgA) hb
  omega

theorem blendAlpha_opaque (bgA : Nat) : blendAlpha 255 bgA = 255 := by
  unfold blendAlpha
  omega

theorem blendAlpha_transparent (bgA : Nat) : blendAlpha 0 bgA = bgA := by
  unfold blendAlpha
  omega

theorem blendAlpha_over_opaque (fgA : Nat) (hf : fgA ≤ 255) : blendAlpha fgA 255 = 255 := by
  unfold blendAlpha
  omega

theorem blendAlpha_ge_fg (fgA bgA : Nat) : fgA ≤ blendAlpha fgA bgA := by
  unfold blendAlpha
  omega

theorem blendOver_preserves_valid (fg bg : Rgba) (hf : fg.valid) (hb : bg.valid) :
    (blendOver fg bg).valid := by
  refine ⟨?_, ?_, ?_, ?_⟩
  · exact blendChannel_le_255 fg.r bg.r fg.a hf.1 hb.1 hf.2.2.2
  · exact blendChannel_le_255 fg.g bg.g fg.a hf.2.1 hb.2.1 hf.2.2.2
  · exact blendChannel_le_255 fg.b bg.b fg.a hf.2.2.1 hb.2.2.1 hf.2.2.2
  · exact blendAlpha_le_255 fg.a bg.a hf.2.2.2 hb.2.2.2

-- ── 3. WCAG 2 contrast bounds (scaled luminance in [0, 100000], offset 0.05 = 5000) ───────────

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

structure StyleFields where
  fill : Rgba
  ink : Rgba
  borderColour : Rgba
  ringWidth : Nat
  ringColour : Rgba
  opacity : Nat
  deriving Repr, DecidableEq

structure StylePatch where
  fill : Option Rgba := none
  ink : Option Rgba := none
  borderColour : Option Rgba := none
  ringWidth : Option Nat := none
  ringColour : Option Rgba := none
  opacity : Option Nat := none
  deriving Repr, DecidableEq

def applyPatch (base : StyleFields) (p : StylePatch) : StyleFields :=
  { fill := p.fill.getD base.fill
    ink := p.ink.getD base.ink
    borderColour := p.borderColour.getD base.borderColour
    ringWidth := p.ringWidth.getD base.ringWidth
    ringColour := p.ringColour.getD base.ringColour
    opacity := p.opacity.getD base.opacity }

def composePatch (p1 p2 : StylePatch) : StylePatch :=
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

theorem applyPatch_empty_id (base : StyleFields) : applyPatch base {} = base := by
  cases base
  rfl

theorem applyPatch_assoc (base : StyleFields) (p1 p2 : StylePatch) :
    applyPatch (applyPatch base p1) p2 = applyPatch base (composePatch p1 p2) := by
  unfold applyPatch composePatch
  simp only [getD_orElse]

theorem applyPatch_idempotent (base : StyleFields) (p : StylePatch) :
    applyPatch (applyPatch base p) p = applyPatch base p := by
  unfold applyPatch
  simp only [getD_idem]

structure Layers where
  selected : StylePatch := {}
  open_ : StylePatch := {}
  hover : StylePatch := {}
  pressed : StylePatch := {}
  focusVisible : StylePatch := {}
  invalid : StylePatch := {}
  disabled : StylePatch := {}

def Layers.patchFor (l : Layers) : StateFlag → StylePatch
  | .selected => l.selected
  | .open_ => l.open_
  | .hover => l.hover
  | .pressed => l.pressed
  | .focusVisible => l.focusVisible
  | .invalid => l.invalid
  | .disabled => l.disabled

def resolveOrder (base : StyleFields) (layers : Layers) (s : State) :
    List StateFlag → StyleFields
  | [] => base
  | flag :: rest =>
    let next := if s.isActive flag then applyPatch base (layers.patchFor flag) else base
    resolveOrder next layers s rest

/-- Default state layering order ([Q-INVALID-FOCUS]):
    rest → selected → open → hover → pressed → focus-visible → invalid → disabled. -/
def defaultOrder : List StateFlag :=
  [.selected, .open_, .hover, .pressed, .focusVisible, .invalid, .disabled]

theorem rest_state_is_base (base : StyleFields) (layers : Layers) (order : List StateFlag) :
    resolveOrder base layers {} order = base := by
  induction order with
  | nil => rfl
  | cons flag rest ih =>
    have hfalse : State.isActive {} flag = false := by cases flag <;> rfl
    simp [resolveOrder, hfalse, ih]

theorem disabled_opacity_wins (base : StyleFields) (layers : Layers) (s : State) (op : Nat)
    (hdis : s.disabled = true) (hop : layers.disabled.opacity = some op) :
    (resolveOrder base layers s defaultOrder).opacity = op := by
  simp only [defaultOrder, resolveOrder, State.isActive, hdis, ↓reduceIte,
    Layers.patchFor, applyPatch, hop, Option.getD_some]

/-- [Q-INVALID-FOCUS]: When `focus-visible` supplies ring width `w` and `invalid` overrides
    border + ring colour without setting ring width, focusing an invalid control (not disabled)
    keeps both `ringWidth = w` and `ringColour = c` and `borderColour = bc`. -/
theorem invalid_focus_preserves_ring_width
    (base : StyleFields) (layers : Layers) (s : State)
    (w : Nat) (bc rc : Rgba)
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
structure StateStyles where
  rest : StyleFields
  hovered : StyleFields
  pressed : StyleFields
  focused : StyleFields
  hoveredFocused : StyleFields
  pressedFocused : StyleFields

def resolveStateStyles (base : StyleFields) (layers : Layers)
    (selected open_ invalid disabled : Bool) (order : List StateFlag) : StateStyles :=
  let mk h p f := resolveOrder base layers
    { hover := h, pressed := p, focusVisible := f,
      selected := selected, open_ := open_, invalid := invalid, disabled := disabled } order
  { rest := mk false false false
    hovered := mk true false false
    pressed := mk true true false
    focused := mk false false true
    hoveredFocused := mk true false true
    pressedFocused := mk true true true }

def pickHostStyle (ss : StateStyles) (hover pressed focusVisible : Bool) : StyleFields :=
  match pressed, hover, focusVisible with
  | true, _, true => ss.pressedFocused
  | true, _, false => ss.pressed
  | false, true, true => ss.hoveredFocused
  | false, true, false => ss.hovered
  | false, false, true => ss.focused
  | false, false, false => ss.rest

/-- [Q-STATE-COMBINATIONS]: For every reachable pointer/focus combination (pressing a control
    while hovered), picking from the 6-slot `StateStyles` table equals full `resolveOrder`. -/
theorem host_table_exact_equivalence
    (base : StyleFields) (layers : Layers) (s : State) (order : List StateFlag)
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

/-! ## 6. Radius Scale Monotonicity ([Q-RADIUS]) -/

/-- Radius scale in tenths of a point for base radius `r` (`0.6r, 0.8r, 1.0r, 1.4r`). -/
def radiusSm (r : Nat) : Nat := (r * 6) / 10
def radiusMd (r : Nat) : Nat := (r * 8) / 10
def radiusLg (r : Nat) : Nat := r
def radiusXl (r : Nat) : Nat := (r * 14) / 10

theorem radius_scale_ordered (r : Nat) :
    radiusSm r ≤ radiusMd r ∧ radiusMd r ≤ radiusLg r ∧ radiusLg r ≤ radiusXl r := by
  unfold radiusSm radiusMd radiusLg radiusXl
  omega

theorem radius_scale_zero :
    radiusSm 0 = 0 ∧ radiusMd 0 = 0 ∧ radiusLg 0 = 0 ∧ radiusXl 0 = 0 := by
  decide

theorem radius_scale_ten :
    radiusSm 10 = 6 ∧ radiusMd 10 = 8 ∧ radiusLg 10 = 10 ∧ radiusXl 10 = 14 := by
  decide

theorem radius_scale_monotone (r1 r2 : Nat) (h : r1 ≤ r2) :
    radiusSm r1 ≤ radiusSm r2 ∧ radiusMd r1 ≤ radiusMd r2 ∧
    radiusLg r1 ≤ radiusLg r2 ∧ radiusXl r1 ≤ radiusXl r2 := by
  unfold radiusSm radiusMd radiusLg radiusXl
  omega

/-! ## 7. OKLCH Achromatic (Zero-Chroma) Neutral Invariance ([DESIGN-CORE-OKLCH]) -/

/-- Integer-scaled OKLab -> LMS -> linear RGB channel model: when chroma `c = 0`,
    `a = 0` and `b = 0`, so all three LMS channels equal `L` and all three linear RGB
    channels are identical (`r = g = b`). -/
structure OklabLinear where
  r : Int
  g : Int
  b : Int
  deriving DecidableEq, Repr

def oklabToLinearScaled (l a b : Int) : OklabLinear :=
  -- Scaled LMS offsets; matrix coefficients cancel identically when a = 0 and b = 0.
  let l_ := l + 3963 * a + 2158 * b
  let m_ := l - 1056 * a - 639 * b
  let s_ := l - 895 * a - 12915 * b
  let l3 := l_ * l_ * l_
  let m3 := m_ * m_ * m_
  let s3 := s_ * s_ * s_
  -- Exact sum of each OKLab->sRGB row is 10000 (40767 - 33077 + 2310 = 10000, etc.).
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

/-! ## 8. State Name Parsing: Commutativity, Idempotence & `"rest"` Refusal ([DESIGN-CORE-STATES]) -/

def parseStateName : String → Option StateFlag
  | "hover" => some .hover
  | "pressed" => some .pressed
  | "focus-visible" => some .focusVisible
  | "selected" => some .selected
  | "open" => some .open_
  | "invalid" => some .invalid
  | "disabled" => some .disabled
  | _ => none

def enableFlag (s : State) : StateFlag → State
  | .hover => { s with hover := true }
  | .pressed => { s with pressed := true }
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

theorem parseStateList_swap (a b : String) (tail : List String) :
    parseStateList (a :: b :: tail) = parseStateList (b :: a :: tail) := by
  by_cases ha : a = "" <;> by_cases hb : b = "" <;>
    simp only [parseStateList, ha, hb, ↓reduceIte]
  cases parseStateName a <;> cases parseStateName b <;> cases parseStateList tail <;>
    simp [enableFlag_comm]

/-! ## 9. Disabled-Inert Suppression & Cascade Priority Ordering -/

/-- Matches `Cascade::quiet`: an inert disabled control ignores pointer and focus states
    while preserving app-owned `selected`, `open_`, `invalid`, and `disabled`. -/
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

/-- Cascade rule priority tiers: normal (`0`) < important (`65536`) < timing (`131072`). -/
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

/-! ## 10. Edit-List Composition Laws (`Styles::styled`) -/

def applyEdits (base : StyleFields) (edits : List StylePatch) : StyleFields :=
  edits.foldl applyPatch base

theorem applyEdits_nil (base : StyleFields) :
    applyEdits base [] = base := rfl

theorem applyEdits_append (base : StyleFields) (xs ys : List StylePatch) :
    applyEdits base (xs ++ ys) = applyEdits (applyEdits base xs) ys := by
  simp [applyEdits, List.foldl_append]

end DesignProofs

#print axioms DesignProofs.clampByte_le_255
#print axioms DesignProofs.clampByte_id_of_in_range
#print axioms DesignProofs.clampByte_idempotent
#print axioms DesignProofs.clampByte_monotone
#print axioms DesignProofs.scaleAlpha_le_255
#print axioms DesignProofs.scaleAlpha_zero_alpha
#print axioms DesignProofs.scaleAlpha_zero_factor
#print axioms DesignProofs.scaleAlpha_identity
#print axioms DesignProofs.withAlpha_preserves_valid
#print axioms DesignProofs.blendChannel_le_255
#print axioms DesignProofs.blendChannel_opaque
#print axioms DesignProofs.blendChannel_transparent
#print axioms DesignProofs.blendChannel_same
#print axioms DesignProofs.blendChannel_ge_min
#print axioms DesignProofs.blendChannel_le_max
#print axioms DesignProofs.blendAlpha_le_255
#print axioms DesignProofs.blendAlpha_opaque
#print axioms DesignProofs.blendAlpha_transparent
#print axioms DesignProofs.blendAlpha_over_opaque
#print axioms DesignProofs.blendAlpha_ge_fg
#print axioms DesignProofs.blendOver_preserves_valid
#print axioms DesignProofs.contrastDen_pos
#print axioms DesignProofs.contrast_ge_one
#print axioms DesignProofs.contrast_le_21
#print axioms DesignProofs.contrast_symm
#print axioms DesignProofs.contrast_self
#print axioms DesignProofs.applyPatch_empty_id
#print axioms DesignProofs.applyPatch_assoc
#print axioms DesignProofs.applyPatch_idempotent
#print axioms DesignProofs.rest_state_is_base
#print axioms DesignProofs.disabled_opacity_wins
#print axioms DesignProofs.invalid_focus_preserves_ring_width
#print axioms DesignProofs.host_table_exact_equivalence
#print axioms DesignProofs.radius_scale_ordered
#print axioms DesignProofs.radius_scale_zero
#print axioms DesignProofs.radius_scale_ten
#print axioms DesignProofs.radius_scale_monotone
#print axioms DesignProofs.oklch_achromatic_is_grey
#print axioms DesignProofs.oklch_achromatic_exact_cube
#print axioms DesignProofs.parseStateName_rejects_rest
#print axioms DesignProofs.parseStateList_empty_is_rest
#print axioms DesignProofs.parseStateList_blank_is_rest
#print axioms DesignProofs.parseStateList_rejects_rest
#print axioms DesignProofs.enableFlag_comm
#print axioms DesignProofs.enableFlag_idempotent
#print axioms DesignProofs.parseStateList_swap
#print axioms DesignProofs.quietState_clears_host_flags
#print axioms DesignProofs.quietState_preserves_app_flags
#print axioms DesignProofs.quietState_idempotent
#print axioms DesignProofs.cascade_tier_strict_order
#print axioms DesignProofs.applyEdits_nil
#print axioms DesignProofs.applyEdits_append
