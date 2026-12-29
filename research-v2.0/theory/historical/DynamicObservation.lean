import Std

namespace DynamicObservation

/-- Two observation contracts compare the same state space at the same cut.
    All types may be arbitrary, including an empty reachable state domain. -/
def CanReuse {X O N : Type} (old : X → O) (new : X → N) : Prop :=
  ∀ x y, old x = old y → new x = new y

def Image {X O : Type} (p : X → O) := {o : O // ∃ x, p x = o}
def encodeImage {X O : Type} (p : X → O) (x : X) : Image p :=
  ⟨p x, ⟨x, rfl⟩⟩

/-- Exact reuse iff a decoder exists on the image of the old representation.
    The classical existence proof does not assert an efficient algorithm. -/
theorem reuse_iff_image_decoder {X O N : Type} (old : X → O) (new : X → N) :
    CanReuse old new ↔ ∃ d : Image old → N, ∀ x, d (encodeImage old x) = new x := by
  constructor
  · intro h
    refine ⟨fun q => new (Classical.choose q.property), ?_⟩
    intro x
    exact h _ _ (Classical.choose_spec (encodeImage old x).property)
  · rintro ⟨d, h⟩ x y e
    have z : encodeImage old x = encodeImage old y := Subtype.ext e
    rw [← h x, ← h y, z]

/-- A total decoder on the ambient old codomain can reject invalid coordinates.
    Unlike a total N-valued decoder, this works even if N is empty. -/
theorem reuse_iff_optional_decoder {X O N : Type} (old : X → O) (new : X → N) :
    CanReuse old new ↔ ∃ d : O → Option N, ∀ x, d (old x) = some (new x) := by
  constructor
  · intro h
    classical
    refine ⟨fun o => if e : ∃ x, old x = o then some (new (Classical.choose e)) else none, ?_⟩
    intro x
    have exists_x : ∃ y, old y = old x := ⟨x,rfl⟩
    change (if e : ∃ y, old y = old x then some (new (Classical.choose e)) else none) = some (new x)
    rw [dif_pos exists_x]
    exact congrArg some (h _ _ (Classical.choose_spec exists_x))
  · rintro ⟨d,h⟩ x y e
    have z : some (new x) = some (new y) := by rw [← h x, ← h y, e]
    exact Option.some.inj z

theorem reuse_refl {X O : Type} (p : X → O) : CanReuse p p := fun _ _ h => h

theorem reuse_trans {X O N S : Type} (p : X → O) (q : X → N) (r : X → S)
    (h₁ : CanReuse p q) (h₂ : CanReuse q r) : CanReuse p r :=
  fun x y e => h₂ x y (h₁ x y e)

theorem reuse_from_factor {X O N : Type} (p : X → O) (q : X → N) (f : O → N)
    (h : ∀ x, q x = f (p x)) : CanReuse p q := by
  intro x y e
  rw [h x, h y, e]

/-- One explicit collision in the old representation refutes every exact decoder. -/
theorem collision_refutes_reuse {X O N : Type} (p : X → O) (q : X → N)
    (x y : X) (e : p x = p y) (ne : q x ≠ q y) : ¬ CanReuse p q :=
  fun h => ne (h x y e)

/-- A pair representation retains the information in either component. -/
def joint {X O N : Type} (p : X → O) (q : X → N) : X → O × N := fun x => (p x, q x)

theorem joint_reuse_iff {X O N S : Type} (p : X → O) (q : X → N) (r : X → S) :
    CanReuse r (joint p q) ↔ CanReuse r p ∧ CanReuse r q := by
  constructor
  · intro h
    exact ⟨fun x y e => congrArg Prod.fst (h x y e),
           fun x y e => congrArg Prod.snd (h x y e)⟩
  · rintro ⟨hp,hq⟩ x y e
    exact Prod.ext (hp x y e) (hq x y e)

theorem joint_left {X O N : Type} (p : X → O) (q : X → N) : CanReuse (joint p q) p :=
  fun _ _ e => congrArg Prod.fst e

theorem joint_right {X O N : Type} (p : X → O) (q : X → N) : CanReuse (joint p q) q :=
  fun _ _ e => congrArg Prod.snd e

/-- A known fixed input/log independent of the state adds no information. -/
theorem fixed_context_iff {X O N K : Type} (p : X → O) (q : X → N) (k : K) :
    CanReuse (joint p (fun _ => k)) q ↔ CanReuse p q := by
  constructor
  · intro h x y e
    exact h x y (Prod.ext e rfl)
  · intro h
    exact reuse_trans _ _ _ (joint_left p (fun _ => k)) h

/-- Known state-dependent context is retained information and must be included
    in the fiber test, not treated as magically recovered state. -/
theorem context_reuse_iff {X O N K : Type} (p : X → O) (q : X → N) (ctx : X → K) :
    CanReuse (joint p ctx) q ↔ ∀ x y, p x = p y → ctx x = ctx y → q x = q y := by
  constructor
  · intro h x y hp hc
    exact h x y (Prod.ext hp hc)
  · intro h x y e
    exact h x y (congrArg Prod.fst e) (congrArg Prod.snd e)

/-- Restricting initial states to a reachable/validated domain cannot invalidate
    a previously valid decoder. The converse need not hold. -/
theorem restrict_reuse {X P O N : Type} (embed : P → X) (p : X → O) (q : X → N)
    (h : CanReuse p q) : CanReuse (p ∘ embed) (q ∘ embed) :=
  fun x y e => h (embed x) (embed y) e

/-- Finite remaining observation semantics: current output plus all shared
    future input choices for k transitions. No direct feedthrough. -/
def FutureEq {X U Y : Nat → Type} (step : ∀ t, X t → U t → X (t+1))
    (observe : ∀ t, X t → Y t) : (k t : Nat) → X t → X t → Prop
  | 0,t,x,y => observe t x = observe t y
  | k+1,t,x,y => observe t x = observe t y ∧
       ∀ u, FutureEq step observe k (t+1) (step t x u) (step t y u)

/-- A quotient that completely represents the revised future contract is
    reusable iff equal old codes imply equal revised futures on the domain. -/
theorem dynamic_contract_iff {X U Y : Nat → Type} {O N : Type}
    (step : ∀ t, X t → U t → X (t+1)) (observe : ∀ t, X t → Y t)
    (k t : Nat) (old : X t → O) (new : X t → N)
    (complete : ∀ x y, new x = new y ↔ FutureEq step observe k t x y) :
    CanReuse old new ↔ ∀ x y, old x = old y → FutureEq step observe k t x y := by
  constructor
  · intro h x y e
    exact (complete x y).mp (h x y e)
  · intro h x y e
    exact (complete x y).mpr (h x y e)

/-- Replay of a known input sequence from a checkpoint, with absolute time t. -/
def advance {X U : Type} (step : Nat → X → U → X) (input : Nat → U) :
    Nat → Nat → X → X
  | 0,_,x => x
  | k+1,t,x => advance step input k (t+1) (step t x (input t))

/-- Full-state exact checkpoint reconstruction suffices for all replayed future
    requests. Checkpoint, replay dynamics, and past inputs must match reality. -/
theorem exact_checkpoint_replay {X U C N : Type}
    (step : Nat → X → U → X) (input : Nat → U) (k t : Nat)
    (checkpoint : X → C) (restore : C → X) (h : ∀ x, restore (checkpoint x) = x)
    (new : X → N) : CanReuse checkpoint (fun x => new (advance step input k t x)) := by
  apply reuse_from_factor checkpoint _ (fun c => new (advance step input k t (restore c)))
  intro x
  rw [h x]

/-- A compressed checkpoint only needs to preserve the requested replayed value,
    not the full state. Necessary and sufficient decoder existence on its image. -/
theorem compressed_checkpoint_iff {X U C N : Type}
    (step : Nat → X → U → X) (input : Nat → U) (k t : Nat)
    (checkpoint : X → C) (new : X → N) :
    CanReuse checkpoint (fun x => new (advance step input k t x)) ↔
      ∃ d : Image checkpoint → N,
        ∀ x, d (encodeImage checkpoint x) = new (advance step input k t x) :=
  reuse_iff_image_decoder _ _

/-- A replay collision refutes reconstruction even given the fixed actual
    past input sequence; known input is not a hidden-state oracle. -/
theorem checkpoint_collision {X U C N : Type}
    (step : Nat → X → U → X) (input : Nat → U) (k t : Nat)
    (checkpoint : X → C) (new : X → N) (x y : X)
    (same : checkpoint x = checkpoint y)
    (different : new (advance step input k t x) ≠ new (advance step input k t y)) :
    ¬ CanReuse checkpoint (fun x => new (advance step input k t x)) :=
  collision_refutes_reuse _ _ x y same different

abbrev Field (V : Type) := V → Int
def subF (a b : Field V) : Field V := fun x => a x - b x
def zF : Field V := fun _ => 0

theorem sub_zero_iff {V : Type} (a b : Field V) : subF a b = zF ↔ a = b := by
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

theorem zero_from_sub {V W : Type} (p : Field V → Field W)
    (h : ∀ a b, subF (p a) (p b) = p (subF a b)) : p zF = zF := by
  have e := h zF zF
  have h1 : subF zF zF = (zF : Field V) := (sub_zero_iff _ _).mpr rfl
  have h2 : subF (p zF) (p zF) = zF := (sub_zero_iff _ _).mpr rfl
  rw [h1,h2] at e
  exact e.symm

/-- Abstract integer-field analogue of the linear kernel inclusion test.
    This does not formalize finite-dimensional rank or real/complex linear algebra. -/
theorem kernel_inclusion_iff {V O N : Type} (old : Field V → Field O) (new : Field V → Field N)
    (hold : ∀ a b, subF (old a) (old b) = old (subF a b))
    (hnew : ∀ a b, subF (new a) (new b) = new (subF a b)) :
    CanReuse old new ↔ ∀ d, old d = zF → new d = zF := by
  constructor
  · intro h d e
    have old_zero := zero_from_sub old hold
    have new_zero := zero_from_sub new hnew
    exact (h d zF (e.trans old_zero.symm)).trans new_zero
  · intro h x y e
    apply (sub_zero_iff _ _).mp
    rw [hnew]
    apply h
    rw [← hold]
    exact (sub_zero_iff _ _).mpr e

/-- Robust bank of a known finite family (or any known index set) of possible
    future contracts. It supports every member exactly; it is not a promise
    to support a newly invented contract outside the family. -/
theorem bank_iff {X O I : Type} {Y : I → Type}
    (old : X → O) (family : ∀ i, X → Y i) :
    CanReuse old (fun x i => family i x) ↔ ∀ i, CanReuse old (family i) := by
  constructor
  · intro h i x y e
    exact congrFun (h x y e) i
  · intro h x y e
    funext i
    exact h i x y e

theorem bank_supports_member {X I : Type} {Y : I → Type}
    (family : ∀ i, X → Y i) (i : I) :
    CanReuse (fun x j => family j x) (family i) :=
  fun _ _ e => congrFun e i

/-- Finite ordered homogeneous transition Φ(t+k,t), represented without
    choosing coordinates or requiring inverses. -/
def phi {V : Type} (A : Nat → Field V → Field V) : Nat → Nat → Field V → Field V
  | 0,_,x => x
  | k+1,t,x => phi A k (t+1) (A t x)

def addF (a b : Field V) : Field V := fun v => a v+b v

def linStep {V U : Type} (A : Nat → Field V → Field V)
    (B : Nat → Field U → Field V) (t : Nat) (x : Field V) (u : Field U) :=
  addF (A t x) (B t u)

theorem shared_input_step_diff {V U : Type} (A : Nat → Field V → Field V)
    (B : Nat → Field U → Field V)
    (hA : ∀ t a b, subF (A t a) (A t b) = A t (subF a b))
    (t : Nat) (x y : Field V) (u : Field U) :
    subF (linStep A B t x u) (linStep A B t y u) = A t (subF x y) := by
  rw [← hA]
  funext v
  simp [subF,linStep,addF]
  omega

/-- Ordered replay differences telescope through Φ. Known past inputs cancel
    only because both candidate histories use the identical input sequence,
    identical transition operators, time origin and injection convention. -/
theorem replay_diff {V U : Type} (A : Nat → Field V → Field V)
    (B : Nat → Field U → Field V)
    (hA : ∀ t a b, subF (A t a) (A t b) = A t (subF a b))
    (input : Nat → Field U) (k t : Nat) (x y : Field V) :
    subF (advance (linStep A B) input k t x) (advance (linStep A B) input k t y) =
      phi A k t (subF x y) := by
  induction k generalizing t x y with
  | zero => rfl
  | succ k ih =>
    simp only [advance,phi]
    rw [ih,shared_input_step_diff A B hA]

theorem phi_sub {V : Type} (A : Nat → Field V → Field V)
    (hA : ∀ t a b, subF (A t a) (A t b) = A t (subF a b))
    (k t : Nat) (x y : Field V) :
    subF (phi A k t x) (phi A k t y) = phi A k t (subF x y) := by
  induction k generalizing t x y with
  | zero => rfl
  | succ k ih =>
    simp only [phi]
    rw [ih,hA]

/-- Known past input contributes an affine offset (replay from zero), rather
    than an extra arbitrary-state coordinate. No direct feedthrough. -/
theorem affine_replay {V U : Type} (A : Nat → Field V → Field V)
    (B : Nat → Field U → Field V)
    (hA : ∀ t a b, subF (A t a) (A t b) = A t (subF a b))
    (input : Nat → Field U) (k t : Nat) (x : Field V) :
    advance (linStep A B) input k t x =
      addF (phi A k t x) (advance (linStep A B) input k t zF) := by
  have e := replay_diff A B hA input k t x zF
  have hz : subF x zF = x := by funext v; simp [subF,zF]
  rw [hz] at e
  funext v
  have ev := congrFun e v
  simp only [subF] at ev
  simp only [addF]
  omega

/-- Replay criterion on the actual same checkpoint epoch. The new target is
    a linear function at the replay endpoint; the target may itself encode
    a newly revised, complete future contract. R_old at checkpoint must
    preserve new ∘ Φ, not new at the endpoint in isolation. -/
theorem replay_kernel_inclusion_iff {V U C N : Type} (A : Nat → Field V → Field V)
    (B : Nat → Field U → Field V)
    (hA : ∀ t a b, subF (A t a) (A t b) = A t (subF a b))
    (input : Nat → Field U) (k t : Nat)
    (checkpoint : Field V → Field C) (new : Field V → Field N)
    (hC : ∀ a b, subF (checkpoint a) (checkpoint b) = checkpoint (subF a b))
    (hN : ∀ a b, subF (new a) (new b) = new (subF a b)) :
    CanReuse checkpoint (fun x => new (advance (linStep A B) input k t x)) ↔
      ∀ d, checkpoint d = zF → new (phi A k t d) = zF := by
  have hLin : ∀ a b, subF (new (phi A k t a)) (new (phi A k t b)) =
      new (phi A k t (subF a b)) := by
    intro a b
    rw [hN,phi_sub A hA]
  rw [← kernel_inclusion_iff checkpoint (fun x => new (phi A k t x)) hC hLin]
  constructor
  · intro h x y e
    apply (sub_zero_iff _ _).mp
    rw [hN,phi_sub A hA,← replay_diff A B hA input k t x y,← hN]
    exact (sub_zero_iff _ _).mpr (h x y e)
  · intro h x y e
    apply (sub_zero_iff _ _).mp
    rw [hN,replay_diff A B hA input k t x y,← phi_sub A hA,← hN]
    exact (sub_zero_iff _ _).mpr (h x y e)

/-- Dropping one observation (contract narrowing) preserves exactness. -/
theorem removal_example : CanReuse (fun p : Nat × Nat => p) Prod.fst :=
  fun _ _ e => congrArg Prod.fst e

/-- Same rank is not enough: replacing first by second coordinate fails. -/
theorem move_example : ¬ CanReuse (Prod.fst : Nat × Nat → Nat) Prod.snd :=
  collision_refutes_reuse _ _ (0,0) (0,1) rfl (by decide)

/-- Additional second coordinate cannot be invented from the first. -/
theorem add_example : ¬ CanReuse (Prod.fst : Nat × Nat → Nat) (fun p => p) :=
  collision_refutes_reuse _ _ (0,0) (0,1) rfl (by decide)

def swapStep (_ : Nat) (p : Nat × Nat) (_ : Unit) := (p.2,p.1)

/-- Horizon extension: current first coordinate is not the two-time trace. -/
theorem horizon_extension_example :
    ¬ CanReuse (Prod.fst : Nat × Nat → Nat)
      (fun p => (p.1,(advance swapStep (fun _ => ()) 1 0 p).1)) :=
  collision_refutes_reuse _ _ (0,0) (0,1) rfl (by decide)

/-- Earlier compressed checkpoint may suffice when the current old code does not.
    After swap, the new current second coordinate equals the checkpoint first. -/
theorem compressed_checkpoint_example :
    CanReuse (Prod.fst : Nat × Nat → Nat)
      (fun p => (advance swapStep (fun _ => ()) 1 0 p).2) :=
  fun _ _ e => e

theorem replay_loss_example :
    ¬ CanReuse (Prod.snd : Nat × Nat → Nat)
      (fun p => (advance swapStep (fun _ => ()) 1 0 p).2) :=
  checkpoint_collision _ _ _ _ _ Prod.snd (0,0) (1,0) rfl (by decide)

/-- Reachable domain x₂=x₁: same sensor move can be safe on a restricted domain. -/
theorem restricted_move_example :
    CanReuse (fun x : Nat => (x,x).1) (fun x : Nat => (x,x).2) :=
  fun _ _ e => e

#print axioms reuse_iff_image_decoder
#print axioms reuse_iff_optional_decoder
#print axioms collision_refutes_reuse
#print axioms dynamic_contract_iff
#print axioms kernel_inclusion_iff
#print axioms exact_checkpoint_replay
#print axioms compressed_checkpoint_iff
#print axioms replay_loss_example
#print axioms horizon_extension_example
#print axioms restricted_move_example
#print axioms bank_iff
#print axioms affine_replay
#print axioms replay_kernel_inclusion_iff

end DynamicObservation
