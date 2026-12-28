import Std

namespace TemporalDelivery
-- Unit-tick contacts, waiting allowed. Positive integral durations can be
-- represented by intermediate transit states, but that reduction is not proved here.
inductive Reach (edge : Nat → Nat → Nat → Prop) (source : Nat) : Nat → Nat → Prop where
  | start : Reach edge source 0 source
  | wait {t v : Nat} : Reach edge source t v → Reach edge source (t+1) v
  | send {t u v : Nat} : Reach edge source t u → edge t u v → Reach edge source (t+1) v

def support (edge : Nat → Nat → Nat → Prop) (source : Nat) : Nat → Nat → Prop
  | 0, v => v = source
  | t+1, v => support edge source t v ∨ ∃ u, support edge source t u ∧ edge t u v

theorem reach_implies_support {edge : Nat → Nat → Nat → Prop} {source t v : Nat}
    (h : Reach edge source t v) : support edge source t v := by
  induction h with
  | start => rfl
  | wait h ih => exact Or.inl ih
  | send h he ih => exact Or.inr ⟨_, ih, he⟩

theorem support_implies_reach {edge : Nat → Nat → Nat → Prop} {source t v : Nat}
    (h : support edge source t v) : Reach edge source t v := by
  induction t generalizing v with
  | zero =>
    change v = source at h
    subst v
    exact Reach.start
  | succ t ih =>
    change support edge source t v ∨ ∃ u, support edge source t u ∧ edge t u v at h
    rcases h with h | ⟨u, hu, he⟩
    · exact Reach.wait (ih h)
    · exact Reach.send (ih hu) he

theorem support_exact {edge : Nat → Nat → Nat → Prop} {source t v : Nat} :
    support edge source t v ↔ Reach edge source t v :=
  ⟨support_implies_reach, reach_implies_support⟩

-- No claim about aggregate capacity, queueing, reliability, or route optimality.
#print axioms support_exact
end TemporalDelivery
