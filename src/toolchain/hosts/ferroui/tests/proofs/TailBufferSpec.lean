/-! # Circular Bounded Tail Stderr Buffer, Proved (#44)

A formal model of `TailBuffer::push` in `src/toolchain/hosts/gpui/src/adapters/process_policy.rs`,
verified by Lean's kernel with zero custom axioms (`#print axioms` below):

* memory bound: `buf.length ≤ limit` after every single chunk and every arbitrary stream of chunks;
* exact tail fidelity: after pushing any sequence of chunks `chunks`, the retained buffer is
  identically equal to the exact last `limit` bytes of `chunks.flatten`;
* zero-limit safety: when `limit = 0`, the retained buffer is always empty. -/
namespace TailBufferSpec

/-- Exact last `limit` elements of a list. -/
def lastN {α : Type} (limit : Nat) (xs : List α) : List α :=
  xs.drop (xs.length - limit)

/-- Direct model of `TailBuffer::push` in `process_policy.rs`. -/
def push {α : Type} (limit : Nat) (buf chunk : List α) : List α :=
  if limit = 0 then []
  else if limit ≤ chunk.length then
    chunk.drop (chunk.length - limit)
  else
    let excess := (buf.length + chunk.length) - limit
    buf.drop excess ++ chunk

def pushAll {α : Type} (limit : Nat) (buf : List α) (chunks : List (List α)) : List α :=
  chunks.foldl (push limit) buf

theorem lastN_length_le {α : Type} (limit : Nat) (xs : List α) :
    (lastN limit xs).length ≤ limit := by
  simp [lastN]
  omega

theorem lastN_append {α : Type} (limit : Nat) (xs ys : List α) :
    lastN limit (xs ++ ys) = lastN limit (lastN limit xs ++ ys) := by
  unfold lastN
  by_cases h1 : xs.length ≤ limit
  · have hdrop : xs.length - limit = 0 := by omega
    simp [hdrop]
  · simp only [List.length_append, List.length_drop]
    rw [List.drop_append, List.drop_append]
    simp only [List.drop_drop, List.length_drop]
    have ha : (xs.length + ys.length - limit) = (xs.length - limit) + (xs.length - (xs.length - limit) + ys.length - limit) := by omega
    have hb : (xs.length + ys.length - limit - xs.length) = (xs.length - (xs.length - limit) + ys.length - limit - (xs.length - (xs.length - limit))) := by omega
    rw [hb, ha]

/-- `push` is identically equal to taking the exact last `limit` bytes of `buf ++ chunk`. -/
theorem push_eq_lastN {α : Type} (limit : Nat) (buf chunk : List α) (hbuf : buf.length ≤ limit) :
    push limit buf chunk = lastN limit (buf ++ chunk) := by
  unfold push lastN
  by_cases hz : limit = 0
  · subst hz
    have hbl : buf.length = 0 := by omega
    simp [List.length_append, hbl]
  · simp only [hz, ↓reduceIte]
    by_cases hc : limit ≤ chunk.length
    · simp only [hc, ↓reduceIte]
      rw [List.drop_append]
      have h1 : buf.length ≤ buf.length + chunk.length - limit := by omega
      have h2 : buf.drop (buf.length + chunk.length - limit) = [] := List.drop_eq_nil_of_le h1
      have h3 : buf.length + chunk.length - limit - buf.length = chunk.length - limit := by omega
      simp [List.length_append, h2, h3]
    · simp only [hc, ↓reduceIte]
      rw [List.drop_append]
      have hsub : buf.length + chunk.length - limit - buf.length = 0 := by omega
      simp [List.length_append, hsub]

/-- Single-chunk push never exceeds `limit`. -/
theorem push_length_le {α : Type} (limit : Nat) (buf chunk : List α) (hbuf : buf.length ≤ limit) :
    (push limit buf chunk).length ≤ limit := by
  rw [push_eq_lastN limit buf chunk hbuf]
  exact lastN_length_le limit (buf ++ chunk)

/-- Across ANY arbitrary stream of stderr chunks, `TailBuffer` stays bounded by `limit` and holds
    the exact last `limit` bytes of the full concatenated stderr output. -/
theorem pushAll_exact_suffix {α : Type} (limit : Nat) (chunks : List (List α)) :
    pushAll limit [] chunks = lastN limit chunks.flatten ∧
    (pushAll limit [] chunks).length ≤ limit := by
  suffices h : ∀ (acc : List α) (rest : List (List α)),
      pushAll limit (lastN limit acc) rest = lastN limit (acc ++ rest.flatten) by
    have h0 := h [] chunks
    simp only [lastN, List.length_nil, Nat.zero_sub, List.drop_zero, List.nil_append] at h0
    exact ⟨h0, h0 ▸ lastN_length_le limit chunks.flatten⟩
  intro acc rest
  induction rest generalizing acc with
  | nil => simp [pushAll]
  | cons c cs ih =>
    simp only [pushAll, List.foldl_cons, List.flatten_cons]
    have hlen : (lastN limit acc).length ≤ limit := lastN_length_le limit acc
    rw [push_eq_lastN limit (lastN limit acc) c hlen]
    rw [← lastN_append limit acc c]
    have := ih (acc ++ c)
    simpa [pushAll, List.append_assoc] using this

theorem push_zero_limit_empty {α : Type} (buf chunk : List α) :
    push 0 buf chunk = [] := by
  simp [push]

end TailBufferSpec

#print axioms TailBufferSpec.push_eq_lastN
#print axioms TailBufferSpec.push_length_le
#print axioms TailBufferSpec.pushAll_exact_suffix
#print axioms TailBufferSpec.push_zero_limit_empty
