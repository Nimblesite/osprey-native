import Tiling

/-! # Formal proofs for gallery canvas tiling [SHADCN-GALLERY-PAGE] [REVIEW-PROOFS-MODEL]

Every shipped definition in `../src/Tiling.lean` (`gallery::Tiling`, compiled by `osprey math`)
is proved directly over exact IEEE-754 doubles (including `NaN`, signed zeros and infinities),
and the exact whole-number tiling model proves page coverage, control uniqueness, shape crossing,
viewport culling and trailing-canvas height guarantees.

No `sorry`, no `axiom`, no `native_decide`.
-/

namespace TilingProofs
open gallery.Tiling Float.Model

/-! ## Exact IEEE-754 float order helpers -/

private def order (a b : Float) : Option Ordering := a.toModel.unpack.compare b.toModel.unpack

private theorem lt_iff {a b : Float} : a < b ↔ order a b = some .lt :=
  decide_eq_true_iff.trans beq_iff_eq

private theorem le_iff {a b : Float} : a ≤ b ↔ (order a b).any (·.isLE) = true :=
  decide_eq_true_iff

private def lex (e1 e2 : Int) (m1 m2 : Nat) : Ordering := (compare e1 e2).then (compare m1 m2)

private theorem lex_swap (e1 e2 : Int) (m1 m2 : Nat) : (lex e1 e2 m1 m2).swap = lex e2 e1 m2 m1 := by
  unfold lex
  rw [Ordering.swap_then, Int.compare_swap, Nat.compare_swap]

private theorem lex_le_iff {e1 e2 : Int} {m1 m2 : Nat} :
    (lex e1 e2 m1 m2).isLE = true ↔ e1 < e2 ∨ (e1 = e2 ∧ m1 ≤ m2) := by
  unfold lex
  cases ce : compare e1 e2 <;> cases cm : compare m1 m2 <;>
    simp [Ordering.isLE]
  all_goals
    try (have := Int.compare_eq_lt.mp ce; omega)
    try (have := Int.compare_eq_eq.mp ce; have := Nat.compare_eq_lt.mp cm; omega)
    try (have := Int.compare_eq_eq.mp ce; have := Nat.compare_eq_eq.mp cm; omega)
    try (have := Int.compare_eq_eq.mp ce; have := Nat.compare_eq_gt.mp cm; omega)
    try (have := Int.compare_eq_gt.mp ce; omega)

private theorem lex_lt_iff {e1 e2 : Int} {m1 m2 : Nat} :
    lex e1 e2 m1 m2 = .lt ↔ e1 < e2 ∨ (e1 = e2 ∧ m1 < m2) := by
  unfold lex
  cases ce : compare e1 e2 <;> cases cm : compare m1 m2 <;> simp
  all_goals
    try (have := Int.compare_eq_lt.mp ce; omega)
    try (have := Int.compare_eq_eq.mp ce; have := Nat.compare_eq_lt.mp cm; omega)
    try (have := Int.compare_eq_eq.mp ce; have := Nat.compare_eq_eq.mp cm; omega)
    try (have := Int.compare_eq_eq.mp ce; have := Nat.compare_eq_gt.mp cm; omega)
    try (have := Int.compare_eq_gt.mp ce; omega)

private theorem lex_le_lt {e1 e2 e3 : Int} {m1 m2 m3 : Nat}
    (h1 : (lex e1 e2 m1 m2).isLE = true) (h2 : lex e2 e3 m2 m3 = .lt) :
    lex e1 e3 m1 m3 = .lt := by
  rw [lex_le_iff] at h1
  rw [lex_lt_iff] at h2 ⊢
  omega

private theorem lex_lt_le {e1 e2 e3 : Int} {m1 m2 m3 : Nat}
    (h1 : lex e1 e2 m1 m2 = .lt) (h2 : (lex e2 e3 m2 m3).isLE = true) :
    lex e1 e3 m1 m3 = .lt := by
  rw [lex_lt_iff] at h1 ⊢
  rw [lex_le_iff] at h2
  omega

private theorem lt_of_le_of_lt_float {a b c : Float} (hab : a ≤ b) (hbc : b < c) : a < c := by
  rw [le_iff] at hab
  rw [lt_iff] at hbc ⊢
  unfold order at hab hbc ⊢
  revert hab hbc
  rcases a.toModel.unpack with sa | _ | sa | ⟨sa, ma, ea, _⟩ <;>
    rcases b.toModel.unpack with sb | _ | sb | ⟨sb, mb, eb, _⟩ <;>
    rcases c.toModel.unpack with sc | _ | sc | ⟨sc, mc, ec, _⟩ <;>
    (try cases sa) <;> (try cases sb) <;> (try cases sc) <;>
    simp only [UnpackedFloat.compare, Option.any_some, Option.any_none, Option.some.injEq] <;>
    intro h1 h2 <;>
    first
    | trivial
    | exact absurd h1 (by decide)
    | exact absurd h2 (by decide)
    | (change (lex ea eb ma mb).swap.isLE = true at h1
       change (lex eb ec mb mc).swap = .lt at h2
       change (lex ea ec ma mc).swap = .lt
       rw [lex_swap] at h1 h2 ⊢
       exact lex_lt_le h2 h1)
    | exact lex_le_lt h1 h2

private theorem lt_of_lt_of_le_float {a b c : Float} (hab : a < b) (hbc : b ≤ c) : a < c := by
  rw [lt_iff] at hab ⊢
  rw [le_iff] at hbc
  unfold order at hab hbc ⊢
  revert hab hbc
  rcases a.toModel.unpack with sa | _ | sa | ⟨sa, ma, ea, _⟩ <;>
    rcases b.toModel.unpack with sb | _ | sb | ⟨sb, mb, eb, _⟩ <;>
    rcases c.toModel.unpack with sc | _ | sc | ⟨sc, mc, ec, _⟩ <;>
    (try cases sa) <;> (try cases sb) <;> (try cases sc) <;>
    simp only [UnpackedFloat.compare, Option.any_some, Option.any_none, Option.some.injEq] <;>
    intro h1 h2 <;>
    first
    | trivial
    | exact absurd h1 (by decide)
    | exact absurd h2 (by decide)
    | (change (lex ea eb ma mb).swap = .lt at h1
       change (lex eb ec mb mc).swap.isLE = true at h2
       change (lex ea ec ma mc).swap = .lt
       rw [lex_swap] at h1 h2 ⊢
       exact lex_le_lt h2 h1)
    | exact lex_lt_le h1 h2

/-! ## Shipped IEEE-754 theorems (directly naming all 8 definitions in `gallery.Tiling`) -/

/-- The shipped canvas limit is 1000 points and strictly positive. -/
theorem shipped_limit_pos : limit = 1000.0 ∧ 0.0 < limit := by decide +kernel

/-- Canvas 0 starts at 0 and canvas 1 starts at `limit`. -/
theorem shipped_top_base : top 0.0 = 0.0 ∧ top 1.0 = limit := by decide +kernel

/-- Every page needs at least one canvas, even for non-positive or `NaN` heights. -/
theorem shipped_count_ge_one (pageTall : Float) : 1.0 ≤ count pageTall := by
  unfold count
  dsimp only
  split
  · rename_i h; exact h
  · decide +kernel

/-- No shipped canvas is ever taller than `limit`, for any `pageTall` and `tile` (including `NaN`). -/
theorem shipped_height_le_limit (pageTall tile : Float) : height pageTall tile ≤ limit := by
  unfold height
  dsimp only
  split
  · rename_i h; exact h
  · decide +kernel

/-- A point held by canvas `tile` lies inside `[top tile, top tile + limit)`. -/
theorem shipped_holds_bounds {y tile : Float} (h : holds y tile = true) :
    top tile ≤ y ∧ y < top tile + limit := by
  unfold holds at h
  obtain ⟨h1, h2⟩ := Bool.and_eq_true _ _ |>.mp h
  exact ⟨decide_eq_true_eq.mp h1, decide_eq_true_eq.mp h2⟩

/-- Widening a crossing span preserves crossing over exact IEEE-754 doubles. -/
theorem shipped_crosses_widen {a b a' b' tile : Float}
    (hc : crosses a b tile = true) (ha : a' ≤ a) (hb : b ≤ b') :
    crosses a' b' tile = true := by
  unfold crosses at hc ⊢
  obtain ⟨h1, h2⟩ := Bool.and_eq_true _ _ |>.mp hc
  have h1' : top tile < b := decide_eq_true_eq.mp h1
  have h2' : a < top tile + limit := decide_eq_true_eq.mp h2
  exact Bool.and_eq_true _ _ |>.mpr
    ⟨decide_eq_true (lt_of_lt_of_le_float h1' hb),
     decide_eq_true (lt_of_le_of_lt_float ha h2')⟩

/-- Any canvas holding a point `y` inside `[screenTop, screenBottom)` is kept near the screen. -/
theorem shipped_near_of_point {screenTop screenBottom tileTop tileTall y : Float}
    (hs1 : screenTop ≤ y) (hs2 : y < screenBottom)
    (ht1 : tileTop ≤ y) (ht2 : y < tileTop + tileTall) :
    near screenTop screenBottom tileTop tileTall = true := by
  unfold near
  exact Bool.and_eq_true _ _ |>.mpr
    ⟨decide_eq_true (lt_of_le_of_lt_float ht1 hs2),
     decide_eq_true (lt_of_le_of_lt_float hs1 ht2)⟩

/-- When a page does not trigger trailing-canvas padding, `tall` is at least 1200 points. -/
theorem shipped_tall_ge_1200_unpadded {bottom : Float}
    (h : ¬ ((bottom + 64.0) - top (count (bottom + 64.0) - 1.0) < 320.0 ∧ count (bottom + 64.0) > 1.0)) :
    1200.0 ≤ tall bottom := by
  unfold tall
  dsimp only
  have hcond : ((bottom + 64.0 - top (count (bottom + 64.0) - 1.0) < 320.0) &&
      (count (bottom + 64.0) > 1.0)) = false := by
    cases hb : ((bottom + 64.0 - top (count (bottom + 64.0) - 1.0) < 320.0) &&
        (count (bottom + 64.0) > 1.0))
    · rfl
    · exfalso
      obtain ⟨h1, h2⟩ := Bool.and_eq_true _ _ |>.mp hb
      exact h ⟨decide_eq_true_eq.mp h1, decide_eq_true_eq.mp h2⟩
  rw [hcond]
  simp only [Bool.false_eq_true, ↓reduceIte]
  split
  · rename_i hge; exact hge
  · decide +kernel

/-! ## Exact whole-number tiling model and invariants -/

/-- Canvas limit in whole points, matching `limit = 1000.0`. -/
def limitN : Nat := 1000

/-- Start of canvas `tile` in whole points. -/
def topN (tile : Nat) : Nat := 1000 * tile

/-- Ceiling division by 1000 for whole numbers. -/
def ceilDivN (a : Nat) : Nat := (a + 999) / 1000

/-- Canvas count for a page `pageTall` whole points long (never fewer than 1). -/
def countN (pageTall : Nat) : Nat := max 1 (ceilDivN pageTall)

/-- Height of canvas `tile` on a page `pageTall` whole points long. -/
def heightN (pageTall tile : Nat) : Nat := min 1000 (pageTall - topN tile)

/-- Whether point `y` lies on canvas `tile`. -/
def holdsN (y tile : Nat) : Prop := topN tile ≤ y ∧ y < topN tile + 1000

/-- Whether span `[reachTop, reachBottom)` crosses canvas `tile`. -/
def crossesN (reachTop reachBottom tile : Nat) : Prop :=
  reachBottom > topN tile ∧ reachTop < topN tile + 1000

/-- Whether canvas `[tileTop, tileTop + tileTall)` overlaps `[screenTop, screenBottom)`. -/
def nearN (screenTop screenBottom tileTop tileTall : Nat) : Prop :=
  tileTop < screenBottom ∧ tileTop + tileTall > screenTop

/-- Page height in whole points matching `gallery.Tiling.tall`. -/
def tallN (bottom : Nat) : Nat :=
  let page := bottom + 64
  let pages := countN page
  let over := page - topN (pages - 1)
  if over < 320 ∧ pages > 1 then page + (320 - over) else max page 1200

theorem topN_zero : topN 0 = 0 := by decide

theorem topN_succ (tile : Nat) : topN (tile + 1) = topN tile + limitN := by
  unfold topN limitN; omega

theorem countN_pos (pageTall : Nat) : 0 < countN pageTall := by
  unfold countN; omega

theorem countN_covers (pageTall : Nat) : pageTall ≤ countN pageTall * limitN := by
  unfold countN ceilDivN limitN; omega

theorem countN_least {pageTall : Nat} (h : 0 < pageTall) :
    (countN pageTall - 1) * limitN < pageTall := by
  unfold countN ceilDivN limitN; omega

theorem heightN_le_limit (pageTall tile : Nat) : heightN pageTall tile ≤ limitN := by
  unfold heightN limitN; omega

theorem heightN_meets_next {pageTall tile : Nat} (h : tile + 1 < countN pageTall) :
    topN tile + heightN pageTall tile = topN (tile + 1) := by
  unfold heightN topN countN ceilDivN at *; omega

theorem heightN_last {pageTall : Nat} (h : 0 < pageTall) :
    0 < heightN pageTall (countN pageTall - 1) ∧
    topN (countN pageTall - 1) + heightN pageTall (countN pageTall - 1) = pageTall := by
  unfold heightN topN countN ceilDivN; omega

/-- The canvases cover `[0, pageTall)` with no gap and no overlap. -/
theorem cover_no_gap_no_overlap {pageTall : Nat} (h : 0 < pageTall) :
    topN 0 = 0 ∧
    (∀ tile, tile + 1 < countN pageTall → topN tile + heightN pageTall tile = topN (tile + 1)) ∧
    topN (countN pageTall - 1) + heightN pageTall (countN pageTall - 1) = pageTall :=
  ⟨topN_zero, fun _ ht => heightN_meets_next ht, (heightN_last h).2⟩

/-- Earlier canvases end before or where later canvases begin: zero overlap. -/
theorem no_overlap {pageTall i j : Nat} (order : i < j) :
    topN i + heightN pageTall i ≤ topN j := by
  unfold heightN topN; omega

/-- Every point `y` lies on `y / 1000` and on no other canvas. -/
theorem holdsN_unique {y tile : Nat} (h : holdsN y tile) : tile = y / limitN := by
  unfold holdsN topN at h
  unfold limitN
  omega

/-- Two canvases holding the same point are the same canvas: every control is named once. -/
theorem holdsN_injective {y i j : Nat} (hi : holdsN y i) (hj : holdsN y j) : i = j := by
  rw [holdsN_unique hi, holdsN_unique hj]

/-- Every point of a page lies on exactly one of its canvases. -/
theorem covered_once {pageTall y : Nat} (h : y < pageTall) :
    ∃ tile, tile < countN pageTall ∧ holdsN y tile ∧
      ∀ other, other < countN pageTall → holdsN y other → other = tile := by
  refine ⟨y / limitN, ?_, ?_, ?_⟩
  · unfold countN ceilDivN limitN; omega
  · unfold holdsN topN limitN; omega
  · intro other _ hholds; exact holdsN_unique hholds

/-- A non-empty shape crosses a canvas iff at least one of its points lies on that canvas. -/
theorem crossesN_iff_exists {reachTop reachBottom tile : Nat} (hspan : reachTop < reachBottom) :
    crossesN reachTop reachBottom tile ↔
      ∃ y, reachTop ≤ y ∧ y < reachBottom ∧ holdsN y tile := by
  constructor
  · intro h
    unfold crossesN topN at h
    refine ⟨max reachTop (topN tile), Nat.le_max_left _ _, ?_, ?_⟩
    · unfold topN; omega
    · unfold holdsN topN; omega
  · intro ⟨y, h1, h2, h3⟩
    unfold holdsN topN at h3
    unfold crossesN topN
    omega

/-- Viewport culling keeps every canvas containing any visible screen point. -/
theorem nearN_of_holdsN {screenTop screenBottom y tile : Nat}
    (hs1 : screenTop ≤ y) (hs2 : y < screenBottom) (h : holdsN y tile) :
    nearN screenTop screenBottom (topN tile) limitN := by
  unfold holdsN at h
  unfold nearN limitN
  omega

/-- A canvas is near `[screenTop, screenBottom)` iff its index lies in `[screenTop/1000, (screenBottom-1)/1000]`. -/
theorem nearN_iff_range {screenTop screenBottom tile : Nat} (h : screenTop < screenBottom) :
    nearN screenTop screenBottom (topN tile) limitN ↔
      screenTop / limitN ≤ tile ∧ tile ≤ (screenBottom - 1) / limitN := by
  unfold nearN topN limitN; omega

/-- Every tiled page is at least 1200 points tall. -/
theorem tallN_ge_1200 (bottom : Nat) : 1200 ≤ tallN bottom := by
  unfold tallN topN countN ceilDivN; dsimp only; split <;> omega

/-- Every multi-canvas page's trailing canvas is at least 320 points tall. -/
theorem tallN_last_canvas_ge_320 {bottom : Nat} (h : bottom + 64 > 1000) :
    320 ≤ heightN (tallN bottom) (countN (tallN bottom) - 1) := by
  unfold tallN heightN topN countN ceilDivN
  dsimp only
  split <;> omega

/-- Every tiled page's trailing canvas is at least 200 points tall (even short 1200 pt pages). -/
theorem tallN_last_canvas_ge_200 (bottom : Nat) :
    200 ≤ heightN (tallN bottom) (countN (tallN bottom) - 1) := by
  unfold tallN heightN topN countN ceilDivN
  dsimp only
  split <;> omega

end TilingProofs
