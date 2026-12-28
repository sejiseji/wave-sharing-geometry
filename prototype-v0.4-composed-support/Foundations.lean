import Lean
namespace ComposedSupport
/-- A representative map must preserve the declared response and lower support.
    This concerns exact integer algebra, not floating point rounding. -/
def restrict (a : Nat) (f : Nat → Int) (t : Nat) : Int :=
  if t < a then 0 else f t
theorem restriction_commutes {P : Type} (rep : P → P)
    (a : P → Nat) (f : P → Nat → Int)
    (ha : ∀ p, a (rep p) = a p)
    (hf : ∀ p t, f (rep p) t = f p t)
    (p : P) (t : Nat) :
    restrict (a (rep p)) (f (rep p)) t = restrict (a p) (f p) t := by
  simp only [restrict,ha,hf]

theorem decode_exact {P : Type} (rep : P → P)
    (a : P → Nat) (f : P → Nat → Int)
    (ha : ∀ p, a (rep p) = a p)
    (hf : ∀ p t, f (rep p) t = f p t)
    (zeroBefore : ∀ p t, t < a p → f p t = 0)
    (p : P) (t : Nat) :
    restrict (a (rep p)) (f (rep p)) t = f p t := by
  rw [restriction_commutes rep a f ha hf p t]
  unfold restrict
  split
  · exact (zeroBefore p t (by assumption)).symm
  · rfl

def decodeShift (a d : Nat) (f : Nat → Int) (t : Nat) : Int :=
    if t < d then 0 else restrict a f (t - d)

theorem shifted_decode_exact {P : Type} (rep : P → P)
    (a : P → Nat) (f : P → Nat → Int)
    (ha : ∀ p, a (rep p) = a p)
    (hf : ∀ p t, f (rep p) t = f p t)
    (zeroBefore : ∀ p t, t < a p → f p t = 0)
    (p : P) (d t : Nat) :
    decodeShift (a (rep p)) d (f (rep p)) t =
      (if t < d then 0 else f p (t-d)) := by
  unfold decodeShift
  split
  · rfl
  · exact decode_exact rep a f ha hf zeroBefore p (t-d)

/-- Monotonicity for retained coefficient count, not total allocated memory. -/
theorem retained_samples_le (h a : Nat) : h - a ≤ h := Nat.sub_le h a
theorem unreachable_empty (h a : Nat) (ha : h ≤ a) : h-a=0 := Nat.sub_eq_zero_of_le ha

/-- A selection proof concerns measured/modelled costs, not universal speed. -/
def total (prep perQuery repeats : Nat) : Nat := prep + repeats * perQuery
theorem direct_preferred (prep direct cached n : Nat)
    (hc : n*direct ≤ total prep cached n) :
    total 0 direct n ≤ total prep cached n := by simpa [total] using hc

/-- Exact finite superposition: independently decoded factors can be
    added without changing the sum. -/
def sumResponses {P : Type} (f : P → Int) (ps : List P) : Int :=
  match ps with
  | [] => 0
  | p::rest => f p + sumResponses f rest
theorem factor_sum_exact {P : Type} (f g : P → Int) (ps : List P)
    (h : ∀ p, f p = g p) : sumResponses f ps = sumResponses g ps := by
  induction ps with
  | nil => rfl
  | cons p ps ih => simp only [sumResponses,h,ih]

/-- A logical-byte budget gate is an invariant of candidate selection.
    Runtime heap/working-memory bounds require additional accounting. -/
def choose (budget aBytes bBytes aCost bCost : Nat) : Bool :=
  bBytes ≤ budget && bCost < aCost

theorem choice_budget (budget aBytes bBytes aCost bCost : Nat)
    (ha : aBytes ≤ budget) :
    (if choose budget aBytes bBytes aCost bCost then bBytes else aBytes) ≤ budget := by
  unfold choose
  split
  · rename_i h
    simp at h
    exact h.1
  · exact ha

#print axioms factor_sum_exact
#print axioms choice_budget
#print axioms restriction_commutes
#print axioms decode_exact
#print axioms shifted_decode_exact
#print axioms retained_samples_le
#print axioms unreachable_empty
#print axioms direct_preferred
end ComposedSupport
