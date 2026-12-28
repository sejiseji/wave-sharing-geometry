import Std

namespace AdaptivePlan

/-- Integer-scaled bounds, not measured timings or a solver proof. -/
structure Candidate where
  id : Nat
  certified : Bool
  errorBound : Nat
  peakBytes : Nat
  score : Nat
  deriving DecidableEq, Repr

def feasible (budget peak : Nat) (c : Candidate) : Prop :=
  c.certified = true ∧ c.errorBound ≤ budget ∧ c.peakBytes ≤ peak

instance (b p : Nat) (c : Candidate) : Decidable (feasible b p c) :=
  inferInstanceAs (Decidable (_ ∧ _ ∧ _))

def choose (b p : Nat) : List Candidate → Option Candidate
  | [] => none
  | c :: cs =>
      if feasible b p c then
        match choose b p cs with
        | none => some c
        | some d => if c.score ≤ d.score then some c else some d
      else choose b p cs

theorem chosen_feasible (b p : Nat) (cs : List Candidate) (x : Candidate)
    (h : choose b p cs = some x) : x ∈ cs ∧ feasible b p x := by
  induction cs generalizing x with
  | nil => simp [choose] at h
  | cons c cs ih =>
    by_cases hc : feasible b p c
    · cases he : choose b p cs with
      | none =>
        simp [choose, hc, he] at h
        subst x
        exact ⟨by simp, hc⟩
      | some d =>
        by_cases hle : c.score ≤ d.score
        · simp [choose, hc, he, hle] at h
          subst x
          exact ⟨by simp, hc⟩
        · simp [choose, hc, he, hle] at h
          subst x
          have hd := ih d he
          exact ⟨by simp [hd.1], hd.2⟩
    · simp [choose, hc] at h
      have hx := ih x h
      exact ⟨by simp [hx.1], hx.2⟩

theorem none_no_feasible (b p : Nat) (cs : List Candidate)
    (h : choose b p cs = none) : ∀ x ∈ cs, ¬ feasible b p x := by
  induction cs with
  | nil => simp
  | cons c cs ih =>
    by_cases hc : feasible b p c
    · cases he : choose b p cs with
      | none => simp [choose, hc, he] at h
      | some d =>
        by_cases hle : c.score ≤ d.score <;> simp [choose, hc, he, hle] at h
    · simp [choose, hc] at h
      intro x hx
      simp only [List.mem_cons] at hx
      rcases hx with rfl | hx
      · exact hc
      · exact ih h x hx

theorem chosen_minimal (b p : Nat) (cs : List Candidate) (x : Candidate)
    (h : choose b p cs = some x) :
    ∀ y ∈ cs, feasible b p y → x.score ≤ y.score := by
  induction cs generalizing x with
  | nil => simp [choose] at h
  | cons c cs ih =>
    intro y hy hfy
    simp only [List.mem_cons] at hy
    by_cases hc : feasible b p c
    · cases he : choose b p cs with
      | none =>
        simp [choose, hc, he] at h
        subst x
        rcases hy with rfl | hy
        · exact Nat.le_refl _
        · exact False.elim (none_no_feasible b p cs he y hy hfy)
      | some d =>
        by_cases hle : c.score ≤ d.score
        · simp [choose, hc, he, hle] at h
          subst x
          rcases hy with rfl | hy
          · exact Nat.le_refl _
          · exact Nat.le_trans hle (ih d he y hy hfy)
        · simp [choose, hc, he, hle] at h
          subst x
          rcases hy with rfl | hy
          · omega
          · exact ih d he y hy hfy
    · simp [choose, hc] at h
      rcases hy with rfl | hy
      · exact False.elim (hc hfy)
      · exact ih x h y hy hfy

/-- Bound certified by the selected mode is sufficient; no claim about how
    the model, numerical or runtime bound was computed. -/
theorem selected_error (b p : Nat) (cs : List Candidate) (x : Candidate)
    (h : choose b p cs = some x) (actualError : Nat)
    (hbound : actualError ≤ x.errorBound) : actualError ≤ b :=
  Nat.le_trans hbound (chosen_feasible b p cs x h).2.2.1

/-- If no feasible candidate, reject (not necessarily direct fallback). -/
theorem reject_if_none (b p : Nat) (cs : List Candidate)
    (h : choose b p cs = none) (x : Candidate) (hx : x ∈ cs)
    : ¬ feasible b p x := none_no_feasible b p cs h x hx

/-- A single shared solve incurs cost when any requested observation needs it.
    Pointwise fallback count can decrease without decreasing solve count. -/
def fallbackSolve (xs : List Bool) (cost : Nat) :=
  if xs.any (fun b => b) then cost else 0

example : fallbackSolve [true, true, false, false] 100 =
          fallbackSolve [false, true, false, false] 100 := by decide
example : choose 2 10
  [{id := 1, certified := false, errorBound := 0, peakBytes := 0, score := 0},
   {id := 2, certified := true, errorBound := 0, peakBytes := 12, score := 1},
   {id := 3, certified := true, errorBound := 1, peakBytes := 9, score := 5},
   {id := 4, certified := true, errorBound := 2, peakBytes := 8, score := 3}] =
   some {id := 4, certified := true, errorBound := 2, peakBytes := 8, score := 3} := by decide

end AdaptivePlan
#print axioms AdaptivePlan.chosen_feasible
#print axioms AdaptivePlan.none_no_feasible
#print axioms AdaptivePlan.chosen_minimal
