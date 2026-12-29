import Std
namespace PMWS022

def extra (K T : Nat) : Nat → List Nat → Nat
  | r, [] => r
  | r, s :: ss => if T ≤ r+s then r+K else extra K T (r+s) ss

def cost (b K T : Nat) (ds : List Nat) := b + extra K T 0 ds
def opt (b K : Nat) (ds : List Nat) := b + min ds.sum K
def early (K m : Nat) := if K=0 then 0 else (K-1)/m + 1
def late (K m : Nat) := m*K

theorem no_buy (K T r : Nat) (ds : List Nat) (h : r+ds.sum<T) :
    extra K T r ds = r+ds.sum := by
  induction ds generalizing r with
  | nil => simp [extra]
  | cons s ss ih =>
    simp only [List.sum_cons] at h
    have h' : ¬ T ≤ r+s := by omega
    simp only [extra,if_neg h',List.sum_cons]
    rw [ih (r+s) (by omega)]
    omega

theorem extra_bound (K T r : Nat) (ds : List Nat) (hr : r<T) :
    extra K T r ds ≤ K+(T-1) := by
  induction ds generalizing r with
  | nil => simp [extra]; omega
  | cons s ss ih =>
    by_cases h : T ≤ r+s
    · simp [extra,h]; omega
    · simpa only [extra,if_neg h] using ih (r+s) (by omega)

theorem early_spec (K m : Nat) (hk : 0<K) (hm : 0<m) :
    0 < early K m ∧ early K m ≤ K ∧
    m*(early K m-1) < K ∧ K ≤ m*early K m := by
  have hlo : ((K-1)/m)*m ≤ K-1 := Nat.div_mul_le_self .. 
  have hup : K-1 < ((K-1)/m+1)*m :=
    (Nat.div_lt_iff_lt_mul hm).mp (Nat.lt_succ_self _)
  have hd : (K-1)/m ≤ K-1 := Nat.div_le_self ..
  unfold early
  rw [if_neg (by omega)]
  constructor
  · exact Nat.succ_pos _
  constructor
  · calc
      (K-1)/m+1 ≤ K-1+1 := Nat.add_le_add_right hd 1
      _ = K := Nat.sub_add_cancel (by omega)
  constructor
  · rw [Nat.add_sub_cancel, Nat.mul_comm]; omega
  · rw [Nat.mul_comm]; omega

theorem early_robust (b K m : Nat) (ds : List Nat) (hk : 0<K) (hm : 0<m) :
    cost b K (early K m) ds ≤ (m+1)*opt b K ds := by
  obtain ⟨hp,hle,_,hk'⟩ := early_spec K m hk hm
  by_cases hs : ds.sum < early K m
  · have hn := no_buy K (early K m) 0 ds (by simpa using hs)
    have hmin : min ds.sum K = ds.sum := Nat.min_eq_left (by omega)
    unfold cost opt
    rw [hn,hmin]
    simp only [Nat.zero_add,Nat.add_mul,Nat.one_mul]
    omega
  · have he := extra_bound K (early K m) 0 ds hp
    have hmin : early K m ≤ min ds.sum K := Nat.le_min.mpr ⟨by omega,hle⟩
    have hmul := Nat.mul_le_mul_left (m+1) hmin
    rw [Nat.add_mul,Nat.one_mul] at hmul
    unfold cost opt
    rw [Nat.mul_add,Nat.add_mul,Nat.one_mul]
    omega

theorem early_consistent (b K m : Nat) (ds : List Nat) (hk : 0<K)
    (hm : 0<m) (hs : K≤ds.sum) :
    m*cost b K (early K m) ds ≤ (m+1)*opt b K ds := by
  obtain ⟨hp,_,hl,_⟩ := early_spec K m hk hm
  have he := extra_bound K (early K m) 0 ds hp
  have hmul := Nat.mul_le_mul_left m he
  rw [Nat.mul_add] at hmul
  unfold cost opt
  rw [Nat.min_eq_right hs,Nat.mul_add,Nat.mul_add,Nat.add_mul,Nat.one_mul,Nat.add_mul,Nat.one_mul]
  omega

theorem late_ge (K m : Nat) (hm : 0<m) : K≤late K m := by
  unfold late
  simpa using Nat.mul_le_mul_right K (show 1≤m by omega)

theorem late_consistent (b K m : Nat) (ds : List Nat) (hm : 0<m)
    (hs : ds.sum<K) : cost b K (late K m) ds = opt b K ds := by
  have ht := late_ge K m hm
  have hn := no_buy K (late K m) 0 ds (by simp; omega)
  unfold cost opt
  rw [hn,Nat.zero_add,Nat.min_eq_left (by omega)]

theorem late_robust (b K m : Nat) (ds : List Nat) (hk : 0<K) (hm : 0<m) :
    cost b K (late K m) ds ≤ (m+1)*opt b K ds := by
  by_cases hs : ds.sum<K
  · rw [late_consistent b K m ds hm hs,Nat.add_mul,Nat.one_mul]
    omega
  · have ht := late_ge K m hm
    have he := extra_bound K (late K m) 0 ds (by omega)
    unfold cost opt late at *
    rw [Nat.min_eq_right (by omega),Nat.mul_add,Nat.add_mul,Nat.one_mul,Nat.add_mul,Nat.one_mul]
    omega

theorem free_setup (b m : Nat) (ds : List Nat) :
    cost b 0 (early 0 m) ds = opt b 0 ds ∧ cost b 0 (late 0 m) ds = opt b 0 ds := by
  cases ds <;> simp [cost,opt,early,late,extra]

theorem empty (b K T : Nat) : cost b K T [] = opt b K [] := by
  simp [cost,opt,extra]

/-- Cost-only Boolean forecast, chosen once before the unknown horizon. -/
def threshold (K m : Nat) (predBuy : Bool) :=
  if predBuy then early K m else late K m

def correct (K : Nat) (ds : List Nat) (predBuy : Bool) : Prop :=
  if predBuy then K ≤ ds.sum else ds.sum < K

theorem robust (b K m : Nat) (ds : List Nat) (predBuy : Bool)
    (hm : 0 < m) :
    cost b K (threshold K m predBuy) ds ≤ (m+1)*opt b K ds := by
  by_cases hk : K=0
  · subst K
    have h := free_setup b m ds
    cases predBuy <;> simp only [threshold,Bool.false_eq_true,if_false,if_true]
    · rw [h.2,Nat.add_mul,Nat.one_mul]; omega
    · rw [h.1,Nat.add_mul,Nat.one_mul]; omega
  · cases predBuy
    · simpa [threshold] using late_robust b K m ds (by omega) hm
    · simpa [threshold] using early_robust b K m ds (by omega) hm

theorem consistent (b K m : Nat) (ds : List Nat) (predBuy : Bool)
    (hm : 0 < m) (hc : correct K ds predBuy) :
    m*cost b K (threshold K m predBuy) ds ≤ (m+1)*opt b K ds := by
  by_cases hk : K=0
  · subst K
    have h := free_setup b m ds
    cases predBuy <;> simp only [threshold,Bool.false_eq_true,if_false,if_true]
    · rw [h.2,Nat.add_mul,Nat.one_mul]; omega
    · rw [h.1,Nat.add_mul,Nat.one_mul]; omega
  · cases predBuy
    · have hn := late_consistent b K m ds hm (by simpa [correct] using hc)
      simp only [threshold,Bool.false_eq_true,if_false,hn,Nat.add_mul,Nat.one_mul]
      omega
    · simpa [threshold] using early_consistent b K m ds (by omega) hm (by simpa [correct] using hc)

theorem lower (K T r : Nat) (ds : List Nat) :
    min (r+ds.sum) K ≤ extra K T r ds := by
  induction ds generalizing r with
  | nil => simpa [extra] using Nat.min_le_left r K
  | cons s ss ih =>
    by_cases h : T ≤ r+s
    · simp only [extra,if_pos h]
      have hh := Nat.min_le_right (r+(s::ss).sum) K
      omega
    · simpa [extra,h,Nat.add_assoc] using ih (r+s)

theorem offline_lower (b K T : Nat) (ds : List Nat) :
    opt b K ds ≤ cost b K T ds := by
  have h := lower K T 0 ds
  simp [opt,cost] at *
  exact h

end PMWS022
#print axioms PMWS022.early_spec
#print axioms PMWS022.early_robust
#print axioms PMWS022.early_consistent
#print axioms PMWS022.late_consistent
#print axioms PMWS022.late_robust
#print axioms PMWS022.free_setup

#print axioms PMWS022.robust
#print axioms PMWS022.consistent
#print axioms PMWS022.offline_lower
