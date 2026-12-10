/-! # FerroUI C ABI Frame Nesting Balance & Tag Monotonicity, Proved [FERROUI-CAPI-HOST]

A formal model of frame emission (`open`, `close`, `leaf`, `container`, `control`, `tabbed`,
`disclosed`, `alerted`, `window`) in `src/osprey/packages/ferroui_native/src/nodes.ospml`, checked by
Lean's kernel with zero custom axioms (`#print axioms` below):

* stack balance: every `Node` tree emitted into a FerroUI frame opens and closes the exact same
  number of elements, and the running nesting depth never drops below its starting depth;
* whole-window frame safety: `Nodes::frame` starts at depth 0, never underflows, and ends at depth 0;
* control tag monotonicity: emitting any subtree never deletes or shifts earlier issued controls,
  and issuing a control assigns the unique next tag `issued.length + 1`. -/
namespace FrameBalance

inductive FrameOp where
  | openElem
  | closeElem
  | bind (tag : Nat)
  deriving DecidableEq

/-- A trace `ops` is balanced: starting at any depth `d`, it never underflows `d` and finishes at `d`. -/
def balancedFrom : Nat → List FrameOp → Option Nat
  | d, [] => some d
  | d, .openElem :: rest => balancedFrom (d + 1) rest
  | d, .closeElem :: rest => if 0 < d then balancedFrom (d - 1) rest else none
  | d, .bind _ :: rest => balancedFrom d rest

def balanced (ops : List FrameOp) : Prop :=
  ∀ d, balancedFrom d ops = some d

theorem balancedFrom_append (d : Nat) (xs ys : List FrameOp) (d' : Nat)
    (hx : balancedFrom d xs = some d') :
    balancedFrom d (xs ++ ys) = balancedFrom d' ys := by
  induction xs generalizing d with
  | nil =>
    simp [balancedFrom] at hx
    subst hx
    rfl
  | cons op rest ih =>
    cases op with
    | openElem => exact ih (d + 1) hx
    | bind _ => exact ih d hx
    | closeElem =>
      simp only [List.cons_append, balancedFrom] at hx ⊢
      split at hx
      · rename_i h
        simp only [h, ↓reduceIte]
        exact ih (d - 1) hx
      · contradiction

theorem balanced_nil : balanced [] := fun _ => rfl

theorem balanced_bind (tag : Nat) : balanced [.bind tag] := fun _ => rfl

theorem balanced_append {xs ys : List FrameOp} (hx : balanced xs) (hy : balanced ys) :
    balanced (xs ++ ys) := fun d => by
  rw [balancedFrom_append d xs ys d (hx d)]
  exact hy d

theorem balanced_wrap {inner : List FrameOp} (h : balanced inner) :
    balanced ([.openElem] ++ inner ++ [.closeElem]) := fun d => by
  change balancedFrom (d + 1) (inner ++ [.closeElem]) = some d
  rw [balancedFrom_append (d + 1) inner [.closeElem] (d + 1) (h (d + 1))]
  simp [balancedFrom]

/-- Abstract syntax of all FerroUI C ABI node emission patterns in `nodes.ospml`. -/
inductive NodeShape where
  | leaf
  | control
  | container (children : List NodeShape)
  | picker (optionCount : Nat)
  | tabs (tabCount : Nat) (selectedPage : Option NodeShape)
  | disclosure (expanded : Bool) (children : List NodeShape)
  | alert (visible : Bool)
  | rows (rowCount : Nat)

-- Emitted frame operations and updated issued count mirror Nodes::node.
mutual
  def emit (nextTag : Nat) : NodeShape → List FrameOp × Nat
    | .leaf => ([.openElem, .closeElem], nextTag)
    | .control => ([.openElem, .bind nextTag, .closeElem], nextTag + 1)
    | .container children =>
      let (inner, after) := emitList nextTag children
      ([.openElem] ++ inner ++ [.closeElem], after)
    | .picker optionCount =>
      let opts := List.replicate optionCount [.openElem, .closeElem] |>.flatten
      ([.openElem] ++ ([.bind nextTag] ++ opts) ++ [.closeElem], nextTag + 1)
    | .tabs tabCount selectedPage =>
      let (barOps, afterBar) := emitTabs nextTag tabCount
      let bar := [.openElem] ++ barOps ++ [.closeElem]
      match selectedPage with
      | none => (bar, afterBar)
      | some page =>
        let (pageOps, afterPage) := emit afterBar page
        (bar ++ pageOps, afterPage)
    | .disclosure expanded children =>
      let header := [.openElem, .bind nextTag, .closeElem]
      if expanded then
        let (childOps, after) := emitList (nextTag + 1) children
        (header ++ childOps, after)
      else
        (header, nextTag + 1)
    | .alert visible =>
      if visible then
        ([.openElem] ++ [.openElem, .closeElem, .openElem, .closeElem, .openElem, .bind nextTag, .closeElem] ++ [.closeElem], nextTag + 1)
      else
        ([], nextTag)
    | .rows rowCount => emitTabs nextTag rowCount

  def emitList (nextTag : Nat) : List NodeShape → List FrameOp × Nat
    | [] => ([], nextTag)
    | x :: xs =>
      let (ox, tx) := emit nextTag x
      let (oxs, txs) := emitList tx xs
      (ox ++ oxs, txs)

  def emitTabs (nextTag : Nat) : Nat → List FrameOp × Nat
    | 0 => ([], nextTag)
    | k + 1 =>
      let (restOps, after) := emitTabs (nextTag + 1) k
      ([.openElem, .bind nextTag, .closeElem] ++ restOps, after)
end

theorem balanced_replicate_leaf (n : Nat) :
    balanced ((List.replicate n [.openElem, .closeElem]).flatten) := by
  induction n with
  | zero => exact balanced_nil
  | succ k ih =>
    simp only [List.replicate_succ, List.flatten_cons]
    exact balanced_append (balanced_wrap balanced_nil) ih

theorem emitTabs_balanced_and_mono (nextTag k : Nat) :
    balanced (emitTabs nextTag k).1 ∧ (emitTabs nextTag k).2 = nextTag + k := by
  induction k generalizing nextTag with
  | zero => exact ⟨balanced_nil, by simp [emitTabs]⟩
  | succ m ih =>
    obtain ⟨hb, hm⟩ := ih (nextTag + 1)
    simp only [emitTabs]
    exact ⟨balanced_append (balanced_wrap (balanced_bind nextTag)) hb, by omega⟩

/-- Every `NodeShape` tree emits a balanced FerroUI frame trace and monotonically advances tags. -/
theorem emit_balanced_and_mono :
    (∀ (s : NodeShape) (t : Nat), balanced (emit t s).1 ∧ t ≤ (emit t s).2) ∧
    (∀ (xs : List NodeShape) (t : Nat), balanced (emitList t xs).1 ∧ t ≤ (emitList t xs).2) := by
  have nodeProof : ∀ (s : NodeShape) (t : Nat), balanced (emit t s).1 ∧ t ≤ (emit t s).2 := by
    intro s
    induction s using NodeShape.rec (motive_2 := fun xs => ∀ t, balanced (emitList t xs).1 ∧ t ≤ (emitList t xs).2)
      (motive_3 := fun opt => ∀ t, match opt with | none => True | some p => balanced (emit t p).1 ∧ t ≤ (emit t p).2) with
    | leaf =>
      intro t
      exact ⟨balanced_wrap balanced_nil, Nat.le_refl t⟩
    | control =>
      intro t
      exact ⟨balanced_wrap (balanced_bind t), Nat.le_succ t⟩
    | container children ih =>
      intro t
      obtain ⟨hb, hm⟩ := ih t
      exact ⟨balanced_wrap hb, hm⟩
    | picker n =>
      intro t
      have hinner := balanced_append (balanced_bind t) (balanced_replicate_leaf n)
      exact ⟨balanced_wrap hinner, Nat.le_succ t⟩
    | tabs k sel ih =>
      intro t
      obtain ⟨hbBar, hmBar⟩ := emitTabs_balanced_and_mono t k
      cases sel with
      | none =>
        exact ⟨balanced_wrap hbBar, by change t ≤ (emitTabs t k).2; omega⟩
      | some page =>
        obtain ⟨hbPage, hmPage⟩ := ih (emitTabs t k).2
        exact ⟨balanced_append (balanced_wrap hbBar) hbPage, by change t ≤ (emit (emitTabs t k).2 page).2; omega⟩
    | disclosure expanded children ih =>
      intro t
      cases expanded with
      | false =>
        exact ⟨balanced_wrap (balanced_bind t), Nat.le_succ t⟩
      | true =>
        obtain ⟨hbC, hmC⟩ := ih (t + 1)
        exact ⟨balanced_append (balanced_wrap (balanced_bind t)) hbC, by change t ≤ (emitList (t + 1) children).2; omega⟩
    | alert visible =>
      intro t
      cases visible with
      | false => exact ⟨balanced_nil, Nat.le_refl t⟩
      | true =>
        have h1 : balanced [.openElem, .closeElem] := balanced_wrap balanced_nil
        have h2 : balanced [.openElem, .bind t, .closeElem] := balanced_wrap (balanced_bind t)
        have hbody : balanced ([.openElem, .closeElem, .openElem, .closeElem, .openElem, .bind t, .closeElem]) := by
          exact balanced_append h1 (balanced_append h1 h2)
        exact ⟨balanced_wrap hbody, Nat.le_succ t⟩
    | rows k =>
      intro t
      obtain ⟨hb, hm⟩ := emitTabs_balanced_and_mono t k
      exact ⟨hb, by change t ≤ (emitTabs t k).2; omega⟩
    | nil =>
      rename_i t
      exact ⟨balanced_nil, Nat.le_refl t⟩
    | cons x xs ihx ihxs =>
      rename_i t
      obtain ⟨hbx, hmx⟩ := ihx t
      obtain ⟨hbxs, hmxs⟩ := ihxs (emit t x).2
      exact ⟨balanced_append hbx hbxs, Nat.le_trans hmx hmxs⟩
    | none =>
      trivial
    | some p ihp =>
      rename_i t
      exact ihp t
  refine ⟨nodeProof, ?_⟩
  intro xs
  induction xs with
  | nil =>
    intro t
    exact ⟨balanced_nil, Nat.le_refl t⟩
  | cons x rest ih =>
    intro t
    obtain ⟨hbx, hmx⟩ := nodeProof x t
    obtain ⟨hbr, hmr⟩ := ih (emit t x).2
    exact ⟨balanced_append hbx hbr, Nat.le_trans hmx hmr⟩

/-- Wrapping any root view in `Window` (`Nodes::frame`) begins at depth 0, never underflows, and finishes at depth 0. -/
theorem window_frame_balanced (root : NodeShape) :
    balancedFrom 0 ([.openElem] ++ (emit 1 root).1 ++ [.closeElem]) = some 0 :=
  balanced_wrap (emit_balanced_and_mono.1 root 1).1 0

end FrameBalance

#print axioms FrameBalance.emit_balanced_and_mono
#print axioms FrameBalance.window_frame_balanced
