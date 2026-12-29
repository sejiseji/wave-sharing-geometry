import Std
namespace WSGCompose

/-- Exact equality is contextual: callers must supply the same typed
external domain/codomain. The functions may hide distinct internals. -/
theorem exact_compose {X Y Z : Type}
    (f f' : X → Y) (g g' : Y → Z)
    (hf : ∀ x, f x = f' x) (hg : ∀ y, g y = g' y) :
    ∀ x, g (f x) = g' (f' x) := by
  intro x
  rw [hf x, hg (f' x)]

/-- Equality of second stage on a restricted domain needs a range premise. -/
theorem exact_restricted_compose {X Y Z : Type}
    (f f' : X → Y) (g g' : Y → Z) (allowed : Y → Prop)
    (hf : ∀ x, f x = f' x)
    (hg : ∀ y, allowed y → g y = g' y)
    (hr : ∀ x, allowed (f' x)) :
    ∀ x, g (f x) = g' (f' x) := by
  intro x
  rw [hf x,hg (f' x) (hr x)]

structure Term where
  coeff : Int
  original : Int
  approx : Int
  cap : Nat

def exact : List Term → Int
  | [] => 0
  | a::xs => a.coeff*a.original+exact xs

def estimate : List Term → Int
  | [] => 0
  | a::xs => a.coeff*a.approx+estimate xs

def columnBudget : List Term → Nat
  | [] => 0
  | a::xs => a.coeff.natAbs*a.cap+columnBudget xs

theorem column_error_sum (xs : List Term)
    (h : ∀ a ∈ xs, (a.original-a.approx).natAbs ≤ a.cap) :
    (exact xs-estimate xs).natAbs ≤ columnBudget xs := by
  induction xs with
  | nil => simp [exact,estimate,columnBudget]
  | cons a xs ih =>
    have hc := h a (by simp)
    have ht := ih (by intro b hb; exact h b (by simp [hb]))
    have eq : exact (a::xs)-estimate (a::xs) =
      a.coeff*(a.original-a.approx)+(exact xs-estimate xs) := by
      simp only [exact,estimate,Int.mul_sub]
      omega
    rw [eq]
    apply Nat.le_trans (Int.natAbs_add_le _ _)
    rw [Int.natAbs_mul]
    exact Nat.add_le_add (Nat.mul_le_mul_left _ hc) ht

theorem zero_columns_exact (xs : List Term)
    (h : ∀ a ∈ xs, a.original=a.approx) :
    exact xs = estimate xs := by
  induction xs with
  | nil => rfl
  | cons a xs ih =>
    have ha := h a (by simp)
    have hx := ih (by intro b hb; exact h b (by simp [hb]))
    simp [exact,estimate,ha,hx]

theorem serial_identity (k kh h hh : Int) :
    k*h-kh*hh=(k-kh)*h+kh*(h-hh) := by
  simp only [Int.sub_mul,Int.mul_sub]
  omega

theorem serial_error (k kh h hh : Int) (ek eh nh nkh : Nat)
    (hk : (k-kh).natAbs ≤ ek) (hh' : (h-hh).natAbs ≤ eh)
    (hn : h.natAbs ≤ nh) (hk' : kh.natAbs ≤ nkh) :
    (k*h-kh*hh).natAbs ≤ ek*nh+nkh*eh := by
  rw [serial_identity]
  apply Nat.le_trans (Int.natAbs_add_le _ _)
  rw [Int.natAbs_mul,Int.natAbs_mul]
  exact Nat.add_le_add (Nat.mul_le_mul hk hn) (Nat.mul_le_mul hk' hh')

theorem affine_serial_identity (k kh h hh x b bh c ch : Int) :
    (k*(h*x+b)+c)-(kh*(hh*x+bh)+ch) =
      (k*h-kh*hh)*x+(k*b-kh*bh)+(c-ch) := by
  simp only [Int.mul_add,Int.sub_mul,Int.mul_assoc]
  omega

theorem minimum_bound (e a b : Nat) (ha : e ≤ a) (hb : e ≤ b) :
    e ≤ min a b := by omega

theorem approximate_nontransitive :
    ((4:Int)-7).natAbs ≤ 4 ∧ ((7:Int)-10).natAbs ≤ 4 ∧
    ¬ ((4:Int)-10).natAbs ≤ 4 := by decide

example : (1:Int)+(-1)=0 := by decide
example : ((1:Int)+(-1))*((1:Int)+(-1)) ≠ 1+1 := by decide
end WSGCompose
#print axioms WSGCompose.exact_restricted_compose
#print axioms WSGCompose.column_error_sum
#print axioms WSGCompose.serial_error
