import Std

namespace WaveSharingOptimization

abbrev Field (α : Type) := α → Int
def zero : Field α := fun _ => 0
def pull (p : α → α) (u : Field α) : Field α := fun x => u (p x)
def sub (u v : Field α) : Field α := fun x => u x - v x
structure Neighbors (α : Type) where
  a : α → α
  b : α → α
  c : α → α
  d : α → α

def lap (n : Neighbors α) (u : Field α) : Field α :=
  fun x => u (n.a x)+u (n.b x)+u (n.c x)+u (n.d x)-4*u x

/-- A y-mirror permutes the four edge slots: horizontal two preserved,
    vertical two swapped. Missing self-edges are included in the same law. -/
def mirrorLaw (n : Neighbors α) (p : α → α) : Prop :=
  ∀ x, n.a (p x) = p (n.a x) ∧ n.b (p x) = p (n.b x) ∧
    n.c (p x) = p (n.d x) ∧ n.d (p x) = p (n.c x)

theorem lap_pull (n : Neighbors α) (p : α → α) (h : mirrorLaw n p) (u : Field α) :
    lap n (pull p u) = pull p (lap n u) := by
  funext x
  rcases h x with ⟨ha,hb,hc,hd⟩
  simp only [lap,pull,ha,hb,hc,hd]
  omega

def lap2 (n : Neighbors α) (u : Field α) : Field α := lap n (lap n u)

theorem lap2_pull (n : Neighbors α) (p : α → α) (h : mirrorLaw n p) (u : Field α) :
    lap2 n (pull p u) = pull p (lap2 n u) := by
  simp only [lap2,lap_pull n p h]

/-- Coefficients may vary with position but must be invariant under p.
    Integer coefficients model exact algebra, not Float64 rounding. -/
def step (n : Neighbors α) (a b : Field α) (old u src : Field α) : Field α :=
  fun x => 2*u x-old x+a x*lap n u x-b x*lap2 n u x+src x

theorem step_pull (n : Neighbors α) (p : α → α) (h : mirrorLaw n p)
    (a b : Field α) (ha : ∀ x, a (p x) = a x) (hb : ∀ x, b (p x) = b x)
    (old u src : Field α) :
    step n a b (pull p old) (pull p u) (pull p src) =
      pull p (step n a b old u src) := by
  funext x
  simp only [step,lap_pull n p h,lap2_pull n p h,pull,ha,hb]

abbrev State (α : Type) := Field α × Field α
def stateZero : State α := (zero,zero)
def statePull (p : α → α) (z : State α) : State α := (pull p z.1,pull p z.2)
def transition (n : Neighbors α) (a b : Field α) (z : State α) (src : Field α) : State α :=
  (z.2, step n a b z.1 z.2 src)

theorem transition_pull (n : Neighbors α) (p : α → α) (h : mirrorLaw n p)
    (a b : Field α) (ha : ∀ x, a (p x) = a x) (hb : ∀ x, b (p x) = b x)
    (z : State α) (src : Field α) :
    transition n a b (statePull p z) (pull p src) =
      statePull p (transition n a b z src) := by
  simp only [transition,statePull,step_pull n p h a b ha hb]

def solve (n : Neighbors α) (a b : Field α) (source : Nat → Field α) : Nat → State α
  | 0 => stateZero
  | t+1 => transition n a b (solve n a b source t) (source t)

theorem solve_pull (n : Neighbors α) (p : α → α) (h : mirrorLaw n p)
    (a b : Field α) (ha : ∀ x, a (p x) = a x) (hb : ∀ x, b (p x) = b x)
    (src : Nat → Field α) (t : Nat) :
    solve n a b (fun k => pull p (src k)) t =
      statePull p (solve n a b src t) := by
  induction t with
  | zero => rfl
  | succ t ih => simp only [solve,ih,transition_pull n p h a b ha hb]

def delta [DecidableEq α] (s : α) : Field α :=
  fun x => if x=s then 1 else 0

def impulse [DecidableEq α] (s : α) (t : Nat) : Field α :=
  if t=0 then delta s else zero

theorem mirror_delta [DecidableEq α] (p : α → α) (h : ∀ x, p (p x) = x) (s : α) :
    pull p (delta s) = delta (p s) := by
  funext x
  have hp : p x = s ↔ x = p s := by
    constructor
    · intro eq
      have hh := congrArg p eq
      simpa only [h] using hh
    · intro eq
      have hh := congrArg p eq
      simpa only [h] using hh
  simp only [pull,delta,hp]

theorem mirror_impulse [DecidableEq α] (p : α → α) (h : ∀ x, p (p x) = x) (s : α) :
    (fun k => pull p (impulse s k)) = impulse (p s) := by
  funext k
  by_cases hk : k=0
  · simp only [impulse,hk,if_pos,mirror_delta p h]
  · simp only [impulse,hk,if_neg]
    rfl

def response [DecidableEq α] (n : Neighbors α) (a b : Field α) (s r : α) (t : Nat) : Int :=
  (solve n a b (impulse s) (t+1)).2 r

/-- Physical synchronization is licensed only by the equivariance and
    involution hypotheses; matching a few observed samples is insufficient. -/
theorem response_mirror [DecidableEq α] (n : Neighbors α) (p : α → α)
    (h : mirrorLaw n p) (inv : ∀ x, p (p x) = x)
    (a b : Field α) (ha : ∀ x, a (p x) = a x) (hb : ∀ x, b (p x) = b x)
    (s r : α) (t : Nat) :
    response n a b (p s) (p r) t = response n a b s r t := by
  have hh := solve_pull n p h a b ha hb (impulse s) (t+1)
  rw [mirror_impulse p inv s] at hh
  have hv := congrArg (fun z : State α => z.2 (p r)) hh
  simpa only [response,statePull,pull,inv] using hv

/-- Selecting a representative and decoding the mirror branch by site
    permutation gives the identical ideal integer response. -/
theorem synchronize_mirror_factor [DecidableEq α] (n : Neighbors α) (p : α → α)
    (h : mirrorLaw n p) (inv : ∀ x, p (p x) = x)
    (a b : Field α) (ha : ∀ x, a (p x) = a x) (hb : ∀ x, b (p x) = b x)
    (s r : α) (t : Nat) (useRepresentative : Bool) :
    (if useRepresentative then response n a b (p s) (p r) t else response n a b s r t)
      = response n a b s r t := by
  cases useRepresentative <;> simp [response_mirror n p h inv a b ha hb]

/-- Reciprocity: abstract exact residual recurrence R₀=I, R₁=Q,
    Rₙ₊₂=Q Rₙ₊₁−Rₙ. For this simulation Q=2I+A L−B L².
    We explicitly assume Q is linear and self-adjoint under a bilinear
    form, not that every wave discretization has these properties. -/
abbrev Op (α : Type) := Field α → Field α
def impulseRec (q : Op α) (u : Field α) : Nat → Field α
  | 0 => u
  | 1 => q u
  | n+2 => sub (q (impulseRec q u (n+1))) (impulseRec q u n)

theorem impulseRec_commute (q : Op α)
    (qsub : ∀ u v, q (sub u v) = sub (q u) (q v))
    (u : Field α) (n : Nat) :
    q (impulseRec q u n) = impulseRec q (q u) n := by
  cases n with
  | zero => rfl
  | succ n =>
    cases n with
    | zero => rfl
    | succ n =>
      simp only [impulseRec,qsub]
      rw [impulseRec_commute q qsub u (n+1),impulseRec_commute q qsub u n]
termination_by n

theorem impulseRec_selfAdjoint (q : Op α)
    (pair : Field α → Field α → Int)
    (qsub : ∀ u v, q (sub u v) = sub (q u) (q v))
    (qadj : ∀ u v, pair (q u) v = pair u (q v))
    (leftSub : ∀ u v z, pair (sub u v) z = pair u z - pair v z)
    (rightSub : ∀ u v z, pair z (sub u v) = pair z u - pair z v)
    (u v : Field α) (n : Nat) :
    pair (impulseRec q u n) v = pair u (impulseRec q v n) := by
  cases n with
  | zero => rfl
  | succ n =>
    cases n with
    | zero => exact qadj u v
    | succ n =>
      simp only [impulseRec,leftSub,rightSub,qadj]
      rw [impulseRec_selfAdjoint q pair qsub qadj leftSub rightSub u (q v) (n+1),
          impulseRec_selfAdjoint q pair qsub qadj leftSub rightSub u v n,
          ← impulseRec_commute q qsub v (n+1)]
termination_by n

theorem response_reciprocal [DecidableEq α] (q : Op α)
    (pair : Field α → Field α → Int)
    (qsub : ∀ u v, q (sub u v) = sub (q u) (q v))
    (qadj : ∀ u v, pair (q u) v = pair u (q v))
    (leftSub : ∀ u v z, pair (sub u v) z = pair u z - pair v z)
    (rightSub : ∀ u v z, pair z (sub u v) = pair z u - pair z v)
    (symmetric : ∀ u v, pair u v = pair v u)
    (unitRead : ∀ u s, pair u (delta s) = u s)
    (s r : α) (n : Nat) :
    impulseRec q (delta s) n r = impulseRec q (delta r) n s := by
  calc
    _ = pair (impulseRec q (delta s) n) (delta r) := (unitRead _ _).symm
    _ = pair (delta s) (impulseRec q (delta r) n) :=
      impulseRec_selfAdjoint q pair qsub qadj leftSub rightSub _ _ n
    _ = pair (impulseRec q (delta r) n) (delta s) := symmetric _ _
    _ = _ := unitRead _ _

/-- Connect the abstract response recurrence to the same time step used
    for the stencil model, with the impulse injected on the first step. -/
def qOp (n : Neighbors α) (a b : Field α) : Op α :=
  fun u => step n a b zero u zero

theorem step_source_initial (n : Neighbors α) (a b src : Field α) :
    step n a b zero zero src = src := by
  funext x
  simp [step,lap,lap2,zero]

theorem step_without_source (n : Neighbors α) (a b old u : Field α) :
    step n a b old u zero = sub (qOp n a b u) old := by
  funext x
  simp only [step,qOp,sub,zero]
  omega

def recState (q : Op α) (u : Field α) : Nat → State α
  | 0 => (zero,u)
  | t+1 => (impulseRec q u t,impulseRec q u (t+1))

theorem transition_recState (n : Neighbors α) (a b u : Field α) (t : Nat) :
    transition n a b (recState (qOp n a b) u t) zero =
      recState (qOp n a b) u (t+1) := by
  cases t with
  | zero => rfl
  | succ t =>
    simp only [transition,recState,step_without_source,impulseRec]

theorem solve_recState [DecidableEq α] (n : Neighbors α) (a b : Field α) (s : α) (t : Nat) :
    solve n a b (impulse s) (t+1) = recState (qOp n a b) (delta s) t := by
  induction t with
  | zero => simp [solve,stateZero,transition,impulse,recState,step_source_initial]
  | succ t ih =>
    change transition n a b (solve n a b (impulse s) (t+1)) (impulse s (t+1)) =
      recState (qOp n a b) (delta s) (t+1)
    rw [ih]
    have hi : impulse s (t+1) = zero := by simp [impulse]
    rw [hi,transition_recState]

theorem response_eq_impulseRec [DecidableEq α] (n : Neighbors α)
    (a b : Field α) (s r : α) (t : Nat) :
    response n a b s r t = impulseRec (qOp n a b) (delta s) t r := by
  unfold response
  rw [solve_recState]
  cases t <;> rfl

theorem stencil_response_reciprocal [DecidableEq α]
    (n : Neighbors α) (a b : Field α)
    (pair : Field α → Field α → Int)
    (qsub : ∀ u v, qOp n a b (sub u v) = sub (qOp n a b u) (qOp n a b v))
    (qadj : ∀ u v, pair (qOp n a b u) v = pair u (qOp n a b v))
    (leftSub : ∀ u v z, pair (sub u v) z = pair u z - pair v z)
    (rightSub : ∀ u v z, pair z (sub u v) = pair z u - pair z v)
    (symmetric : ∀ u v, pair u v = pair v u)
    (unitRead : ∀ u s, pair u (delta s) = u s)
    (s r : α) (t : Nat) :
    response n a b s r t = response n a b r s t := by
  rw [response_eq_impulseRec, response_eq_impulseRec]
  exact response_reciprocal (qOp n a b) pair qsub qadj leftSub rightSub symmetric unitRead s r t

end WaveSharingOptimization

#print axioms WaveSharingOptimization.lap_pull
#print axioms WaveSharingOptimization.step_pull
#print axioms WaveSharingOptimization.solve_pull
#print axioms WaveSharingOptimization.response_mirror
#print axioms WaveSharingOptimization.synchronize_mirror_factor
#print axioms WaveSharingOptimization.impulseRec_selfAdjoint
#print axioms WaveSharingOptimization.response_reciprocal

#print axioms WaveSharingOptimization.response_eq_impulseRec

#print axioms WaveSharingOptimization.stencil_response_reciprocal
