import Std

namespace WSGPlanner

/-- Abstract finite path selection. The predicate "admitted" is supplied by
the upstream certificate verifier, not proved here. Cost is a natural number. -/
structure Candidate where
  id : Nat
  cost : Nat
  admitted : Bool
  deriving DecidableEq, Repr

def best : List Candidate → Option Candidate
  | [] => none
  | c :: cs =>
    if c.admitted then
      match best cs with
      | none => some c
      | some q => if c.cost ≤ q.cost then some c else some q
    else best cs

theorem best_member_admitted (xs : List Candidate) (p : Candidate)
    (h : best xs = some p) : p ∈ xs ∧ p.admitted = true := by
  induction xs with
  | nil => simp [best] at h
  | cons c cs ih =>
    by_cases hc : c.admitted = true
    · cases hbest : best cs with
      | none =>
        simp [best, hc, hbest] at h
        subst p
        exact ⟨by simp, hc⟩
      | some q =>
        by_cases hcost : c.cost ≤ q.cost
        · simp [best, hc, hbest, hcost] at h
          subst p
          exact ⟨by simp, hc⟩
        · simp [best, hc, hbest, hcost] at h
          subst p
          have hq := ih hbest
          exact ⟨by simp [hq.1], hq.2⟩
    · have hf : c.admitted = false := by cases he : c.admitted <;> simp_all
      simp [best, hf] at h
      have hq := ih h
      exact ⟨by simp [hq.1], hq.2⟩

theorem best_none_iff (xs : List Candidate) :
    best xs = none ↔ ∀ q ∈ xs, q.admitted = false := by
  induction xs with
  | nil => simp [best]
  | cons c cs ih =>
    by_cases hc : c.admitted = true
    · cases hbest : best cs with
      | none => simp [best, hc, hbest]
      | some q =>
        by_cases hcost : c.cost ≤ q.cost
        · simp [best, hc, hbest, hcost]
        · simp [best, hc, hbest, hcost]
    · have hf : c.admitted = false := by cases he : c.admitted <;> simp_all
      simp [best, hf, ih]

theorem best_minimal (xs : List Candidate) (p : Candidate)
    (h : best xs = some p) (q : Candidate) (hq : q ∈ xs)
    (ha : q.admitted = true) : p.cost ≤ q.cost := by
  induction xs generalizing p with
  | nil => simp at hq
  | cons c cs ih =>
    by_cases hc : c.admitted = true
    · cases ht : best cs with
      | none =>
        simp [best, hc, ht] at h
        subst p
        rcases List.mem_cons.mp hq with heq | hmem
        · subst q; exact Nat.le_refl _
        · have hf := (best_none_iff cs).mp ht q hmem
          simp [ha] at hf
      | some r =>
        by_cases hcost : c.cost ≤ r.cost
        · simp [best, hc, ht, hcost] at h
          subst p
          rcases List.mem_cons.mp hq with heq | hmem
          · subst q; exact Nat.le_refl _
          · exact Nat.le_trans hcost (ih r ht hmem)
        · simp [best, hc, ht, hcost] at h
          subst p
          rcases List.mem_cons.mp hq with heq | hmem
          · subst q; omega
          · exact ih r ht hmem
    · have hf : c.admitted = false := by cases he : c.admitted <;> simp_all
      simp [best, hf] at h
      rcases List.mem_cons.mp hq with heq | hmem
      · subst q; simp [ha] at hf
      · exact ih p h hmem

example : best [⟨0, 1, false⟩, ⟨1, 10, true⟩, ⟨2, 7, true⟩] = some ⟨2,7,true⟩ := by decide
example : best [⟨0, 1, false⟩] = none := by decide

#print axioms best_member_admitted
#print axioms best_none_iff
#print axioms best_minimal
end WSGPlanner
