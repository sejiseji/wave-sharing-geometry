import Std
namespace ACWS021

/-- One-off cost includes the same mandatory return fee/reservation for both
the online and offline shared routes. Ongoing reservation is per-event. -/
structure CostContract where
  setup : Nat
  exitReserve : Nat
  fixedReservation : Nat
  directPerEvent : Nat
  sharedPerEvent : Nat
  ongoingReservation : Nat
  deriving Repr

def CostContract.fixed (c : CostContract) : Nat :=
  c.setup + c.exitReserve + c.fixedReservation

def CostContract.shared (c : CostContract) : Nat :=
  c.sharedPerEvent + c.ongoingReservation

def CostContract.directCost (c : CostContract) (n : Nat) := n * c.directPerEvent

def CostContract.shareCost (c : CostContract) (n : Nat) := c.fixed + n * c.shared

def CostContract.offlineCost (c : CostContract) (n : Nat) :=
  min (c.directCost n) (c.shareCost n)

/-- Both policies are feasible and the prices are fixed and nonnegative.
If the saving is nonnegative, its amount is the direct-shared difference. -/
theorem known_break_even (c : CostContract) (n : Nat)
    (h : c.shared ≤ c.directPerEvent) :
    c.shareCost n ≤ c.directCost n ↔
    c.fixed ≤ n * (c.directPerEvent - c.shared) := by
  have hd : c.directPerEvent = c.shared + (c.directPerEvent - c.shared) := by omega
  unfold CostContract.shareCost CostContract.directCost
  rw [show n * c.directPerEvent = n * c.shared + n * (c.directPerEvent - c.shared) by
    calc
      n * c.directPerEvent = n * (c.shared + (c.directPerEvent - c.shared)) :=
        congrArg (fun x => n * x) hd
      _ = n * c.shared + n * (c.directPerEvent - c.shared) := Nat.mul_add ..]
  omega

theorem direct_no_saving (c : CostContract) (n : Nat)
    (h : c.directPerEvent ≤ c.shared) :
    c.directCost n ≤ c.shareCost n := by
  have hh := Nat.mul_le_mul_left n h
  unfold CostContract.shareCost CostContract.directCost
  omega

/-- For any actual prefix rented before the first (and only) buy, its
nonnegative saving is sunk excess cost. Starting shared immediately is never
worse than that one-time switch. Direct-only is the other offline choice. -/
def delayedBuyCost (base fixedCost prefixExtra : Nat) : Nat :=
  base + fixedCost + prefixExtra

theorem offline_min_le_delayed (base fixedCost totalSaving prefixExtra : Nat) :
    base + min totalSaving fixedCost ≤ delayedBuyCost base fixedCost prefixExtra := by
  have h := Nat.min_le_right totalSaving fixedCost
  unfold delayedBuyCost
  omega

theorem offline_min_le_direct (base fixedCost totalSaving : Nat) :
    base + min totalSaving fixedCost ≤ base + totalSaving := by
  have h := Nat.min_le_left totalSaving fixedCost
  omega

/-- Each list element is the nonnegative differential d_i-s_i known BEFORE
that event is served. sunk is excess already paid before buying. Purchase
before current event iff sunk + saving >= fixed cost. At purchase pay K once;
then the shared base is paid for all remaining events. No reversal. -/
def onlineExtra (fixedCost : Nat) : Nat → List Nat → Nat
  | sunk, [] => sunk
  | sunk, saving :: rest =>
    if fixedCost ≤ sunk + saving then sunk + fixedCost
    else onlineExtra fixedCost (sunk + saving) rest

def onlineCost (base fixedCost : Nat) (savings : List Nat) : Nat :=
  base + onlineExtra fixedCost 0 savings

def offlineCost (base fixedCost : Nat) (savings : List Nat) : Nat :=
  base + min savings.sum fixedCost

theorem no_buy_before_break_even (fixedCost sunk : Nat) (savings : List Nat)
    (h : sunk + savings.sum < fixedCost) :
    onlineExtra fixedCost sunk savings = sunk + savings.sum := by
  induction savings generalizing sunk with
  | nil => simp [onlineExtra]
  | cons s rest ih =>
    have hsum : sunk + s + rest.sum < fixedCost := by
      simp [List.sum_cons] at h
      omega
    have hn : ¬ fixedCost ≤ sunk + s := by omega
    simp only [onlineExtra, if_neg hn, List.sum_cons]
    rw [ih (sunk + s) hsum]
    omega

/-- If all previous rental excess is at most K, the algorithm's final excess
is at most 2K. The recursive non-buy branch establishes sunk' < K. -/
theorem online_excess_bound (fixedCost sunk : Nat) (savings : List Nat)
    (h : sunk ≤ fixedCost) :
    onlineExtra fixedCost sunk savings ≤ 2 * fixedCost := by
  induction savings generalizing sunk with
  | nil => simp [onlineExtra]; omega
  | cons s rest ih =>
    by_cases hb : fixedCost ≤ sunk + s
    · simp [onlineExtra,hb]; omega
    · simp only [onlineExtra, if_neg hb]
      exact ih (sunk+s) (by omega)

/-- Offline lower bound also holds for the actually executed one-time policy. -/
theorem online_excess_lower (fixedCost sunk : Nat) (savings : List Nat) :
    min (sunk + savings.sum) fixedCost ≤ onlineExtra fixedCost sunk savings := by
  induction savings generalizing sunk with
  | nil => simpa [onlineExtra] using Nat.min_le_left sunk fixedCost
  | cons s rest ih =>
    by_cases hb : fixedCost ≤ sunk + s
    · simp only [onlineExtra, if_pos hb, List.sum_cons]
      have h := Nat.min_le_right (sunk + (s + rest.sum)) fixedCost
      omega
    · simp only [onlineExtra, if_neg hb, List.sum_cons]
      simpa [Nat.add_assoc] using ih (sunk+s)

/-- Deterministic 2 upper bound on TOTAL cost, with the nonnegative shared
base included on both sides, not merely on the differential. This is the
classic rent-or-buy bound in the restricted feasible one-switch model. -/
theorem online_two_competitive (base fixedCost : Nat) (savings : List Nat) :
    onlineCost base fixedCost savings ≤ 2 * offlineCost base fixedCost savings := by
  by_cases hh : savings.sum < fixedCost
  · have hn := no_buy_before_break_even fixedCost 0 savings (by simpa using hh)
    have hm : min savings.sum fixedCost = savings.sum := Nat.min_eq_left (by omega)
    unfold onlineCost offlineCost
    rw [hn,hm]
    omega
  · have hb := online_excess_bound fixedCost 0 savings (by omega)
    have hm : min savings.sum fixedCost = fixedCost := Nat.min_eq_right (by omega)
    unfold onlineCost offlineCost
    rw [hm]
    omega

theorem online_not_better_than_offline (base fixedCost : Nat) (savings : List Nat) :
    offlineCost base fixedCost savings ≤ onlineCost base fixedCost savings := by
  have h := online_excess_lower fixedCost 0 savings
  unfold onlineCost offlineCost
  simp at h
  omega

/-- Zero horizon charges no buy, even if K=0. If fixed cost is zero, the first
request triggers an immediate free buy. -/
theorem empty_horizon (base fixedCost : Nat) : onlineCost base fixedCost [] = base := by
  simp [onlineCost,onlineExtra]
theorem free_setup (base : Nat) (savings : List Nat) : onlineCost base 0 savings = base := by
  cases savings <;> simp [onlineCost,onlineExtra]

/-- A positive finite purchase count is characterized by these strict/weak
boundaries. This avoids division or off-by-one assumptions in the theorem. -/
def isFirstPurchaseEvent (fixedCost saving k : Nat) : Prop :=
  0 < k ∧ (k - 1) * saving < fixedCost ∧ fixedCost ≤ k * saving

/-- For strictly positive constants, ceil(K/Δ) using (K-1)/Δ+1 avoids
intermediate overflow in bounded-machine implementations. -/
def firstPurchaseEvent (fixedCost saving : Nat) := (fixedCost-1)/saving+1

theorem threshold_is_first (fixedCost saving : Nat)
    (hk : 0 < fixedCost) (hs : 0 < saving) :
    isFirstPurchaseEvent fixedCost saving (firstPurchaseEvent fixedCost saving) := by
  have hlo := Nat.div_mul_le_self (fixedCost-1) saving
  have hup : fixedCost-1 < ((fixedCost-1)/saving+1)*saving :=
    (Nat.div_lt_iff_lt_mul hs).mp (Nat.lt_succ_self _)
  unfold isFirstPurchaseEvent firstPurchaseEvent
  constructor
  · exact Nat.succ_pos _
  constructor
  · simp only [Nat.add_sub_cancel]
    omega
  · omega

-- Scope counterexamples represented as literal costs, not theorem failures.
-- Forget mandatory return of 50 while estimating gives 4+2*2 versus 2*10;
-- true shared cost 58 is greater than 20.
example (c : CostContract) (h : c.setup=4 ∧ c.exitReserve=50 ∧ c.fixedReservation=0 ∧
    c.directPerEvent=10 ∧ c.sharedPerEvent=2 ∧ c.ongoingReservation=0) :
    c.directCost 2 < c.shareCost 2 := by
  unfold CostContract.directCost CostContract.shareCost CostContract.fixed CostContract.shared
  rcases h with ⟨h1,h2,h3,h4,h5,h6⟩
  simp [h1,h2,h3,h4,h5,h6]

-- The second event can become more expensive shared than direct after a purchase;
-- negative savings are outside this model and its guarantee.
example (futureShared : Nat) (h : 1 < futureShared) :
    2 * (1 + 0) < 1 + futureShared := by omega

end ACWS021
#print axioms ACWS021.known_break_even
#print axioms ACWS021.direct_no_saving
#print axioms ACWS021.offline_min_le_delayed
#print axioms ACWS021.no_buy_before_break_even
#print axioms ACWS021.online_excess_bound
#print axioms ACWS021.online_excess_lower
#print axioms ACWS021.online_two_competitive
#print axioms ACWS021.online_not_better_than_offline
#print axioms ACWS021.threshold_is_first
