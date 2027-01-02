import CorrelatedObservation
namespace WSGCorrelatedObservation

-- Independent link between the forward symbolic recurrence and backward
-- observation propagation in the finite integer row algebra.
theorem dot_add_vec {α} (r : Row α) (x y : Vec α) :
    dot r (fun i => x i + y i) = dot r x + dot r y := by
  induction r with
  | nil => simp [dot]
  | cons a rs ih =>
    rcases a with ⟨k,i⟩
    simp only [dot, ih, Int.mul_add]
    omega

-- For the actual time order s::ss, first pull back through the suffix,
-- then add coefficients of the first step's primitive residual.
def pullback {α β} (ss : List (Step α β)) (o : Row α) : Row α × Row β :=
  match ss with
  | [] => (o, [])
  | s :: rest =>
    let (w, b) := pullback rest o
    (compose w s.transition, compose w s.injected ++ b)

theorem pullback_sound {α β} (ss : List (Step α β)) (o : Row α) (x : Vec α) (u : Vec β) :
    dot (pullback ss o).1 x + dot (pullback ss o).2 u = dot o (trace ss x u) := by
  induction ss generalizing x with
  | nil => simp [pullback,trace,dot]
  | cons s rest ih =>
    simp only [pullback, trace]
    rw [← ih (advance s x u)]
    simp only [dot_compose, dot_append]
    unfold advance
    rw [dot_add_vec]
    omega

def backwardObservationRow {α β} [DecidableEq β] (ss : List (Step α β)) (o : Row α)
    (r : α → Row β) : Row β :=
  normalize (compose (pullback ss o).1 r ++ (pullback ss o).2)

theorem backward_exact {α β} [DecidableEq β] (ss : List (Step α β)) (o : Row α)
    (r : α → Row β) (u : Vec β) :
    dot (backwardObservationRow ss o r) u = dot o (trace ss (fun i => dot (r i) u) u) := by
  rw [backwardObservationRow, normalize_exact, dot_append, dot_compose, pullback_sound]

theorem backward_matches_forward {α β} [DecidableEq β] (ss : List (Step α β)) (o : Row α)
    (r : α → Row β) (u : Vec β) :
    dot (backwardObservationRow ss o r) u = dot (observationRow o ss r) u := by
  rw [backward_exact, observationRow_exact]

theorem backward_cap {α β} [DecidableEq β] (ss : List (Step α β)) (o : Row α)
    (r : α → Row β) (u : Vec β) (c : Caps β) (h : ∀ i, (u i).natAbs ≤ c i) :
    (dot o (trace ss (fun i => dot (r i) u) u)).natAbs ≤ cap (backwardObservationRow ss o r) c := by
  rw [← backward_exact]
  exact dot_bound _ _ _ h

#print axioms pullback_sound
#print axioms backward_exact
#print axioms backward_matches_forward
#print axioms backward_cap
#eval "BACKWARD_OBSERVATION_OK"
end WSGCorrelatedObservation
