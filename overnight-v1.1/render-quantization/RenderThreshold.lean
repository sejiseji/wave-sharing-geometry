import Std
namespace RenderThreshold

/-- Integer-scaled interval for a finite-difference numerator. Scale/positive
division and floating-point implementation are deliberately not modeled. -/
theorem difference_interval (a b a' b' ea eb : Int)
    (ha0 : a-ea ≤ a') (ha1 : a' ≤ a+ea)
    (hb0 : b-eb ≤ b') (hb1 : b' ≤ b+eb) :
    (a-b)-(ea+eb) ≤ a'-b' ∧ a'-b' ≤ (a-b)+(ea+eb) := by
  omega

/-- The threshold uses an upper-bin-at-equality convention. -/
def upper (τ x : Int) : Bool := decide (τ ≤ x)

/-- A closed interval is guaranteed to stay on one side of a threshold
when its upper endpoint is strictly below or lower endpoint at/above it. -/
theorem threshold_interval (τ lo hi x y : Int)
    (hx0 : lo ≤ x) (hx1 : x ≤ hi)
    (hy0 : lo ≤ y) (hy1 : y ≤ hi)
    (h : hi < τ ∨ τ ≤ lo) :
    upper τ x = upper τ y := by
  rcases h with h|h
  · have hnx : ¬ τ ≤ x := by omega
    have hny : ¬ τ ≤ y := by omega
    simp [upper,hnx,hny]
  · have hpx : τ ≤ x := by omega
    have hpy : τ ≤ y := by omega
    simp [upper,hpx,hpy]

/-- A palette mask is a list of threshold outcomes; counting true bits is
equivalent to a palette index for an ordered threshold list. -/
def paletteMask (thresholds : List Int) (x : Int) : List Bool :=
  thresholds.map (fun τ => upper τ x)

theorem palette_interval (thresholds : List Int) (lo hi x y : Int)
    (hx0 : lo ≤ x) (hx1 : x ≤ hi)
    (hy0 : lo ≤ y) (hy1 : y ≤ hi)
    (h : ∀ τ ∈ thresholds, hi < τ ∨ τ ≤ lo) :
    paletteMask thresholds x = paletteMask thresholds y := by
  induction thresholds with
  | nil => rfl
  | cons τ rest ih =>
    have hc := threshold_interval τ lo hi x y hx0 hx1 hy0 hy1 (h τ (by simp))
    have hrest : ∀ t ∈ rest, hi < t ∨ t ≤ lo := by
      intro t ht
      exact h t (by simp [ht])
    change upper τ x :: paletteMask rest x = upper τ y :: paletteMask rest y
    rw [hc, ih hrest]

/-- The usual strict-margin test yields the endpoint condition: if the
approximation is more than e from threshold, any y in [x-e,x+e] agrees. -/
theorem threshold_strict_margin (τ x y e : Int)
    (hy0 : x-e ≤ y) (hy1 : y ≤ x+e)
    (he : 0 ≤ e)
    (hm : x+e < τ ∨ τ < x-e) :
    upper τ x = upper τ y := by
  have hx0 : x-e ≤ x := by omega
  have hx1 : x ≤ x+e := by omega
  have h : x+e < τ ∨ τ ≤ x-e := by omega
  exact threshold_interval τ (x-e) (x+e) x y hx0 hx1 hy0 hy1 h

/-- At an exact tie the upper-bin convention matters: the margin ε
with equality on the upper endpoint is not sufficient. -/
theorem equality_margin_counterexample : upper 10 9 ≠ upper 10 10 := by decide

#print axioms difference_interval
#print axioms threshold_interval
#print axioms palette_interval
#print axioms threshold_strict_margin
#print axioms equality_margin_counterexample
end RenderThreshold
