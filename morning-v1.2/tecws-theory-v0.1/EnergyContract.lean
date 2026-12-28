import Std

namespace TECWS

/-- Abstract exact nonnegative energy×factor contract. This is not a
formal finite-dimensional real spectral theorem. -/
def factors : List (Nat × Nat) → Nat
  | [] => 1
  | (f,_) :: xs => f * factors xs

def finalEnergy (e : Nat) : List (Nat × Nat) → Nat
  | [] => e
  | (_,e') :: xs => finalEnergy e' xs

def valid (e : Nat) : List (Nat × Nat) → Prop
  | [] => True
  | (f,e') :: xs => e' ≤ f * e ∧ valid e' xs

theorem ordered_energy_product (e : Nat) (xs : List (Nat × Nat))
    (h : valid e xs) : finalEnergy e xs ≤ e * factors xs := by
  induction xs generalizing e with
  | nil => simp [finalEnergy,factors]
  | cons x xs ih =>
    rcases x with ⟨f,e'⟩
    have hh : e' ≤ f * e ∧ valid e' xs := h
    change finalEnergy e' xs ≤ e * (f * factors xs)
    have h1 := ih e' hh.2
    have h2 := Nat.mul_le_mul_right (factors xs) hh.1
    exact Nat.le_trans h1 (by simpa [Nat.mul_assoc,Nat.mul_comm,Nat.mul_left_comm] using h2)

theorem minimum_valid (trueBound a b : Nat)
    (ha : trueBound ≤ a) (hb : trueBound ≤ b) : trueBound ≤ min a b := by omega

/-- Numerator-scaled scalar energy, q = D times scalar Q. -/
def energy (d q u v : Int) : Int := d*(u*u+v*v)-q*u*v

theorem injected_energy (d q r : Int) : energy d q r 0 = d*r*r := by
  simp [energy,Int.mul_assoc]

theorem endpoint_degenerate (d u : Int) :
    energy d (2*d) u u = 0 := by
  have h : (2*d)*u*u = 2*(d*(u*u)) := by ac_rfl
  unfold energy
  rw [h,Int.mul_add]
  omega

/-- Algebraic preservation: integer lift is D times the true lift,
so energy scales by D². -/
theorem scalar_energy_preserved (d q u v : Int) :
    energy d q (q*u-d*v) (d*u) = d*d*energy d q u v := by
  simp only [energy,Int.mul_add,Int.add_mul,Int.mul_sub,Int.sub_mul]
  simp only [Int.mul_assoc,Int.mul_left_comm,Int.mul_comm]
  omega

/-- Causal support is a premise, not inferred from a tolerance. -/
theorem mask_zero (x : Int) (reachable : Bool)
    (h : reachable = false → x = 0) (hr : reachable = false) : x = 0 :=
  h hr

/-- Two event absolute error contributions add, regardless of sign. -/
theorem pair_budget (x y : Int) (a b : Nat)
    (hx : x.natAbs ≤ a) (hy : y.natAbs ≤ b) : (x+y).natAbs ≤ a+b :=
  Nat.le_trans (Int.natAbs_add_le _ _) (Nat.add_le_add hx hy)

/-- For q=+1.5 then -1.5 with D=2, integer-scaled lifts multiply the
vector (2,-1) by -16 = D²*(-4) after two steps. -/
example : (-3:Int)*(3*2-2*(-1))-2*(2*2) = -16*2 := by decide
example : (2:Int)*(3*2-2*(-1)) = -16*(-1) := by decide

end TECWS
#print axioms TECWS.ordered_energy_product
#print axioms TECWS.scalar_energy_preserved
