import Std

namespace WaveSharing

/-- One finite history, extended by zero before and after its support.
    Int is used for time and amplitude; no machine overflow is modeled. -/
def zeroExtend (onset : Int) (trace : List Int) (t : Int) : Int :=
  if t < onset then 0 else (trace[(t - onset).toNat]?).getD 0

theorem causal_zero (onset t : Int) (trace : List Int) (h : t < onset) :
    zeroExtend onset trace t = 0 := by
  simp [zeroExtend, h]

theorem trailing_zero (onset t : Int) (trace : List Int)
    (h₁ : onset ≤ t) (h₂ : trace.length ≤ (t - onset).toNat) :
    zeroExtend onset trace t = 0 := by
  have hn : ¬ t < onset := by omega
  simp [zeroExtend, hn, List.getElem?_eq_none h₂]

structure Path where
  delay : Nat
  gain : Int
  deriving DecidableEq, Repr

def Path.read (p : Path) (f : Int → Int) (t : Int) : Int :=
  p.gain * f (t - (p.delay : Int))

def Path.serial (a b : Path) : Path :=
  ⟨a.delay + b.delay, a.gain * b.gain⟩

theorem delayed_causal_zero (p : Path) (onset t : Int) (trace : List Int)
    (h : t < onset + (p.delay : Int)) :
    p.read (zeroExtend onset trace) t = 0 := by
  have h' : t - (p.delay : Int) < onset := by omega
  simp [Path.read, causal_zero _ _ _ h']

theorem serial_read (a b : Path) (f : Int → Int) (t : Int) :
    (a.serial b).read f t = b.read (a.read f) t := by
  have hd : t - ((a.delay + b.delay : Nat) : Int) =
      t - (b.delay : Int) - (a.delay : Int) := by omega
  simp only [Path.serial, Path.read, hd]
  ac_rfl

theorem serial_assoc (a b c : Path) :
    (a.serial b).serial c = a.serial (b.serial c) := by
  cases a; cases b; cases c
  simp [Path.serial, Nat.add_assoc, Int.mul_assoc]

/-- Infinite, uniform 1D lattice with one site per tick. This is NOT
    a theorem for arbitrary speed, boundaries, nonlinear waves or 2D/3D. -/
def traveling (f g : Int → Int) (x t : Int) : Int :=
  f (t - x) + g (t + x)

theorem discrete_wave (f g : Int → Int) (x t : Int) :
    traveling f g x (t+1) + traveling f g x (t-1) =
    traveling f g (x-1) t + traveling f g (x+1) t := by
  unfold traveling
  have a : t + 1 - x = t - (x - 1) := by omega
  have b : t + 1 + x = t + (x + 1) := by omega
  have c : t - 1 - x = t - (x + 1) := by omega
  have d : t - 1 + x = t + (x - 1) := by omega
  rw [a,b,c,d]
  ac_rfl

/-- Two branches can read the same finite label, or have independent copies.
    The synchronization embedding is explicit (the diagonal), not inferred
    from observations or from equality of the currently selected value. -/
def independent (a b : Fin q) : Fin q × Fin q := (a,b)
def synchronize (a : Fin q) : Fin q × Fin q := (a,a)
def sharedObservation (f g : Fin q → Int) (a : Fin q) : Int × Int := (f a, g a)
def splitObservation (f g : Fin q → Int) (p : Fin q × Fin q) : Int × Int :=
  (f p.1, g p.2)

theorem split_same_initial (f g : Fin q → Int) (a : Fin q) :
    splitObservation f g (synchronize a) = sharedObservation f g a := rfl

theorem diagonal_injective (a b : Fin q) (h : synchronize a = synchronize b) :
    a = b := by
  exact congrArg Prod.fst h

theorem synchronization_excludes_off_diagonal (a b : Fin q) (h : a ≠ b) :
    ∀ c : Fin q, synchronize c ≠ independent a b := by
  intro c hc
  have ha : c = a := congrArg Prod.fst hc
  have hb : c = b := congrArg Prod.snd hc
  exact h (ha.symm.trans hb)

/-- A concrete witness that equal decoded observations need not imply label
    identity. Constant observation maps can erase the distinction. -/
theorem same_observation_not_identity :
    ∃ a b : Fin 2, a ≠ b ∧
      sharedObservation (fun _ => 0) (fun _ => 0) a =
      sharedObservation (fun _ => 0) (fun _ => 0) b := by
  exact ⟨0,1,by decide,rfl⟩

def maxList : List Nat → Nat
  | [] => 0
  | a::as => max a (maxList as)

theorem mem_le_maxList (xs : List Nat) (x : Nat) (h : x ∈ xs) :
    x ≤ maxList xs := by
  induction xs with
  | nil => simp at h
  | cons a as ih =>
    simp only [List.mem_cons] at h
    simp only [maxList]
    rcases h with rfl | h
    · exact Nat.le_max_left _ _
    · exact Nat.le_trans (ih h) (Nat.le_max_right _ _)

theorem maxList_le_of_all (xs : List Nat) (n : Nat)
    (h : ∀ x, x ∈ xs → x ≤ n) : maxList xs ≤ n := by
  induction xs with
  | nil => simp [maxList]
  | cons a as ih =>
    simp only [maxList, Nat.max_le]
    exact ⟨h a (by simp), ih (fun x hx => h x (by simp [hx]))⟩

/-- Maximum pairwise distance, 0 for empty supports. Works for arbitrary
    nonnegative pairwise distance functions, including the two declared
    metrics below. Restriction is support inclusion, not split or merge. -/
def pairDistances (dist : α → α → Nat) (xs : List α) : List Nat :=
  xs.flatMap (fun a => xs.map (dist a))
def diameter (dist : α → α → Nat) (xs : List α) : Nat :=
  maxList (pairDistances dist xs)

theorem diameter_mono (dist : α → α → Nat) (xs ys : List α)
    (h : ∀ x, x ∈ xs → x ∈ ys) :
    diameter dist xs ≤ diameter dist ys := by
  apply maxList_le_of_all
  intro v hv
  simp only [pairDistances, List.mem_flatMap, List.mem_map] at hv
  obtain ⟨a,ha,b,hb,rfl⟩ := hv
  apply mem_le_maxList
  simp only [pairDistances, List.mem_flatMap, List.mem_map]
  exact ⟨a,h a ha,b,h b hb,rfl⟩

structure Binding where
  x : Int
  delay : Nat

def spatialDistance (a b : Binding) : Nat := (a.x - b.x).natAbs
def spacetimeDistance (vRef : Nat) (a b : Binding) : Nat :=
  spatialDistance a b + vRef * ((a.delay : Int) - b.delay).natAbs

def supportCost (dist : α → α → Nat) (bits : Nat) (xs : List α) : Nat :=
  diameter dist xs * bits

theorem supportCost_mono (dist : α → α → Nat) (bits : Nat) (xs ys : List α)
    (h : ∀ x, x ∈ xs → x ∈ ys) :
    supportCost dist bits xs ≤ supportCost dist bits ys := by
  exact Nat.mul_le_mul_right bits (diameter_mono dist xs ys h)

theorem Gx_restriction (bits : Nat) (xs ys : List Binding)
    (h : ∀ x, x ∈ xs → x ∈ ys) :
    supportCost spatialDistance bits xs ≤ supportCost spatialDistance bits ys :=
  supportCost_mono spatialDistance bits xs ys h

theorem Gxt_restriction (bits vRef : Nat) (xs ys : List Binding)
    (h : ∀ x, x ∈ xs → x ∈ ys) :
    supportCost (spacetimeDistance vRef) bits xs ≤
      supportCost (spacetimeDistance vRef) bits ys :=
  supportCost_mono (spacetimeDistance vRef) bits xs ys h

/-- The rotated-coordinate identity used by the Rust Gxt optimization.
    This is an identity of integer distances, not a speed/physics claim. -/
theorem abs_add_sub_max (a b : Int) :
    a.natAbs + b.natAbs = max (a+b).natAbs (a-b).natAbs := by
  have upper₁ := Int.natAbs_add_le a b
  have upper₂ := Int.natAbs_sub_le a b
  apply Nat.le_antisymm _ (Nat.max_le.mpr ⟨upper₁,upper₂⟩)
  have hneg (z : Int) (hz : z ≤ 0) : (z.natAbs : Int) = -z := by
    calc
      (z.natAbs : Int) = ((-z).natAbs : Int) := by simp
      _ = -z := Int.natAbs_of_nonneg (by omega)
  by_cases ha : 0 ≤ a
  · by_cases hb : 0 ≤ b
    · have ha' := Int.natAbs_of_nonneg ha
      have hb' := Int.natAbs_of_nonneg hb
      have hab := Int.natAbs_of_nonneg (show 0 ≤ a+b by omega)
      have h : a.natAbs + b.natAbs = (a+b).natAbs := by omega
      rw [h]
      exact Nat.le_max_left _ _
    · have ha' := Int.natAbs_of_nonneg ha
      have hb' := hneg b (by omega)
      have hab := Int.natAbs_of_nonneg (show 0 ≤ a-b by omega)
      have h : a.natAbs + b.natAbs = (a-b).natAbs := by omega
      rw [h]
      exact Nat.le_max_right _ _
  · by_cases hb : 0 ≤ b
    · have ha' := hneg a (by omega)
      have hb' := Int.natAbs_of_nonneg hb
      have hab := hneg (a-b) (by omega)
      have h : a.natAbs + b.natAbs = (a-b).natAbs := by omega
      rw [h]
      exact Nat.le_max_right _ _
    · have ha' := hneg a (by omega)
      have hb' := hneg b (by omega)
      have hab := hneg (a+b) (by omega)
      have h : a.natAbs + b.natAbs = (a+b).natAbs := by omega
      rw [h]
      exact Nat.le_max_left _ _

end WaveSharing

#print axioms WaveSharing.causal_zero
#print axioms WaveSharing.trailing_zero
#print axioms WaveSharing.delayed_causal_zero
#print axioms WaveSharing.serial_read
#print axioms WaveSharing.serial_assoc
#print axioms WaveSharing.discrete_wave
#print axioms WaveSharing.split_same_initial
#print axioms WaveSharing.diagonal_injective
#print axioms WaveSharing.synchronization_excludes_off_diagonal
#print axioms WaveSharing.same_observation_not_identity
#print axioms WaveSharing.Gx_restriction
#print axioms WaveSharing.Gxt_restriction
#print axioms WaveSharing.abs_add_sub_max
