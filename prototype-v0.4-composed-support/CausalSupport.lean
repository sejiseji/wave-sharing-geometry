import Lean
open Lean
namespace CausalSupport
/-- A spatial support phase accumulates no contribution before the
    discrete domain of dependence can reach it.  The hypothesis is
    locality of the *actual stencil*, not continuous wave speed. -/
theorem local_support_bound {V : Type} (dist : V → Nat)
    (radius : Nat) (near : V → V → Prop) (u : Nat → V → Int)
    (triangle : ∀ v w, near v w → dist v ≤ dist w + radius)
    (init : ∀ v, 0 < dist v → u 0 v = 0)
    (step : ∀ t v,
      (∀ w, near v w → u t w = 0) →
      (t = 0 ∨ u (t-1) v = 0) → u (t+1) v = 0) :
    ∀ t v, radius * t < dist v → u t v = 0 := by
  intro t
  induction t using Nat.strongRecOn with
  | ind t ih =>
    cases t with
    | zero =>
      intro v hv
      simp at hv
      exact init v hv
    | succ n =>
      intro v hv
      have hn : radius * n + radius < dist v := by
        simpa [Nat.mul_succ] using hv
      apply step n v
      · intro w hw
        have ht := triangle v w hw
        have hd : radius * n < dist w := by omega
        exact ih n (Nat.lt_succ_self n) w hd
      · by_cases hz : n = 0
        · exact Or.inl hz
        · apply Or.inr
          have hlt : n - 1 < n + 1 := by omega
          have hm : radius * (n-1) ≤ radius * n := Nat.mul_le_mul_left radius (Nat.sub_le n 1)
          have hd : radius * (n-1) < dist v := by omega
          exact ih (n-1) hlt v hd

/-- If a disconnected support is closed under the stencil, all its
    samples remain zero. -/
theorem disconnected_zero {V : Type} (near : V → V → Prop)
    (unreachable : V → Prop) (u : Nat → V → Int)
    (closed : ∀ v w, unreachable v → near v w → unreachable w)
    (init : ∀ v, unreachable v → u 0 v = 0)
    (step : ∀ t v, (∀ w, near v w → u t w = 0) →
       (t=0 ∨ u (t-1) v=0) → u (t+1) v=0) :
    ∀ t v, unreachable v → u t v=0 := by
  intro t
  induction t using Nat.strongRecOn with
  | ind t ih =>
    cases t with
    | zero => exact init
    | succ n =>
      intro v hv
      apply step n v
      · intro w hw
        exact ih n (Nat.lt_succ_self n) w (closed v w hv hw)
      · by_cases hz : n = 0
        · exact Or.inl hz
        · exact Or.inr (ih (n-1) (by omega) v hv)

/-- Exact encoding of a response at all declared times: retain the
    suffix, use explicit zero elsewhere. -/
def suffixRead (a : Nat) (response : Nat → Int) (t : Nat) : Int :=
  if t < a then 0 else response t

theorem suffix_is_exact (a : Nat) (response : Nat → Int)
    (zeroBefore : ∀ t, t<a → response t=0) (t : Nat) :
    suffixRead a response t = response t := by
  unfold suffixRead
  split
  · exact (zeroBefore t (by assumption)).symm
  · rfl

theorem shifted_suffix_is_exact (a delay t : Nat) (response : Nat → Int)
    (zeroBefore : ∀ t, t<a → response t=0) :
    (if t < delay then 0 else suffixRead a response (t-delay)) =
    (if t < delay then 0 else response (t-delay)) := by
  split
  · rfl
  · exact suffix_is_exact a response zeroBefore (t-delay)

/-- Restricting declared support cannot increase sample count. -/
theorem suffix_length_nonincrease (h a : Nat) : h - a ≤ h := Nat.sub_le h a

#print axioms local_support_bound
#print axioms disconnected_zero
#print axioms suffix_is_exact
#print axioms shifted_suffix_is_exact
#print axioms suffix_length_nonincrease
end CausalSupport
