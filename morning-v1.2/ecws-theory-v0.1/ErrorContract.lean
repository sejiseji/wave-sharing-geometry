import Std

namespace ECWS

structure EventTerm where
  gain : Int
  original : Int
  shared : Int
  error : Nat

def truth : List EventTerm → Int
  | [] => 0
  | e::es => e.gain * e.original + truth es

def approximation : List EventTerm → Int
  | [] => 0
  | e::es => e.gain * e.shared + approximation es

def budget : List EventTerm → Nat
  | [] => 0
  | e::es => e.gain.natAbs * e.error + budget es

def certified (e : EventTerm) : Prop :=
  (e.original-e.shared).natAbs ≤ e.error

theorem weighted_term (e : EventTerm) (h : certified e) :
    (e.gain * (e.original-e.shared)).natAbs ≤ e.gain.natAbs * e.error := by
  rw [Int.natAbs_mul]
  exact Nat.mul_le_mul_left _ h

theorem reconstruction_bound (es : List EventTerm)
    (h : ∀ e ∈ es, certified e) :
    (truth es - approximation es).natAbs ≤ budget es := by
  induction es with
  | nil => simp [truth, approximation, budget]
  | cons e es ih =>
    have ht := weighted_term e (h e (by simp))
    have hs := ih (by intro z hz; exact h z (by simp [hz]))
    have heq : truth (e::es) - approximation (e::es) =
        e.gain * (e.original-e.shared) + (truth es - approximation es) := by
      simp only [truth, approximation, Int.mul_sub]
      omega
    rw [heq]
    exact Nat.le_trans (Int.natAbs_add_le _ _) (Nat.add_le_add ht hs)

theorem magnitude_upper (x y : Int) (e : Nat)
    (h : (x-y).natAbs ≤ e) : x.natAbs ≤ y.natAbs + e := by
  have he : x-y+y=x := by omega
  have ht := Int.natAbs_add_le (x-y) y
  rw [he] at ht
  omega

theorem magnitude_lower (x y : Int) (e : Nat)
    (h : (x-y).natAbs ≤ e) : y.natAbs ≤ x.natAbs + e := by
  have he : y-x = -(x-y) := by omega
  apply magnitude_upper y x e
  rw [he,Int.natAbs_neg]
  exact h

theorem threshold_yes (x y : Int) (e theta : Nat)
    (h : (x-y).natAbs ≤ e)
    (hyes : theta+e ≤ y.natAbs) : theta ≤ x.natAbs := by
  have hl := magnitude_lower x y e h
  omega

theorem threshold_no (x y : Int) (e theta : Nat)
    (h : (x-y).natAbs ≤ e)
    (hno : y.natAbs+e < theta) : x.natAbs < theta := by
  have hu := magnitude_upper x y e h
  omega

theorem fallback_if_not_certified (x y : Int) (e theta : Nat)
    (h : (x-y).natAbs ≤ e) :
    (if theta+e ≤ y.natAbs then true
     else if y.natAbs+e < theta then false else decide (theta ≤ x.natAbs))
    = decide (theta ≤ x.natAbs) := by
  split
  · have hp := threshold_yes x y e theta h ‹theta+e ≤ y.natAbs›
    simp [hp]
  · split
    · have hp := threshold_no x y e theta h ‹y.natAbs+e < theta›
      have hn : ¬ theta ≤ x.natAbs := by omega
      simp [hn]
    · rfl

theorem direct_to_rep_composition (x y z : Int) (e1 e2 : Nat)
    (h1 : (x-y).natAbs ≤ e1) (h2 : (y-z).natAbs ≤ e2) :
    (x-z).natAbs ≤ e1+e2 := by
  have he : x-z = (x-y)+(y-z) := by omega
  rw [he]
  exact Nat.le_trans (Int.natAbs_add_le _ _) (Nat.add_le_add h1 h2)

/-- If symmetry supplies a second independent bound on the same coefficient,
    using their minimum preserves the bound. -/
theorem two_certificates_min (err a b : Nat) (ha : err ≤ a) (hb : err ≤ b) :
    err ≤ min a b := by omega

/-- Removing terms outside a certified exact support does not change the finite sum. -/
theorem exact_support_mask (es : List EventTerm) (keep : EventTerm → Bool)
    (h : ∀ e ∈ es, keep e = false → e.original = 0) :
    truth (es.filter keep) = truth es := by
  induction es with
  | nil => rfl
  | cons e es ih =>
    have ht := ih (by intro z hz hk; exact h z (by simp [hz]) hk)
    cases hk : keep e with
    | false =>
      have hz := h e (by simp) hk
      simp [List.filter, hk, truth, hz, ht]
    | true => simp [List.filter, hk, truth, ht]

/-- A single difference insertion consumes one tick. If its mixed path
    cannot fit, one of the two propagators is outside its support. -/
theorem mixed_path_cutoff (t j db da : Nat) (hj : j < t)
    (h : t < db + 1 + da) : j < db ∨ t-1-j < da := by omega

theorem approximate_not_transitive :
    ((0:Int)-3).natAbs ≤ 4 ∧ ((3:Int)-6).natAbs ≤ 4 ∧
    ¬ ((0:Int)-6).natAbs ≤ 4 := by decide

example : budget [{gain := 4, original := 5, shared := 4, error := 1},
                   {gain := -4, original := 5, shared := 6, error := 1}] = 8 := by decide
example : truth [{gain := 4, original := 5, shared := 4, error := 1},
                   {gain := -4, original := 5, shared := 6, error := 1}] = 0 := by decide

example : approximation [{gain := 4, original := 5, shared := 4, error := 1},
                   {gain := -4, original := 5, shared := 6, error := 1}] = -8 := by decide

end ECWS

#print axioms ECWS.reconstruction_bound
#print axioms ECWS.fallback_if_not_certified
#print axioms ECWS.direct_to_rep_composition
