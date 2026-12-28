import Std

namespace WaveDiffraction

/-- Finite graph sites can use any fixed four-neighbour lookup; replacing
    blocked neighbours by the current cell is the model's Neumann closure.
    The exact proof is algebraic over integers with arbitrary coefficients,
    not a proof of Float64 rounding or the actual physical continuum. -/
abbrev Field (α : Type) := α → Int

structure Neighbors (α : Type) where
  a : α → α
  b : α → α
  c : α → α
  d : α → α

def add (u v : Field α) : Field α := fun x => u x + v x
def zero : Field α := fun _ => 0
def scale (g : Int) (u : Field α) : Field α := fun x => g * u x

def lap (n : Neighbors α) (u : Field α) : Field α :=
  fun x => u (n.a x)+u (n.b x)+u (n.c x)+u (n.d x)-4*u x

theorem lap_add (n : Neighbors α) (u v : Field α) :
    lap n (add u v) = add (lap n u) (lap n v) := by
  funext x
  simp only [lap, add, Int.mul_add]
  omega

theorem lap_scale (n : Neighbors α) (u : Field α) (g : Int) :
    lap n (scale g u) = scale g (lap n u) := by
  funext x
  simp only [lap, scale, Int.mul_add, Int.mul_sub]
  rw [Int.mul_left_comm 4 g]

theorem lap_zero (n : Neighbors α) : lap n zero = zero := by
  funext x
  simp [lap, zero]

def lap2 (n : Neighbors α) (u : Field α) : Field α := lap n (lap n u)

theorem lap2_add (n : Neighbors α) (u v : Field α) :
    lap2 n (add u v) = add (lap2 n u) (lap2 n v) := by
  simp only [lap2, lap_add]

theorem lap2_scale (n : Neighbors α) (u : Field α) (g : Int) :
    lap2 n (scale g u) = scale g (lap2 n u) := by
  simp only [lap2, lap_scale]

theorem lap2_zero (n : Neighbors α) : lap2 n zero = zero := by
  simp [lap2,lap_zero]

/-- Symbolic exact coefficient recurrence:
    next = 2*current - previous + A*L(current) - B*L²(current) + source.
    It establishes additivity and scalar multiplication for any fixed A/B.
    Rational/real coefficients obey the same distributive identities, but
    this file does not verify floating point or stability. -/
def step (n : Neighbors α) (a b : Int) (old u src : Field α) : Field α :=
  fun x => 2*u x-old x+a*lap n u x-b*lap2 n u x+src x

theorem step_add (n : Neighbors α) (a b : Int) (old₁ old₂ u₁ u₂ s₁ s₂ : Field α) :
    step n a b (add old₁ old₂) (add u₁ u₂) (add s₁ s₂) =
      add (step n a b old₁ u₁ s₁) (step n a b old₂ u₂ s₂) := by
  funext x
  simp only [step, lap_add, lap2_add, add, Int.mul_add]
  omega

theorem step_scale (n : Neighbors α) (a b g : Int) (old u src : Field α) :
    step n a b (scale g old) (scale g u) (scale g src) =
      scale g (step n a b old u src) := by
  funext x
  simp only [step,lap_scale,lap2_scale,scale,Int.mul_add,Int.mul_sub]
  rw [Int.mul_left_comm 2 g, Int.mul_left_comm a g, Int.mul_left_comm b g]

theorem step_zero (n : Neighbors α) (a b : Int) :
    step n a b zero zero zero = zero := by
  funext x
  simp [step,lap_zero,lap2_zero,zero]

abbrev State (α : Type) := Field α × Field α

def stateZero : State α := (zero,zero)
def stateAdd (s t : State α) : State α := (add s.1 t.1,add s.2 t.2)
def stateScale (g : Int) (s : State α) : State α := (scale g s.1,scale g s.2)
def transition (n : Neighbors α) (a b : Int) (z : State α) (src : Field α) : State α :=
  (z.2, step n a b z.1 z.2 src)

theorem transition_add (n : Neighbors α) (a b : Int) (z₁ z₂ : State α) (s₁ s₂ : Field α) :
    transition n a b (stateAdd z₁ z₂) (add s₁ s₂) =
      stateAdd (transition n a b z₁ s₁) (transition n a b z₂ s₂) := by
  simp only [transition,stateAdd,step_add]

theorem transition_scale (n : Neighbors α) (a b g : Int) (z : State α) (s : Field α) :
    transition n a b (stateScale g z) (scale g s) =
      stateScale g (transition n a b z s) := by
  simp only [transition,stateScale,step_scale]

theorem transition_zero (n : Neighbors α) (a b : Int) :
    transition n a b stateZero zero = stateZero := by
  simp [transition,stateZero,step_zero]

def solve (n : Neighbors α) (a b : Int) (source : Nat → Field α) : Nat → State α
  | 0 => stateZero
  | t+1 => transition n a b (solve n a b source t) (source t)

theorem solve_add (n : Neighbors α) (a b : Int) (f g : Nat → Field α) (t : Nat) :
    solve n a b (fun k => add (f k) (g k)) t =
      stateAdd (solve n a b f t) (solve n a b g t) := by
  induction t with
  | zero =>
    have hz : (zero : Field α) = add zero zero := by funext x; simp [add,zero]
    simp only [solve,stateZero,stateAdd,← hz]
  | succ t ih => simp only [solve,ih,transition_add]

theorem solve_scale (n : Neighbors α) (a b gain : Int) (f : Nat → Field α) (t : Nat) :
    solve n a b (fun k => scale gain (f k)) t =
      stateScale gain (solve n a b f t) := by
  induction t with
  | zero =>
    have hz : (zero : Field α) = scale gain zero := by funext x; simp [scale,zero]
    simp only [solve,stateZero,stateScale,← hz]
  | succ t ih => simp only [solve,ih,transition_scale]

def delay (f : Nat → Field α) (d : Nat) (t : Nat) : Field α :=
  if t < d then zero else f (t-d)

theorem solve_delay_before (n : Neighbors α) (a b : Int) (f : Nat → Field α)
    (d t : Nat) (h : t ≤ d) :
    solve n a b (delay f d) t = stateZero := by
  induction t with
  | zero => rfl
  | succ t ih =>
    have h' : t ≤ d := by omega
    have ht : t < d := by omega
    simp only [solve,ih h',delay,if_pos ht,transition_zero]

theorem solve_delay_shift (n : Neighbors α) (a b : Int) (f : Nat → Field α)
    (d t : Nat) : solve n a b (delay f d) (d+t) = solve n a b f t := by
  induction t with
  | zero =>
    simp only [Nat.add_zero,solve]
    exact solve_delay_before n a b f d d (Nat.le_refl d)
  | succ t ih =>
    have ht : ¬ d+t < d := by omega
    have hs : d+t-d = t := by omega
    rw [Nat.add_succ,solve,solve,ih]
    simp only [delay,if_neg ht,hs]

end WaveDiffraction

#print axioms WaveDiffraction.step_add
#print axioms WaveDiffraction.step_scale
#print axioms WaveDiffraction.solve_add
#print axioms WaveDiffraction.solve_scale
#print axioms WaveDiffraction.solve_delay_before
#print axioms WaveDiffraction.solve_delay_shift
