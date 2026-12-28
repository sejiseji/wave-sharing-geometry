import Std

namespace DynamicWSG

abbrev Field (V : Type) := V → Int
abbrev Op (V : Type) := Field V → Field V
abbrev State (V : Type) := Field V × Field V

def fzero : Field V := fun _ => 0
def fadd (a b : Field V) : Field V := fun x => a x+b x
def fsub (a b : Field V) : Field V := fun x => a x-b x
def sadd (a b : State V) : State V := (fadd a.1 b.1, fadd a.2 b.2)
def szero : State V := (fzero,fzero)
def inject (f : Field V) : State V := (f,fzero)

/-- Fixed reference transition on current and previous field. -/
def step (Q : Op V) (s : State V) : State V := (fsub (Q s.1) s.2,s.1)

def Additive (Q : Op V) : Prop := ∀ a b, Q (fadd a b) = fadd (Q a) (Q b)
def ZeroPreserving (Q : Op V) : Prop := Q fzero=fzero

theorem step_add (Q : Op V) (h : Additive Q) (a b : State V) :
    step Q (sadd a b) = sadd (step Q a) (step Q b) := by
  unfold Additive at h
  simp only [step,sadd,h,Prod.mk.injEq,and_true]
  funext x
  simp only [fadd,fsub]
  omega

theorem step_zero (Q : Op V) (h : ZeroPreserving Q) :
    step Q szero=szero := by
  unfold ZeroPreserving at h
  rw [show step Q szero=(fsub (Q fzero) fzero,fzero) by rfl,h]
  rfl

theorem sadd_inject (Q : Op V) (s : State V) (f : Field V) :
    sadd (inject f) (step Q s) = (fadd f (fsub (Q s.1) s.2),s.1) := by
  simp only [sadd,inject,step,Prod.mk.injEq,true_and]
  funext x
  simp [fadd,fzero]

def evolve (Q : Op V) : Nat → State V → State V
  | 0,s => s
  | n+1,s => step Q (evolve Q n s)

theorem evolve_add (Q : Op V) (ha : Additive Q) (n : Nat) (a b : State V) :
    evolve Q n (sadd a b)=sadd (evolve Q n a) (evolve Q n b) := by
  induction n with
  | zero => rfl
  | succ n ih => simp [evolve,ih,step_add Q ha]

def fscale (g : Int) (f : Field V) : Field V := fun x => g*f x
def sscale (g : Int) (s : State V) : State V := (fscale g s.1,fscale g s.2)
def Homogeneous (Q : Op V) : Prop := ∀ g f, Q (fscale g f)=fscale g (Q f)

theorem step_scale (Q : Op V) (h : Homogeneous Q) (g : Int) (s : State V) :
    step Q (sscale g s)=sscale g (step Q s) := by
  unfold Homogeneous at h
  simp only [step,sscale,h,Prod.mk.injEq,and_true]
  funext x
  simp [fsub,fscale,Int.mul_sub]

theorem evolve_scale (Q : Op V) (h : Homogeneous Q) (n : Nat) (g : Int) (s : State V) :
    evolve Q n (sscale g s)=sscale g (evolve Q n s) := by
  induction n with
  | zero => rfl
  | succ n ih => simp [evolve,ih,step_scale Q h]

def basis [DecidableEq V] (s : V) : Field V := fun x => if x=s then 1 else 0

theorem weighted_impulse [DecidableEq V] (Q : Op V) (h : Homogeneous Q)
    (s : V) (n : Nat) (g : Int) :
    evolve Q n (inject (fscale g (basis s)))=sscale g (evolve Q n (inject (basis s))) := by
  rw [show inject (fscale g (basis s))=sscale g (inject (basis s)) by
    simp only [inject,sscale,Prod.mk.injEq,true_and]
    funext x
    simp [fscale,fzero],evolve_scale Q h]

/-- List of forcing fields, newest first. Explicit sum of reference
    responses; each entry is evaluated at its nonnegative age. -/
def templateSum (Q : Op V) : Nat → List (Field V) → State V
  | _,[] => szero
  | n,f::fs => sadd (evolve Q n (inject f)) (templateSum Q (n+1) fs)

theorem template_shift (Q : Op V) (ha : Additive Q) (hz : ZeroPreserving Q)
    (n : Nat) (fs : List (Field V)) :
    templateSum Q (n+1) fs = step Q (templateSum Q n fs) := by
  induction fs generalizing n with
  | nil => simp [templateSum,step_zero Q hz]
  | cons f fs ih =>
    simp only [templateSum,evolve,step_add Q ha]
    rw [ih (n+1)]

theorem template_cons (Q : Op V) (ha : Additive Q) (hz : ZeroPreserving Q)
    (f : Field V) (fs : List (Field V)) :
    templateSum Q 0 (f::fs) = sadd (inject f) (step Q (templateSum Q 0 fs)) := by
  simp only [templateSum,evolve]
  rw [template_shift Q ha hz 0 fs]

def fixedForced (Q : Op V) : List (Field V) → State V
  | [] => szero
  | f::fs => sadd (inject f) (step Q (fixedForced Q fs))

theorem sum_equals_fixed (Q : Op V) (ha : Additive Q) (hz : ZeroPreserving Q)
    (fs : List (Field V)) : templateSum Q 0 fs=fixedForced Q fs := by
  induction fs with
  | nil => rfl
  | cons f fs ih => rw [template_cons Q ha hz,ih]; rfl

/-- State at sample 0 is after injection f 0. Transition t -> t+1
    uses Q_t, whose difference from the fixed Q is D t. -/
def direct (Q : Op V) (D : Nat → Op V) (f : Nat → Field V) : Nat → State V
  | 0 => inject (f 0)
  | t+1 =>
    let s := direct Q D f t
    (fadd (f (t+1)) (fsub (fadd (Q s.1) (D t s.1)) s.2),s.1)

/-- Only the already-computed state at time t is used to construct
    correction source at time t+1, never the state at t+1. -/
def corrections (Q : Op V) (D : Nat → Op V) (f : Nat → Field V) : Nat → List (Field V)
  | 0 => [f 0]
  | t+1 =>
    let past := corrections Q D f t
    let state := templateSum Q 0 past
    fadd (f (t+1)) (D t state.1) :: past

def reconstructed (Q : Op V) (D : Nat → Op V) (f : Nat → Field V) (t : Nat) :
    State V := templateSum Q 0 (corrections Q D f t)

theorem reconstruction_exact (Q : Op V) (ha : Additive Q) (hz : ZeroPreserving Q)
    (D : Nat → Op V) (f : Nat → Field V) (t : Nat) :
    reconstructed Q D f t = direct Q D f t := by
  induction t with
  | zero =>
    simp only [reconstructed,corrections,templateSum,evolve,direct,sadd,inject,szero,Prod.mk.injEq]
    constructor <;> funext x <;> simp [fadd,fzero]
  | succ t ih =>
    simp only [reconstructed,corrections] at ih ⊢
    change templateSum Q 0 (fadd (f (t+1)) (D t (templateSum Q 0 (corrections Q D f t)).1) ::
      corrections Q D f t) = direct Q D f (t+1)
    rw [template_cons Q ha hz,ih]
    simp only [direct,sadd_inject,Prod.mk.injEq,and_true]
    funext x
    simp only [fadd,fsub]
    omega

theorem corrections_length (Q : Op V) (D : Nat → Op V) (f : Nat → Field V) (t : Nat) :
    (corrections Q D f t).length=t+1 := by
  induction t with
  | zero => rfl
  | succ t ih => simp [corrections,ih]

/-- With beta=0, a single undirected weight change is a rank-one
    Laplacian edge update (signed gain), supported on its endpoints. -/
def edgeDelta [DecidableEq V] (a b : V) (dw : Int) (u : Field V) : Field V :=
  fun x => (if x=a then dw*(u b-u a) else 0) +
           (if x=b then dw*(u a-u b) else 0)

theorem edgeDelta_outside [DecidableEq V] (a b x : V) (dw : Int) (u : Field V)
    (ha : x≠a) (hb : x≠b) : edgeDelta a b dw u x=0 := by simp [edgeDelta,ha,hb]

theorem edgeDelta_reads_endpoints [DecidableEq V] (a b : V) (dw : Int) (u v : Field V)
    (ha : u a=v a) (hb : u b=v b) : edgeDelta a b dw u=edgeDelta a b dw v := by
  funext x
  simp [edgeDelta,ha,hb]

structure EdgeChange (V : Type) where
  a : V
  b : V
  dw : Int

def patch [DecidableEq V] (es : List (EdgeChange V)) (u : Field V) : Field V :=
  match es with
  | [] => fzero
  | e::rest => fadd (edgeDelta e.a e.b e.dw u) (patch rest u)

theorem patch_outside [DecidableEq V] (es : List (EdgeChange V)) (u : Field V) (x : V)
    (h : ∀ e, e ∈ es → x≠e.a ∧ x≠e.b) : patch es u x=0 := by
  induction es with
  | nil => rfl
  | cons e rest ih =>
    have he := h e (by simp)
    simp [patch,fadd,edgeDelta_outside _ _ _ _ _ he.1 he.2,
      ih (fun p hp => h p (by simp [hp]))]

theorem patch_reads_endpoints [DecidableEq V] (es : List (EdgeChange V)) (u v : Field V)
    (h : ∀ e, e ∈ es → u e.a=v e.a ∧ u e.b=v e.b) :
    patch es u=patch es v := by
  induction es with
  | nil => rfl
  | cons e rest ih =>
    have he := h e (by simp)
    rw [patch,patch,edgeDelta_reads_endpoints _ _ _ _ _ he.1 he.2,ih (fun p hp => h p (by simp [hp]))]

/-- Implies deterministic reconstruction at a tick once the reference
    response cache covers the modified endpoints plus requested receivers. -/
theorem endpoint_observation_suffices [DecidableEq V] (es : List (EdgeChange V))
    (u v external : Field V)
    (h : ∀ e, e ∈ es → u e.a=v e.a ∧ u e.b=v e.b) :
    fadd external (patch es u)=fadd external (patch es v) := by
  rw [patch_reads_endpoints es u v h]

#print axioms reconstruction_exact
#print axioms patch_reads_endpoints

end DynamicWSG
