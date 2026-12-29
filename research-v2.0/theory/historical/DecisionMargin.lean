import Std
namespace WSGDecision
/-- Conservative threshold decision from a certified interval, over integers.
An analogous ordered-field statement is used for real/rational observations. -/
theorem hear_if_lower_above (trueValue estimate cap threshold : Int)
    (lower : estimate - cap ≤ trueValue)
    (safe : threshold ≤ estimate - cap) : threshold ≤ trueValue := by omega

theorem not_hear_if_upper_below (trueValue estimate cap threshold : Int)
    (upper : trueValue ≤ estimate + cap)
    (safe : estimate + cap < threshold) : trueValue < threshold := by omega

/-- An estimate and uncertainty interval crossing the threshold cannot decide
all true values consistent with that interval. -/
theorem ambiguous_interval (estimate cap threshold : Int)
    (hl : estimate-cap < threshold) (hu : threshold ≤ estimate+cap) :
    ∃ x y : Int, estimate-cap ≤ x ∧ x ≤ estimate+cap ∧
      estimate-cap ≤ y ∧ y ≤ estimate+cap ∧ x < threshold ∧ threshold ≤ y := by
  refine ⟨estimate-cap,estimate+cap, ?_, ?_, ?_, ?_, hl, hu⟩ <;> omega

example : (4 : Int) < 5 ∧ 5 ≤ 6 := by decide
#print axioms hear_if_lower_above
#print axioms not_hear_if_upper_below
#print axioms ambiguous_interval
end WSGDecision
