import Std
namespace WSGApproxSwitch

/-- Each row term is a signed coefficient times a deviation with an independent
coordinate bound. The integer theorem is the arithmetic core; the executable
reference uses exact rationals, not an implicit floating point theorem. -/
structure Term where
  coeff : Int
  deviation : Int
  cap : Nat

def rowValue : List Term → Int
  | [] => 0
  | a::xs => a.coeff*a.deviation + rowValue xs

def rowCap : List Term → Nat
  | [] => 0
  | a::xs => a.coeff.natAbs*a.cap + rowCap xs

theorem row_bound (xs : List Term)
    (h : ∀ a ∈ xs, a.deviation.natAbs ≤ a.cap) :
    (rowValue xs).natAbs ≤ rowCap xs := by
  induction xs with
  | nil => simp [rowValue,rowCap]
  | cons a xs ih =>
    have ha := h a (by simp)
    have ht := ih (by intro b hb; exact h b (by simp [hb]))
    simp only [rowValue,rowCap]
    apply Nat.le_trans (Int.natAbs_add_le _ _)
    rw [Int.natAbs_mul]
    exact Nat.add_le_add (Nat.mul_le_mul_left _ ha) ht

/-- Scalar version of (Rnew-M Rold)P θ + M(eold), with the affine
center handled in the decoder offset. eold = true old coordinate - estimate. -/
theorem residual_identity (rnew rold m x xbar zhat : Int) :
    rnew*x-(m*zhat+(rnew-m*rold)*xbar) =
      (rnew-m*rold)*(x-xbar)+m*(rold*x-zhat) := by
  simp only [Int.mul_sub,Int.sub_mul,Int.mul_assoc]
  omega

/-- Given the verified row decomposition, one combines residual uncertainty
P θ and transported old representation error. -/
theorem switch_row_bound
    (truth estimate : Int) (residual transport : List Term)
    (identity : truth-estimate=rowValue residual+rowValue transport)
    (hr : ∀ a ∈ residual, a.deviation.natAbs ≤ a.cap)
    (ht : ∀ a ∈ transport, a.deviation.natAbs ≤ a.cap) :
    (truth-estimate).natAbs ≤ rowCap residual+rowCap transport := by
  rw [identity]
  exact Nat.le_trans (Int.natAbs_add_le _ _)
    (Nat.add_le_add (row_bound residual hr) (row_bound transport ht))

theorem absolute_zero_exact (truth estimate : Int)
    (h : (truth-estimate).natAbs ≤ 0) : truth=estimate := by omega

/-- An unbounded deviation needs no finite cap only if its coefficient is zero.
This theorem is exact; there is no epsilon threshold. -/
theorem ignored_unbounded (x : Int) : 0*x=0 := by simp

/-- A sufficient checked tolerance gate. A loose bound may refuse an accurate
estimate; the converse is deliberately not asserted. -/
theorem tolerance_gate (truth estimate : Int) (bound tolerance : Nat)
    (h : (truth-estimate).natAbs ≤ bound)
    (accept : bound ≤ tolerance) :
    (truth-estimate).natAbs ≤ tolerance := Nat.le_trans h accept

/-- Equal-input, exactly factored scalar trajectory step: the input additive
term cancels. The finite matrix row analogue follows from row_bound. -/
theorem common_input_cancels (f z zhat j u : Int) :
    (f*z+j*u)-(f*zhat+j*u)=f*(z-zhat) := by
  rw [Int.mul_sub]
  omega

theorem exact_step_error (f z zhat j u : Int) (b : Nat)
    (h : (z-zhat).natAbs ≤ b) :
    ((f*z+j*u)-(f*zhat+j*u)).natAbs ≤ f.natAbs*b := by
  rw [common_input_cancels, Int.natAbs_mul]
  exact Nat.mul_le_mul_left _ h

/-- One-dimensional chain; signed map factors may amplify an existing error.
No assumption that each switch or evolution is contractive. -/
def run : List (Int × Int) → Int → Int
  | [], z => z
  | (f,input)::xs, z => run xs (f*z+input)

def chainCap : List (Int × Int) → Nat → Nat
  | [], b => b
  | (f,_)::xs, b => chainCap xs (f.natAbs*b)

theorem finite_chain_bound (xs : List (Int × Int)) (z zhat : Int) (b : Nat)
    (h : (z-zhat).natAbs ≤ b) :
    (run xs z-run xs zhat).natAbs ≤ chainCap xs b := by
  induction xs generalizing z zhat b with
  | nil => exact h
  | cons a xs ih =>
    rcases a with ⟨f,input⟩
    apply ih
    have he : (f*z+input-(f*zhat+input)).natAbs = (f*(z-zhat)).natAbs := by
      rw [Int.mul_sub]
      congr 1
      omega
    rw [he, Int.natAbs_mul]
    exact Nat.mul_le_mul_left _ h

/-- Integer witness to residual coefficient being meaningless without a state
deviation bound; rational scaling of residual follows in Python reference. -/
theorem no_uniform_residual_bound (b : Nat) :
    ∃ x : Int, (1*x).natAbs > b := by
  refine ⟨Int.ofNat (b+1), ?_⟩
  rw [Int.one_mul]
  change b < b+1
  exact Nat.lt_succ_self b

example : (run [(10,0),(10,0)] 1-run [(10,0),(10,0)] 0).natAbs = 100 := by decide
example : chainCap [(10,0),(10,0)] 1 = 100 := by decide

end WSGApproxSwitch
#print axioms WSGApproxSwitch.row_bound
#print axioms WSGApproxSwitch.residual_identity
#print axioms WSGApproxSwitch.switch_row_bound
#print axioms WSGApproxSwitch.finite_chain_bound
#print axioms WSGApproxSwitch.no_uniform_residual_bound
