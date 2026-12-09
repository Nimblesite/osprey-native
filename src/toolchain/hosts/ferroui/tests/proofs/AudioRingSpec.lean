/-! # Lock-free SPSC PCM Audio Ring & Three-Clock Telemetry, Proved (#45)

A formal model of `AudioRing` in `src/toolchain/hosts/gpui/src/adapters/audio_ring.rs`, verified by
Lean's kernel with zero custom axioms (`#print axioms` below):

* ring occupancy invariant (`readPos ≤ writePos` and `writePos - readPos ≤ cap`),
* `available + free = cap` across arbitrary write/callback sequences,
* SPSC slot disjointness modulo `cap` (a producer write never collides with any unread consumer slot),
* three-clock ordering & monotonicity (`presented ≤ returned ≤ submitted`, `presented` never regresses
  and never advances past `returned` even under arbitrary hardware sample timestamps or starvation),
* EOF drain soundness (`drained = true` implies `inputEof = true`, `available = 0`, and
  `returned = submitted`, proving zero frames can be dropped on EOF). -/
namespace AudioRingSpec

structure RingState where
  cap : Nat
  writePos : Nat
  readPos : Nat
  presented : Nat
  underruns : Nat
  emptyCallbacks : Nat
  inputEof : Bool
  drained : Bool

def available (s : RingState) : Nat := s.writePos - s.readPos

def free (s : RingState) : Nat := s.cap - available s

def valid (s : RingState) : Prop :=
  0 < s.cap ∧
  s.readPos ≤ s.writePos ∧
  s.writePos - s.readPos ≤ s.cap ∧
  s.presented ≤ s.readPos ∧
  (s.drained = true → s.inputEof = true ∧ s.readPos = s.writePos)

def init (cap : Nat) : RingState :=
  { cap := cap, writePos := 0, readPos := 0, presented := 0,
    underruns := 0, emptyCallbacks := 0, inputEof := false, drained := false }

def writeFrames (s : RingState) (n : Nat) : RingState :=
  if s.inputEof then s
  else
    let count := min n (free s)
    { s with writePos := s.writePos + count }

def fillCallback (s : RingState) (requested : Nat) : RingState :=
  let count := min requested (available s)
  let nextRead := s.readPos + count
  let emptyNow := s.writePos - nextRead == 0
  let nextDrained := s.drained || (s.inputEof && emptyNow)
  let starved := !nextDrained && decide (count < requested)
  { s with
    readPos := nextRead,
    drained := nextDrained,
    underruns := if starved then s.underruns + 1 else s.underruns,
    emptyCallbacks := if starved && count == 0 then s.emptyCallbacks + 1 else s.emptyCallbacks }

def observePresented (s : RingState) (hardwareFrames : Nat) : RingState :=
  let clamped := min hardwareFrames s.readPos
  { s with presented := max s.presented clamped }

def markInputEof (s : RingState) : RingState :=
  { s with
    inputEof := true,
    drained := s.drained || (available s == 0) }

theorem init_valid (cap : Nat) (h : 0 < cap) : valid (init cap) := by
  simp [valid, init, h]

theorem available_add_free (s : RingState) (hv : valid s) :
    available s + free s = s.cap := by
  rcases hv with ⟨_, _, hcap, _, _⟩
  simp [available, free]
  omega

/-- Every valid ring preserves the three-clock ordering: presented ≤ returned ≤ submitted. -/
theorem three_clock_order (s : RingState) (hv : valid s) :
    s.presented ≤ s.readPos ∧ s.readPos ≤ s.writePos :=
  ⟨hv.2.2.2.1, hv.2.1⟩

/-- Producer writes preserve all ring, capacity, clock, and drain invariants. -/
theorem write_preserves_valid (s : RingState) (n : Nat) (hv : valid s) :
    valid (writeFrames s n) := by
  rcases hv with ⟨hcap, hrw, hocc, hpres, hdrain⟩
  unfold writeFrames
  by_cases heof : s.inputEof = true
  · simp only [heof, ↓reduceIte]
    exact ⟨hcap, hrw, hocc, hpres, hdrain⟩
  · simp only [heof, Bool.false_eq_true, ↓reduceIte, valid, free, available]
    refine ⟨hcap, ?_, ?_, hpres, ?_⟩
    · omega
    · omega
    · intro hd
      have ⟨he, _⟩ := hdrain hd
      exact absurd he heof

/-- SPSC slot disjointness: no frame index written by `writeFrames` aliases any unread frame modulo `cap`. -/
theorem write_read_slots_disjoint (s : RingState) (n i j : Nat) (hv : valid s)
    (hi : i < available s) (hj : j < min n (free s)) :
    (s.readPos + i) % s.cap ≠ (s.writePos + j) % s.cap := by
  rcases hv with ⟨hcap, hrw, hocc, _, _⟩
  simp only [available, free] at hi hj
  intro heq
  have hlt : s.readPos + i < s.writePos + j := by omega
  have hdiff_pos : 0 < (s.writePos + j) - (s.readPos + i) := by omega
  have hdiff_lt : (s.writePos + j) - (s.readPos + i) < s.cap := by omega
  have hsum : s.writePos + j = (s.readPos + i) + ((s.writePos + j) - (s.readPos + i)) := by omega
  have hmod : ((s.readPos + i) + ((s.writePos + j) - (s.readPos + i))) % s.cap = (s.readPos + i) % s.cap := by
    rw [← hsum, heq]
  rw [Nat.add_mod_eq_sub, Nat.mod_eq_of_lt hdiff_lt] at hmod
  split at hmod <;> omega

/-- Audio callback preserves all ring invariants and sets `drained` only when EOF and completely empty. -/
theorem callback_preserves_valid (s : RingState) (requested : Nat) (hv : valid s) :
    valid (fillCallback s requested) := by
  rcases hv with ⟨hcap, hrw, hocc, hpres, hdrain⟩
  unfold fillCallback
  simp only [valid, available]
  refine ⟨hcap, ?_, ?_, ?_, ?_⟩
  · omega
  · omega
  · omega
  · intro hd
    simp only [Bool.or_eq_true, Bool.and_eq_true, beq_iff_eq] at hd
    rcases hd with hd0 | ⟨heof, hempty⟩
    · have ⟨he, heq⟩ := hdrain hd0
      exact ⟨he, by omega⟩
    · exact ⟨heof, by omega⟩

/-- Hardware presentation clock observation is monotonic and strictly clamped to `≤ returned` (`readPos`). -/
theorem observe_presented_monotone_and_clamped (s : RingState) (hw : Nat) (hv : valid s) :
    valid (observePresented s hw) ∧
    s.presented ≤ (observePresented s hw).presented ∧
    (observePresented s hw).presented ≤ s.readPos := by
  rcases hv with ⟨hcap, hrw, hocc, hpres, hdrain⟩
  unfold observePresented
  simp only [valid]
  refine ⟨⟨hcap, hrw, hocc, ?_, hdrain⟩, ?_, ?_⟩ <;> omega

/-- Marking input EOF preserves all invariants and never declares drained while unread frames remain. -/
theorem mark_eof_preserves_valid (s : RingState) (hv : valid s) :
    valid (markInputEof s) := by
  rcases hv with ⟨hcap, hrw, hocc, hpres, hdrain⟩
  unfold markInputEof
  simp only [valid, available]
  refine ⟨hcap, hrw, hocc, hpres, ?_⟩
  intro hd
  simp only [Bool.or_eq_true, beq_iff_eq] at hd
  rcases hd with hd0 | hempty
  · exact ⟨trivial, (hdrain hd0).2⟩
  · exact ⟨trivial, by omega⟩

/-- Drain soundness: once `drained = true`, every submitted frame has been returned and zero frames remain. -/
theorem drained_means_zero_frames_lost (s : RingState) (hv : valid s) (hd : s.drained = true) :
    s.inputEof = true ∧ available s = 0 ∧ s.readPos = s.writePos := by
  have ⟨heof, heq⟩ := hv.2.2.2.2 hd
  exact ⟨heof, by simp [available, heq], heq⟩

/-- Starved callbacks (empty ring before EOF) never advance `returned` or `presented`, and record both counters. -/
theorem starved_callback_freezes_clocks (s : RingState) (req : Nat) (hv : valid s)
    (hreq : 0 < req) (hempty : available s = 0) (hneof : s.inputEof = false) :
    let next := fillCallback s req
    next.readPos = s.readPos ∧
    next.presented = s.presented ∧
    next.underruns = s.underruns + 1 ∧
    next.emptyCallbacks = s.emptyCallbacks + 1 := by
  rcases hv with ⟨_, hrw, _, _, hdrain⟩
  have hnd : s.drained = false := by
    cases hd : s.drained
    · rfl
    · have ⟨he, _⟩ := hdrain hd
      rw [hneof] at he
      contradiction
  simp only [fillCallback, available] at hempty ⊢
  have hcount : min req (s.writePos - s.readPos) = 0 := by omega
  simp [hcount, hnd, hneof, hreq]

end AudioRingSpec

#print axioms AudioRingSpec.available_add_free
#print axioms AudioRingSpec.write_preserves_valid
#print axioms AudioRingSpec.write_read_slots_disjoint
#print axioms AudioRingSpec.callback_preserves_valid
#print axioms AudioRingSpec.observe_presented_monotone_and_clamped
#print axioms AudioRingSpec.mark_eof_preserves_valid
#print axioms AudioRingSpec.drained_means_zero_frames_lost
#print axioms AudioRingSpec.starved_callback_freezes_clocks
