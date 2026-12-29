import Std
namespace ObservationQuotient

/-- Deterministic time layers; k remaining transitions, includes current and
    final output. X/Z may have different types at every time. -/
def FutureEq {X U Y : Nat → Type} (step : ∀ t, X t → U t → X (t+1))
    (observe : ∀ t, X t → Y t) :
    (k t : Nat) → X t → X t → Prop
  | 0,t,x,x' => observe t x = observe t x'
  | k+1,t,x,x' => observe t x = observe t x' ∧
       ∀ u, FutureEq step observe k (t+1) (step t x u) (step t x' u)

theorem future_refl {X U Y : Nat → Type} (step : ∀ t, X t → U t → X (t+1))
    (observe : ∀ t, X t → Y t) (k t : Nat) (x : X t) :
    FutureEq step observe k t x x := by
  induction k generalizing t with
  | zero => rfl
  | succ k ih =>
    exact ⟨rfl, fun u => ih (t+1) (step t x u)⟩

theorem future_output {X U Y : Nat → Type} (step : ∀ t, X t → U t → X (t+1))
    (observe : ∀ t, X t → Y t) (k t : Nat) (x x' : X t)
    (h : FutureEq step observe k t x x') : observe t x = observe t x' := by
  cases k with
  | zero => exact h
  | succ k => exact h.1

theorem future_step {X U Y : Nat → Type} (step : ∀ t, X t → U t → X (t+1))
    (observe : ∀ t, X t → Y t) (k t : Nat) (x x' : X t)
    (h : FutureEq step observe (k+1) t x x') (u : U t) :
    FutureEq step observe k (t+1) (step t x u) (step t x' u) := h.2 u

/-- Any commuting projection with factored output preserves finite selected
    traces. The linear algebra existence/minimal rank is a separate theorem. -/
theorem factor_sound {X Z U Y : Nat → Type}
    (step : ∀ t, X t → U t → X (t+1)) (observe : ∀ t, X t → Y t)
    (project : ∀ t, X t → Z t)
    (reducedStep : ∀ t, Z t → U t → Z (t+1))
    (reducedObs : ∀ t, Z t → Y t)
    (hs : ∀ t x u, project (t+1) (step t x u) = reducedStep t (project t x) u)
    (ho : ∀ t x, observe t x = reducedObs t (project t x))
    (k t : Nat) (x x' : X t) (h : project t x = project t x') :
    FutureEq step observe k t x x' := by
  induction k generalizing t with
  | zero =>
    simp only [FutureEq,ho,h]
  | succ k ih =>
    constructor
    · rw [ho,ho,h]
    · intro u
      apply ih
      rw [hs,hs,h]

/-- Contract narrowing: if new projection factors through old, no discarded
    coordinate is needed for new state. Does not claim converse without
    surjectivity/linearity hypotheses. -/
theorem refine_safe {X O N : Type} (old : X → O) (new : X → N)
    (map : O → N) (h : ∀ x, new x = map (old x)) (a b : X)
    (e : old a = old b) : new a = new b := by
  rw [h a,h b,e]

abbrev Field (V : Type) := V → Int
def addF (a b : Field V) : Field V := fun x => a x+b x
def subF (a b : Field V) : Field V := fun x => a x-b x
def zF : Field V := fun _ => 0

/-- A finite sequence of zero-input observations vanishes. Abstract integer
    fields; subtraction preservation hypotheses stand for linear operators. -/
def ZeroFuture (A : Nat → Field V → Field V) (C : Nat → Field V → Field W) :
    Nat → Nat → Field V → Prop
  | 0,t,x => C t x = zF
  | k+1,t,x => C t x = zF ∧ ZeroFuture A C k (t+1) (A t x)

def linStep (A : Nat → Field V → Field V) (B : Nat → Field U → Field V)
    (t : Nat) (x : Field V) (u : Field U) : Field V := addF (A t x) (B t u)

theorem zero_eq {V : Type} (a b : Field V) :
    subF a b = zF ↔ a=b := by
  constructor
  · intro h
    funext v
    have h1 := congrFun h v
    simp only [subF,zF] at h1
    omega
  · intro h
    subst b
    funext v
    simp [subF,zF]

theorem same_input_difference (A : Nat → Field V → Field V)
    (B : Nat → Field U → Field V) (hA : ∀ t a b, subF (A t a) (A t b)=A t (subF a b))
    (t : Nat) (x x' : Field V) (u : Field U) :
    subF (linStep A B t x u) (linStep A B t x' u) = A t (subF x x') := by
  rw [← hA t x x']
  funext v
  simp [subF,linStep,addF]
  omega

theorem kernel_iff_future (A : Nat → Field V → Field V)
    (B : Nat → Field U → Field V) (C : Nat → Field V → Field W)
    (hA : ∀ t a b, subF (A t a) (A t b)=A t (subF a b))
    (hC : ∀ t a b, subF (C t a) (C t b)=C t (subF a b))
    (k t : Nat) (x x' : Field V) :
    ZeroFuture A C k t (subF x x') ↔ FutureEq (linStep A B) C k t x x' := by
  induction k generalizing t x x' with
  | zero =>
    simp only [ZeroFuture,FutureEq,← hC t x x',zero_eq]
  | succ k ih =>
    simp only [ZeroFuture,FutureEq,← hC t x x',zero_eq]
    constructor
    · rintro ⟨h0,h1⟩
      refine ⟨h0,?_⟩
      intro u
      apply (ih (t+1) (linStep A B t x u) (linStep A B t x' u)).mp
      rw [same_input_difference A B hA t x x' u]
      exact h1
    · rintro ⟨h0,h1⟩
      refine ⟨h0,?_⟩
      have h := (ih (t+1) (linStep A B t x zF) (linStep A B t x' zF)).mpr (h1 zF)
      rwa [same_input_difference A B hA t x x' zF] at h

#print axioms factor_sound
#print axioms kernel_iff_future
#print axioms refine_safe
end ObservationQuotient
