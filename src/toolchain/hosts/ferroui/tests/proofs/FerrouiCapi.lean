/-! # The FerroUI C ABI host's event routing, proved [FERROUI-CAPI-HOST]

A model of `Nodes::issue`, `Nodes::message`, `Nodes::delivered`, `Nodes::keyed` and `Nodes::flag` in
`src/osprey/packages/ferroui_native/src/nodes.ospml`, checked by Lean's kernel with no axiom beyond Lean's own
(`#print axioms` below). What FerroUI hands back (a tag and the event's text) is untrusted, so every theorem is
about what an arbitrary tag or text can make the host deliver:

* a tag names exactly the control it was issued for, and issuing more never moves an earlier one;
* a tag the frame did not issue, and a value the control cannot read, are refused, never defaulted;
* a picker's value delivers a key of that picker, and every key is reachable;
* a flag delivers only `true` or `false`, from exactly FerroUI's four spellings;
* a read value is delivered unchanged, and a press delivers its own key whatever FerroUI sends.

`parseInt` is modelled by its result (`Option Int`), and tags by mathematical integers: the 64-bit overflow
of `satSub`/`satAdd` on the tag path is proved separately on the emitted LLVM (`tests/prove_tags.py`). -/
namespace FerrouiCapi

/-- What a control's binding is, as far as routing reads it: a flag reads its value as a state. -/
inductive Binding where
  | tap | text | flag | choice
  deriving DecidableEq

/-- How an issued control's event value is read (`Reading` in nodes.ospml). -/
inductive Reading where
  | read
  | pressed (key : String)
  | indexed (keys : List String)

structure Issued where
  binding : Binding
  reading : Reading

/-- `listGet`: a negative index names nothing. -/
def get? (xs : List α) (i : Int) : Option α :=
  if i < 0 then none else xs[i.toNat]?

/-- `Nodes::issue`: the next tag is one past the controls issued so far. -/
def issue (issued : List Issued) (control : Issued) : Int × List Issued :=
  (issued.length + 1, issued ++ [control])

/-- `Nodes::keyed`, with `parseInt words` given as its result. -/
def keyed (keys : List String) : Option Int → Except String String
  | none => .error "unindexed"
  | some i => match get? keys i with
    | none => .error "unindexed"
    | some key => .ok key

/-- `Nodes::flag`. -/
def flag : String → Except String String
  | "true" => .ok "true"
  | "True" => .ok "true"
  | "false" => .ok "false"
  | "False" => .ok "false"
  | _ => .error "not a flag"

/-- `Nodes::delivered`: the words the control's binding is told. -/
def delivered (control : Issued) (words : String) (index : Option Int) : Except String String :=
  if control.binding = .flag then flag words else
  match control.reading with
  | .read => .ok words
  | .pressed key => .ok key
  | .indexed keys => keyed keys index

/-- `Nodes::message`, up to `Surfaces::told`: the control tagged `tag` and what it delivers. -/
def message (issued : List Issued) (tag : Int) (words : String) (index : Option Int) :
    Except String (Issued × String) :=
  match get? issued (tag - 1) with
  | none => .error "unissued tag"
  | some control => (delivered control words index).map (control, ·)

theorem get?_some {xs : List α} {i : Int} {x : α} :
    get? xs i = some x ↔ 0 ≤ i ∧ ∃ h : i.toNat < xs.length, xs[i.toNat] = x := by
  unfold get?
  by_cases hi : i < 0
  · simp [hi]; omega
  · simp only [hi, ite_false]
    constructor
    · intro h
      have hlen := (List.getElem?_eq_some_iff.mp h)
      exact ⟨by omega, hlen⟩
    · rintro ⟨_, hlen, hx⟩
      exact List.getElem?_eq_some_iff.mpr ⟨hlen, hx⟩

/-- The tag a control is issued names that control. -/
theorem issued_tag_names_its_control (issued : List Issued) (control : Issued) :
    get? (issue issued control).2 ((issue issued control).1 - 1) = some control := by
  simp [issue, get?]

/-- Issuing a control never moves the control an earlier tag names. -/
theorem issuing_keeps_earlier_tags (issued : List Issued) (control : Issued) (tag : Int)
    (h₁ : 1 ≤ tag) (h₂ : tag ≤ issued.length) :
    get? (issue issued control).2 (tag - 1) = get? issued (tag - 1) := by
  have hn : ¬ (tag - 1 < 0) := by omega
  have hlt : (tag - 1).toNat < issued.length := by omega
  simp only [issue, get?, hn, ite_false]
  rw [List.getElem?_append_left hlt]

/-- Tags run 1, 2, 3, … in issue order: the k-th control issued from an empty frame has tag k + 1. -/
theorem tags_count_from_one (issued : List Issued) (control : Issued) :
    (issue issued control).1 = issued.length + 1 := rfl

/-- A tag the frame did not issue is refused, whatever its value. -/
theorem unissued_tags_are_refused (issued : List Issued) (tag : Int) (words : String) (index : Option Int)
    (h : tag < 1 ∨ issued.length < tag) :
    ∃ e, message issued tag words index = .error e := by
  have : get? issued (tag - 1) = none := by
    unfold get?
    rcases h with h | h
    · simp; omega
    · have : ¬ (tag - 1 < 0) := by omega
      simp only [this, ite_false]
      exact List.getElem?_eq_none_iff.mpr (by omega)
  exact ⟨"unissued tag", by simp [message, this]⟩

/-- An issued tag reaches exactly the control it names. -/
theorem issued_tags_reach_their_control (issued : List Issued) (tag : Int) (words : String)
    (index : Option Int) (control : Issued) (value : String)
    (h : message issued tag words index = .ok (control, value)) :
    get? issued (tag - 1) = some control := by
  unfold message at h
  split at h
  · simp at h
  · rename_i c hc
    cases hd : delivered c words index with
    | error e => simp [hd, Except.map] at h
    | ok v => simp [hd, Except.map] at h; rw [hc, h.1]

/-- A picker delivers only one of its own keys, the one its index names. -/
theorem keyed_is_sound (keys : List String) (index : Option Int) (key : String)
    (h : keyed keys index = .ok key) :
    ∃ i, index = some i ∧ get? keys i = some key := by
  cases index with
  | none => simp [keyed] at h
  | some i =>
    cases hg : get? keys i with
    | none => simp [keyed, hg] at h
    | some k => simp [keyed, hg] at h; exact ⟨i, rfl, h ▸ hg⟩

/-- Every key of a picker is delivered by its index. -/
theorem keyed_is_complete (keys : List String) (i : Nat) (h : i < keys.length) :
    keyed keys (some i) = .ok keys[i] := by
  have : get? keys (i : Int) = some keys[i] := by simp [get?, h]
  simp [keyed, this]

/-- A picker refuses an index it has no key for, and a value that is not an index. -/
theorem keyed_refuses_outside (keys : List String) (i : Int) (h : i < 0 ∨ keys.length ≤ i) :
    ∃ e, keyed keys (some i) = .error e := by
  have : get? keys i = none := by
    unfold get?
    rcases h with h | h
    · simp [h]
    · have : ¬ i < 0 := by omega
      simp only [this, ite_false]
      exact List.getElem?_eq_none_iff.mpr (by omega)
  exact ⟨"unindexed", by simp [keyed, this]⟩

theorem keyed_refuses_words (keys : List String) : ∃ e, keyed keys none = .error e := ⟨_, rfl⟩

/-- A flag delivers only `true` or `false`. -/
theorem flag_delivers_a_state (words value : String) (h : flag words = .ok value) :
    value = "true" ∨ value = "false" := by
  unfold flag at h
  split at h <;> simp_all

/-- A flag is on for exactly FerroUI's two spellings of on. -/
theorem flag_on_iff (words : String) : flag words = .ok "true" ↔ words = "true" ∨ words = "True" := by
  unfold flag
  split <;> simp_all

/-- A flag is off for exactly FerroUI's two spellings of off. -/
theorem flag_off_iff (words : String) : flag words = .ok "false" ↔ words = "false" ∨ words = "False" := by
  unfold flag
  split <;> simp_all

/-- A field is told exactly the text FerroUI sent. -/
theorem read_is_unchanged (binding : Binding) (words : String) (index : Option Int) (h : binding ≠ .flag) :
    delivered ⟨binding, .read⟩ words index = .ok words := by
  simp [delivered, h]

/-- A press delivers its own key, whatever FerroUI sends with it. -/
theorem press_ignores_the_value (binding : Binding) (key words : String) (index : Option Int)
    (h : binding ≠ .flag) :
    delivered ⟨binding, .pressed key⟩ words index = .ok key := by
  simp [delivered, h]

end FerrouiCapi

#print axioms FerrouiCapi.unissued_tags_are_refused
#print axioms FerrouiCapi.issued_tags_reach_their_control
#print axioms FerrouiCapi.issuing_keeps_earlier_tags
#print axioms FerrouiCapi.keyed_is_sound
#print axioms FerrouiCapi.keyed_is_complete
#print axioms FerrouiCapi.flag_on_iff
