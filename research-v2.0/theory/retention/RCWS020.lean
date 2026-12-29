import Std

namespace RCWS020

/-! Retention-Conditioned Wave Sharing. Integer-valued abstract additive maps,
    exact retained sources, and conservative policy. This is not a new
    linear-algebra theorem, a full Rust verification, or physical validation. -/

abbrev Vec (n : Nat) := Fin n → Int
abbrev Caps (n : Nat) := Fin n → Nat

def zero {n : Nat} : Vec n := fun _ => 0
def add {n : Nat} (x y : Vec n) : Vec n := fun i => x i + y i
def sub {n : Nat} (x y : Vec n) : Vec n := fun i => x i - y i

theorem sub_eq_zero_iff {n : Nat} (x y : Vec n) : sub x y = zero ↔ x = y := by
  constructor
  · intro h
    funext i
    have hi := congrFun h i
    simp [sub,zero] at hi
    omega
  · intro h
    subst y
    funext i
    simp [sub,zero]

theorem add_right_cancel_vec {n : Nat} (x y z : Vec n) :
    add x z = add y z ↔ x = y := by
  constructor
  · intro h
    funext i
    have hi := congrFun h i
    simp [add] at hi
    omega
  · intro h; rw [h]

theorem add_assoc_vec {n : Nat} (x y z : Vec n) :
    add (add x y) z = add x (add y z) := by
  funext i
  simp [add,Int.add_assoc]

structure Lin (n m : Nat) where
  apply : Vec n → Vec m
  mapZero : apply zero = zero
  mapAdd : ∀ x y, apply (add x y) = add (apply x) (apply y)
  mapSub : ∀ x y, apply (sub x y) = sub (apply x) (apply y)

def identity (n : Nat) : Lin n n :=
  ⟨id,rfl,by intros; rfl,by intros; rfl⟩

def zeroLin (n m : Nat) : Lin n m where
  apply := fun _ => zero
  mapZero := rfl
  mapAdd := by intros; funext i; simp [zero,add]
  mapSub := by intros; funext i; simp [zero,sub]

def compose {n m q : Nat} (p : Lin m q) (e : Lin n m) : Lin n q where
  apply := fun x => p.apply (e.apply x)
  mapZero := by simp [e.mapZero,p.mapZero]
  mapAdd := by intro x y; rw [e.mapAdd,p.mapAdd]
  mapSub := by intro x y; rw [e.mapSub,p.mapSub]

/-! 1. Exact recovery criterion. P is the target seen from the same
    checkpoint/encoding epoch, with past input terms separated. -/
def KernelIncluded {n m q : Nat} (e : Lin n m) (p : Lin n q) : Prop :=
  ∀ h, e.apply h = zero → p.apply h = zero

def FiberIncluded {n m q : Nat} (e : Vec n → Vec m) (p : Vec n → Vec q) : Prop :=
  ∀ x y, e x = e y → p x = p y

def Decodable {n m q : Nat} (e : Vec n → Vec m) (p : Vec n → Vec q) : Prop :=
  ∃ d : Vec m → Vec q, ∀ x, d (e x) = p x

theorem kernel_iff_fiber {n m q : Nat} (e : Lin n m) (p : Lin n q) :
    KernelIncluded e p ↔ FiberIncluded e.apply p.apply := by
  constructor
  · intro hk x y same
    have h0 : e.apply (sub x y) = zero := by
      rw [e.mapSub]
      exact (sub_eq_zero_iff _ _).mpr same
    have h1 := hk (sub x y) h0
    rw [p.mapSub] at h1
    exact (sub_eq_zero_iff _ _).mp h1
  · intro hf h he
    have same : e.apply h = e.apply zero := he.trans e.mapZero.symm
    exact (hf h zero same).trans p.mapZero

/-- Set-theoretic exact decoder, defined only by selecting a preimage in each
    reachable fiber; outside image data are arbitrary. Does not imply an
    efficient linear factor construction or finite-width implementation. -/
noncomputable def chooseDecoder {n m q : Nat} (e : Vec n → Vec m) (p : Vec n → Vec q)
    (z : Vec m) : Vec q := by
  classical
  exact if h : ∃ x, e x = z then p (Classical.choose h) else zero

theorem fiber_iff_decodable {n m q : Nat} (e : Vec n → Vec m) (p : Vec n → Vec q) :
    FiberIncluded e p ↔ Decodable e p := by
  constructor
  · intro h
    refine ⟨chooseDecoder e p,?_⟩
    intro x
    unfold chooseDecoder
    split
    next hx => exact h _ _ (Classical.choose_spec hx)
    next hn => exact False.elim (hn ⟨x,rfl⟩)
  · rintro ⟨d,correct⟩ x y same
    rw [← correct x, same, correct y]

theorem kernel_iff_exact_decoder {n m q : Nat} (e : Lin n m) (p : Lin n q) :
    KernelIncluded e p ↔ Decodable e.apply p.apply :=
  (kernel_iff_fiber e p).trans (fiber_iff_decodable _ _)

/-- If kernel condition fails, no decoder can answer the target for every
    possible initial state. The indistinguishable pair is 0 and the witness. -/
theorem failed_kernel_witness {n m q : Nat} (e : Lin n m) (p : Lin n q)
    (h : Vec n) (invisible : e.apply h = zero) (visible : p.apply h ≠ zero) :
    ¬ Decodable e.apply p.apply := by
  intro d
  exact visible ((kernel_iff_exact_decoder _ _).mpr d h invisible)

/-! 2. Known affine input history. H = actual linear state transition product,
    b = accumulated known input response; Q(H x + b) is the chosen target. -/
structure Affine (n m : Nat) where
  linear : Lin n m
  offset : Vec m

def Affine.eval {n m : Nat} (a : Affine n m) (x : Vec n) : Vec m :=
  add (a.linear.apply x) a.offset

def affineId (n : Nat) : Affine n n := ⟨identity n,zero⟩

def affineCompose {n m q : Nat} (f : Affine m q) (g : Affine n m) : Affine n q :=
  ⟨compose f.linear g.linear,add (f.linear.apply g.offset) f.offset⟩

theorem affine_compose_exact {n m q : Nat} (f : Affine m q) (g : Affine n m)
    (x : Vec n) : (affineCompose f g).eval x = f.eval (g.eval x) := by
  simp only [Affine.eval,affineCompose,compose]
  rw [f.linear.mapAdd,add_assoc_vec]

def replay {n : Nat} : List (Affine n n) → Vec n → Vec n
  | [], x => x
  | step::xs, x => replay xs (step.eval x)

def historyMap {n : Nat} : List (Affine n n) → Affine n n
  | [] => affineId n
  | step::xs => affineCompose (historyMap xs) step

theorem replay_affine_exact {n : Nat} (hist : List (Affine n n)) (x : Vec n) :
    (historyMap hist).eval x = replay hist x := by
  induction hist generalizing x with
  | nil => funext i; simp [historyMap,affineId,Affine.eval,identity,add,zero,replay]
  | cons s ss ih =>
    simp only [historyMap,replay,affine_compose_exact]
    exact ih _

theorem history_append {n : Nat} (past future : List (Affine n n)) (x : Vec n) :
    replay (past++future) x = replay future (replay past x) := by
  induction past generalizing x with
  | nil => rfl
  | cons s ss ih => simp [replay,ih]

def targetThroughHistory {n q : Nat} (hist : List (Affine n n)) (qmap : Lin n q) :
    Vec n → Vec q := fun x => qmap.apply (replay hist x)

def pullback {n q : Nat} (hist : List (Affine n n)) (qmap : Lin n q) :
    Lin n q := compose qmap (historyMap hist).linear

theorem target_known_affine {n q : Nat} (hist : List (Affine n n)) (qmap : Lin n q)
    (x : Vec n) : targetThroughHistory hist qmap x =
      add ((pullback hist qmap).apply x) (qmap.apply (historyMap hist).offset) := by
  simp only [targetThroughHistory,← replay_affine_exact hist x,Affine.eval,qmap.mapAdd,pullback,compose]

theorem known_history_recovery_iff {n m q : Nat} (e : Lin n m)
    (hist : List (Affine n n)) (qmap : Lin n q) :
    KernelIncluded e (pullback hist qmap) ↔
      Decodable e.apply (targetThroughHistory hist qmap) := by
  rw [kernel_iff_fiber,← fiber_iff_decodable]
  constructor
  · intro h x y same
    rw [target_known_affine,target_known_affine,h x y same]
  · intro h x y same
    have hp := h x y same
    rw [target_known_affine,target_known_affine] at hp
    exact (add_right_cancel_vec _ _ _).mp hp

/-! 3. Native full recoverability from encoding alone. Full column rank over
    a field is the ordinary linear algebra equivalence to injectivity; here
    we prove the nullspace/injectivity criterion, not a rank algorithm. -/
def InjectiveEncoding {n m : Nat} (e : Lin n m) : Prop :=
  ∀ x y, e.apply x = e.apply y → x = y

def ZeroKernel {n m : Nat} (e : Lin n m) : Prop :=
  ∀ h, e.apply h = zero → h = zero

theorem full_state_decoder_iff_injective {n m : Nat} (e : Lin n m) :
    Decodable e.apply (identity n).apply ↔ InjectiveEncoding e := by
  rw [← fiber_iff_decodable]
  rfl

theorem full_state_decoder_iff_zero_kernel {n m : Nat} (e : Lin n m) :
    Decodable e.apply (identity n).apply ↔ ZeroKernel e := by
  rw [← kernel_iff_exact_decoder]
  rfl

theorem all_targets_iff_full_state {n m : Nat} (e : Lin n m) :
    (∀ q (p : Lin n q), Decodable e.apply p.apply) ↔ InjectiveEncoding e := by
  constructor
  · intro all
    exact (full_state_decoder_iff_injective e).mp (all n (identity n))
  · intro inj q p
    apply (fiber_iff_decodable _ _).mp
    intro x y same
    rw [inj x y same]

/-- Earlier checkpoint encoding may have a nontrivial kernel even when the
    future full state is recoverable (dynamics killed the lost direction).
    Correct criterion is ker E ⊆ ker H, not injectivity of E, at that cut. -/
theorem future_full_state_iff_pullback {n m : Nat} (e : Lin n m)
    (hist : List (Affine n n)) :
    KernelIncluded e (pullback hist (identity n)) ↔ Decodable e.apply (replay hist) :=
  known_history_recovery_iff e hist (identity n)

/-! 4. Hybrid exact native / bounded quotient semantic invariant. -/
inductive Rep (n m : Nat) where
  | native (value : Vec n)
  | quotient (encoder : Lin n m) (estimate : Vec m) (error : Caps m)

def RepSafe {n m : Nat} (actual : Vec n) : Rep n m → Prop
  | .native value => value = actual
  | .quotient e z cap =>
    ∀ i, (e.apply actual i-z i).natAbs ≤ cap i

def exactCaps {n : Nat} : Caps n := fun _ => 0

def allZero {n : Nat} (c : Caps n) : Bool :=
  (List.ofFn c).all (fun k => decide (k = 0))

theorem allZero_sound {n : Nat} (c : Caps n) (h : allZero c = true) : ∀ i, c i = 0 := by
  intro i
  exact of_decide_eq_true (List.all_eq_true.mp h _ (List.mem_ofFn.mpr ⟨i,rfl⟩))

theorem exact_quotient_value {n m : Nat} (actual : Vec n) (e : Lin n m)
    (z : Vec m) (err : Caps m) (safe : RepSafe actual (.quotient e z err))
    (isExact : allZero err = true) : e.apply actual = z := by
  funext i
  have hp := safe i
  rw [allZero_sound _ isExact i] at hp
  omega

theorem native_can_reduce_exactly {n m : Nat} (actual native : Vec n)
    (e : Lin n m) (h : RepSafe actual (.native native : Rep n m)) :
    RepSafe actual (.quotient e (e.apply native) exactCaps) := by
  change native = actual at h
  subst native
  intro i
  simp [exactCaps]

structure FullDecoder (n m : Nat) where
  encoder : Lin n m
  apply : Vec m → Vec n
  verified : ∀ x, apply (encoder.apply x) = x

theorem full_decoder_has_zero_kernel {n m : Nat} (d : FullDecoder n m) :
    ZeroKernel d.encoder := by
  exact (full_state_decoder_iff_zero_kernel _).mp ⟨d.apply,d.verified⟩

/-- Equality of encoder function is the mathematical precondition; Rust
    should compare verified matrix data and current immutable scope. -/
theorem exact_quotient_can_recover_native {n m : Nat} (actual : Vec n) (e : Lin n m)
    (z : Vec m) (cap : Caps m) (d : FullDecoder n m)
    (he : d.encoder = e) (safe : RepSafe actual (.quotient e z cap))
    (zeroCap : allZero cap = true) :
    RepSafe actual (.native (d.apply z) : Rep n m) := by
  change d.apply z = actual
  rw [← exact_quotient_value _ _ _ _ safe zeroCap,← he,d.verified]

/-- Native exact data is an existing recovery source even with no checkpoint
    retained. An authenticated complete checkpoint/history is another. -/
structure Origin where
  run : Nat
  model : Nat
  epoch : Nat
  inputVersion : Nat
  deriving DecidableEq, Repr

structure State (n m : Nat) where
  origin : Origin
  generation : Nat
  contract : Nat
  rep : Rep n m
  checkpointRetained : Bool

def Safe {n m : Nat} (truth : Origin → Vec n) (s : State n m) : Prop :=
  RepSafe (truth s.origin) s.rep

structure ReplaySource {n : Nat} (truth : Origin → Vec n) where
  private mk ::
  target : Origin
  checkpoint : Vec n
  history : List (Affine n n)
  valid : replay history checkpoint = truth target

def certifySource {n : Nat} (truth : Origin → Vec n) (target : Origin)
    (checkpoint : Vec n) (history : List (Affine n n))
    (verified : replay history checkpoint = truth target) : ReplaySource truth :=
  ⟨target,checkpoint,history,verified⟩

def replaceRep {n m : Nat} (s : State n m) (r : Rep n m) : State n m :=
  {s with rep := r, generation := s.generation+1}

def retireCheckpoint {n m : Nat} (s : State n m) : State n m :=
  {s with checkpointRetained:=false, generation:=s.generation+1}

theorem retirement_does_not_change_physical_data {n m : Nat} (s : State n m) :
    (retireCheckpoint s).origin = s.origin ∧
    (retireCheckpoint s).rep = s.rep ∧
    (retireCheckpoint s).contract = s.contract ∧
    (retireCheckpoint s).checkpointRetained = false := by
  simp [retireCheckpoint]

theorem retirement_preserves_safe {n m : Nat} (truth : Origin → Vec n) (s : State n m)
    (safe : Safe truth s) : Safe truth (retireCheckpoint s) := safe

def reduceNative {n m : Nat} (s : State n m) (e : Lin n m) : Option (State n m) :=
  match s.rep with
  | .native x => some (replaceRep s (.quotient e (e.apply x) exactCaps))
  | .quotient _ _ _ => none

theorem reduce_native_preserves_safe {n m : Nat} (truth : Origin → Vec n)
    (s r : State n m) (e : Lin n m) (safe : Safe truth s)
    (h : reduceNative s e = some r) : Safe truth r := by
  cases hs : s.rep with
  | native x =>
    simp [reduceNative,hs] at h
    subst r
    change RepSafe (truth s.origin) (.quotient e (e.apply x) exactCaps)
    have z : RepSafe (truth s.origin) (.native x : Rep n m) := by
      simpa [Safe,hs] using safe
    exact native_can_reduce_exactly _ _ _ z
  | quotient e0 z cap => simp [reduceNative,hs] at h

noncomputable def recoverFromEncoding {n m : Nat} (s : State n m)
    (d : FullDecoder n m) : Option (State n m) := by
  classical
  exact match s.rep with
  | .native _ => some s
  | .quotient e z cap =>
    if d.encoder = e ∧ allZero cap = true then
      some (replaceRep s (.native (d.apply z)))
    else none

theorem recover_encoding_preserves_safe {n m : Nat} (truth : Origin → Vec n)
    (s r : State n m) (d : FullDecoder n m) (safe : Safe truth s)
    (h : recoverFromEncoding s d = some r) : Safe truth r := by
  classical
  cases hs : s.rep with
  | native x =>
    simp [recoverFromEncoding,hs] at h
    subst r
    exact safe
  | quotient e z cap =>
    simp [recoverFromEncoding,hs] at h
    rcases h with ⟨⟨he,hz⟩,hr⟩
    subst r
    have g : RepSafe (truth s.origin) (.quotient e z cap) := by
      simpa [Safe,hs] using safe
    exact exact_quotient_can_recover_native _ _ _ _ _ he g hz

theorem approximate_not_native_by_inverse {n m : Nat} (s : State n m)
    (d : FullDecoder n m) (e : Lin n m) (z : Vec m) (cap : Caps m)
    (current : s.rep = .quotient e z cap) (uncertain : allZero cap = false) :
    recoverFromEncoding s d = none := by
  classical
  simp [recoverFromEncoding,current,uncertain]

/-- Checkpoint/source recovery independent of rank, including from a
    bounded quotient. No source means no permission to reconstruct using a
    fictitious hidden vector. Complete history is part of ReplaySource's
    proof; actual code must authenticate it and check representability. -/
def recoverFromCheckpoint {n m : Nat} {truth : Origin → Vec n}
    (s : State n m) (source : Option (ReplaySource truth)) : Option (State n m) :=
  match source with
  | none => none
  | some cp =>
    if s.checkpointRetained && decide (s.origin = cp.target) then
      some (replaceRep s (.native (replay cp.history cp.checkpoint)))
    else none

theorem checkpoint_recovery_requires_source {n m : Nat} {truth : Origin → Vec n}
    (s r : State n m) (source : Option (ReplaySource truth))
    (h : recoverFromCheckpoint s source = some r) :
    s.checkpointRetained = true ∧ ∃ cp, source = some cp ∧ s.origin = cp.target := by
  cases source with
  | none => simp [recoverFromCheckpoint] at h
  | some c =>
    simp [recoverFromCheckpoint] at h
    exact ⟨h.1.1,c,rfl,h.1.2⟩

theorem checkpoint_recovery_exact {n m : Nat} (truth : Origin → Vec n)
    (s r : State n m) (source : Option (ReplaySource truth))
    (h : recoverFromCheckpoint s source = some r) : Safe truth r := by
  cases source with
  | none => simp [recoverFromCheckpoint] at h
  | some cp =>
    simp [recoverFromCheckpoint] at h
    rcases h with ⟨good,hr⟩
    subst r
    change replay cp.history cp.checkpoint = truth s.origin
    rw [good.2,cp.valid]

theorem retired_source_cannot_restore {n m : Nat} {truth : Origin → Vec n}
    (s : State n m) (x : Option (ReplaySource truth)) :
    recoverFromCheckpoint (retireCheckpoint s) x = none := by
  cases x <;> simp [recoverFromCheckpoint,retireCheckpoint]

/-- Policies are conservative: direct availability from stored native data
    or a verified inverse/complete recovery source. Mathematical uniqueness
    may also follow from extra restrictions or aggregated source information,
    which must then be incorporated into the encoding/verification contract. -/
noncomputable def recoverNative {n m : Nat} {truth : Origin → Vec n}
    (s : State n m) (inverse : Option (FullDecoder n m))
    (checkpoint : Option (ReplaySource truth)) : Option (State n m) := by
  classical
  exact match s.rep with
  | .native _ => some s
  | .quotient _ _ _ =>
    match inverse with
    | none => recoverFromCheckpoint s checkpoint
    | some d =>
      match recoverFromEncoding s d with
      | some r => some r
      | none => recoverFromCheckpoint s checkpoint

theorem native_recover_without_checkpoint {n m : Nat} {truth : Origin → Vec n}
    (s : State n m) (x : Vec n) (h : s.rep = .native x) :
    recoverNative (truth:=truth) s none none = some s := by
  classical
  simp [recoverNative,h]

theorem recover_native_preserves_safe {n m : Nat} (truth : Origin → Vec n)
    (s r : State n m) (inverse : Option (FullDecoder n m))
    (checkpoint : Option (ReplaySource truth)) (safe : Safe truth s)
    (h : recoverNative s inverse checkpoint = some r) : Safe truth r := by
  classical
  cases hs : s.rep with
  | native x =>
    simp [recoverNative,hs] at h
    subst r
    exact safe
  | quotient e z cap =>
    cases inverse with
    | none =>
      simp [recoverNative,hs] at h
      exact checkpoint_recovery_exact truth s r checkpoint h
    | some d =>
      cases hd : recoverFromEncoding s d with
      | none =>
        simp [recoverNative,hs,hd] at h
        exact checkpoint_recovery_exact truth s r checkpoint h
      | some g =>
        simp [recoverNative,hs,hd] at h
        subst r
        exact recover_encoding_preserves_safe truth s g d safe hd

theorem lossy_recovery_without_source_rejected {n m : Nat} {truth : Origin → Vec n}
    (s : State n m) (e : Lin n m) (z : Vec m) (cap : Caps m)
    (h : s.rep = .quotient e z cap) (retired : s.checkpointRetained = false)
    (cp : Option (ReplaySource truth)) :
    recoverNative s none cp = none := by
  classical
  cases cp <;> simp [recoverNative,h,recoverFromCheckpoint,retired]

/-- Availability for the restricted implemented policy. This is NOT a
    universal mathematical impossibility statement when other information or
    extra constraints are retained. Earlier kernel criterion is general. -/
def recoveryAvailable {n m : Nat} {truth : Origin → Vec n}
    (s : State n m) (inverse : Option (FullDecoder n m))
    (checkpoint : Option (ReplaySource truth)) : Prop :=
  match s.rep with
  | .native _ => True
  | .quotient e _ cap =>
    (∃ d, inverse = some d ∧ d.encoder = e ∧ allZero cap = true) ∨
    (∃ cp, checkpoint = some cp ∧ s.checkpointRetained = true ∧ s.origin = cp.target)

theorem recovery_available_iff {n m : Nat} {truth : Origin → Vec n}
    (s : State n m) (inverse : Option (FullDecoder n m))
    (checkpoint : Option (ReplaySource truth)) :
    (∃ r, recoverNative s inverse checkpoint = some r) ↔
      recoveryAvailable s inverse checkpoint := by
  classical
  cases hs : s.rep with
  | native x => simp [recoverNative,recoveryAvailable,hs]
  | quotient e z cap =>
    cases inverse with
    | none =>
      cases checkpoint with
      | none => simp [recoverNative,recoverFromCheckpoint,recoveryAvailable,hs]
      | some cp =>
        by_cases hc : s.checkpointRetained = true ∧ s.origin = cp.target <;>
          simp [recoverNative,recoverFromCheckpoint,recoveryAvailable,hs,hc]
    | some d =>
      by_cases hi : d.encoder = e ∧ allZero cap = true
      · simp [recoverNative,recoverFromEncoding,recoveryAvailable,hs,hi]
      · cases checkpoint with
        | none => simp [recoverNative,recoverFromEncoding,recoverFromCheckpoint,recoveryAvailable,hs,hi]
        | some cp =>
          by_cases hc : s.checkpointRetained = true ∧ s.origin = cp.target <;>
            simp [recoverNative,recoverFromEncoding,recoverFromCheckpoint,recoveryAvailable,hs,hi,hc]

/-- Native state itself can be captured as an exact current-epoch checkpoint.
    The returned proof makes an empty history legitimate at this same epoch.
    A quotient must first be reconstructed, never reinterpreted as full. -/
def captureNativeCheckpoint {n m : Nat} (truth : Origin → Vec n)
    (s : State n m) (safe : Safe truth s) :
    Option (State n m × ReplaySource truth) :=
  match h : s.rep with
  | .native x =>
    let hx : replay [] x = truth s.origin := by
      simpa [Safe,h,RepSafe,replay] using safe
    some ({s with checkpointRetained:=true,generation:=s.generation+1},
          certifySource truth s.origin x [] hx)
  | .quotient _ _ _ => none

theorem native_capture_same_epoch {n m : Nat} (truth : Origin → Vec n)
    (s r : State n m) (safe : Safe truth s) (cp : ReplaySource truth)
    (h : captureNativeCheckpoint truth s safe = some (r,cp)) :
    r.origin = s.origin ∧ r.rep = s.rep ∧ r.contract = s.contract ∧
    r.checkpointRetained = true ∧ cp.target = s.origin ∧ cp.history = [] := by
  cases s with
  | mk o g ctr rep retained =>
    cases rep with
    | native x =>
      simp [captureNativeCheckpoint] at h
      rcases h with ⟨hr,hcp⟩
      subst r
      subst cp
      simp [certifySource]
    | quotient e z cap => simp [captureNativeCheckpoint] at h

theorem quotient_not_native_capture {n m : Nat} (truth : Origin → Vec n)
    (s : State n m) (safe : Safe truth s) (e : Lin n m) (z : Vec m) (cap : Caps m)
    (h : s.rep = .quotient e z cap) :
    captureNativeCheckpoint truth s safe = none := by
  cases s with
  | mk o g ctr rep retained =>
    simp at h
    subst rep
    rfl

def nextOrigin (o : Origin) : Origin :=
  {o with epoch:=o.epoch+1,inputVersion:=o.inputVersion+1}

def advanceNative {n m : Nat} (s : State n m) (step : Affine n n) : Option (State n m) :=
  match s.rep with
  | .native x =>
    some {s with origin:=nextOrigin s.origin,generation:=s.generation+1,
                 rep:=.native (step.eval x)}
  | .quotient _ _ _ => none

theorem native_advance_exact {n m : Nat} (truth : Origin → Vec n)
    (s r : State n m) (step : Affine n n) (safe : Safe truth s)
    (actualStep : step.eval (truth s.origin) = truth (nextOrigin s.origin))
    (h : advanceNative s step = some r) : Safe truth r := by
  cases hs : s.rep with
  | native x =>
    simp [advanceNative,hs] at h
    subst r
    have hx : x=truth s.origin := by simpa [Safe,hs,RepSafe] using safe
    change step.eval x = truth (nextOrigin s.origin)
    rw [hx,actualStep]
  | quotient e z cap => simp [advanceNative,hs] at h

/-- Exact factor needed for advancing a quotient through the same physical
    step. The affine input is included in both sides of the factor identity. -/
theorem exact_quotient_factored_advance {n m : Nat} (actual nextActual : Vec n)
    (e ep : Lin n m) (fullStep : Affine n n) (reducedStep : Affine m m)
    (z : Vec m) (cap : Caps m) (safe : RepSafe actual (.quotient e z cap))
    (exact : allZero cap = true) (sameStep : fullStep.eval actual = nextActual)
    (factor : ∀ x, reducedStep.eval (e.apply x) = ep.apply (fullStep.eval x)) :
    RepSafe nextActual (.quotient ep (reducedStep.eval z) exactCaps) := by
  have hz := exact_quotient_value _ _ _ _ safe exact
  have nextEq : reducedStep.eval z = ep.apply nextActual := by
    rw [← hz,factor,sameStep]
  rw [nextEq]
  intro i
  simp [exactCaps]

/-- Actual errors or rejection return exactly the unchanged old frame. No
    mathematical prediction licenses partial commit, even if selected. -/
def atomicCommit {n m : Nat} (s : State n m) (result : Option (State n m)) : State n m :=
  result.getD s

theorem refusal_unchanged {n m : Nat} (s : State n m)
    (r : Option (State n m)) (refused : r = none) : atomicCommit s r = s := by
  simp [atomicCommit,refused]

theorem atomic_safe {n m : Nat} (truth : Origin → Vec n) (s : State n m)
    (r : Option (State n m)) (safe : Safe truth s)
    (successful : ∀ q, r = some q → Safe truth q) :
    Safe truth (atomicCommit s r) := by
  cases r with
  | none => exact safe
  | some x => exact successful x rfl

/-- A complete sequence may both retire a checkpoint and reduce, but cannot
    then assume a rank-deficient encoding provides arbitrary future targets.
    True recovery availability and encoding sufficiency are separate facts. -/
theorem no_inverse_for_lost_state {n m : Nat} (e : Lin n m)
    (h : Vec n) (lost : e.apply h = zero) (nonzero : h ≠ zero) :
    ¬ ∃ d : FullDecoder n m, d.encoder = e := by
  rintro ⟨d,hd⟩
  apply nonzero
  exact full_decoder_has_zero_kernel d h (hd.symm ▸ lost)

/-! 5. Finite counterexamples and boundaries. -/
def one : Vec 1 := fun _ => 1
def minusOne : Vec 1 := fun _ => -1

theorem one_ne_zero : one ≠ (zero : Vec 1) := by
  intro eq
  have h := congrFun eq (0:Fin 1)
  contradiction

def rank0 : Lin 1 0 := zeroLin 1 0
example : KernelIncluded rank0 (zeroLin 1 1) := by
  intro h he
  rfl
example : ¬ Decodable rank0.apply (identity 1).apply :=
  failed_kernel_witness rank0 (identity 1) one rfl one_ne_zero
example : ¬ Decodable rank0.apply (fun x : Vec 1 => x) :=
  failed_kernel_witness rank0 (identity 1) one rfl one_ne_zero

/-- Rank-zero old encoding can nevertheless answer a future target after a
    verified annihilating transition: that future actually loses all initial
    state dependence. Known input still matters. -/
def eraseAndDrive : Affine 1 1 := ⟨zeroLin 1 1,one⟩
example : KernelIncluded rank0 (pullback [eraseAndDrive] (identity 1)) := by
  intro h he
  rfl
example : Decodable rank0.apply (replay [eraseAndDrive]) :=
  (future_full_state_iff_pullback _ _).mp (by intro h he; rfl)

/-- Unknown input: same exact checkpoint, distinct histories, distinct
    epoch-1 truth. A single decoder of checkpoint data alone cannot answer
    both. A false zero input assumption is not an authenticated history. -/
def idle : Affine 1 1 := ⟨identity 1,zero⟩
def drive : Affine 1 1 := ⟨identity 1,one⟩
example : replay [idle] (zero : Vec 1) 0 = 0 := by decide
example : replay [drive] (zero : Vec 1) 0 = 1 := by decide
theorem unknown_input_ambiguous :
    ¬ ∃ decode : Vec 1 → Vec 1,
      decode zero = replay [idle] zero ∧ decode zero = replay [drive] zero := by
  rintro ⟨d,a,b⟩
  have eq := congrFun (a.symm.trans b) (0:Fin 1)
  contradiction

/-- Same approximate estimate and positive cap allow different true states
    even with an injective encoder. Applying an inverse to the estimate is
    not an exact state recovery. Additional authentic information is needed. -/
def uncertain : Rep 1 1 := .quotient (identity 1) zero (fun _ => 1)
theorem two_truths_same_bound :
    RepSafe one uncertain ∧ RepSafe minusOne uncertain := by
  constructor <;> intro i <;> change (1:Nat) ≤ 1 <;> decide

theorem approximate_inverse_not_exact :
    ¬ ∃ d : Vec 1 → Vec 1, d zero = one ∧ d zero = minusOne := by
  rintro ⟨d,ha,hb⟩
  have eq := congrFun (ha.symm.trans hb) (0:Fin 1)
  contradiction

def o0 : Origin := ⟨1,2,3,4⟩
def truth0 : Origin → Vec 1 := fun _ => one
def s0 : State 1 1 := ⟨o0,0,7,.native one,false⟩
def source0 : ReplaySource truth0 :=
  certifySource truth0 o0 one [] rfl
def quotient0 : State 1 1 :=
  ⟨o0,1,7,uncertain,false⟩
def identityDecoder : FullDecoder 1 1 := ⟨identity 1,id,by intro; rfl⟩

example : Safe truth0 s0 := rfl
example : reduceNative s0 (identity 1) =
    some (replaceRep s0 (.quotient (identity 1) one exactCaps)) := rfl
example : recoverFromCheckpoint quotient0 (some source0) = none := by
  simp [recoverFromCheckpoint,quotient0]
example : recoverFromCheckpoint {quotient0 with checkpointRetained:=true} (some source0) =
    some (replaceRep {quotient0 with checkpointRetained:=true} (.native one)) := by
  simp [recoverFromCheckpoint,quotient0,source0,certifySource,replay]
example : recoverFromCheckpoint {quotient0 with checkpointRetained:=true, origin:={o0 with epoch:=4}} (some source0) = none := by
  simp [recoverFromCheckpoint,quotient0,source0,certifySource,o0]

#print axioms kernel_iff_fiber
#print axioms fiber_iff_decodable
#print axioms kernel_iff_exact_decoder
#print axioms known_history_recovery_iff
#print axioms full_state_decoder_iff_injective
#print axioms full_state_decoder_iff_zero_kernel
#print axioms all_targets_iff_full_state
#print axioms future_full_state_iff_pullback
#print axioms exact_quotient_can_recover_native
#print axioms retirement_preserves_safe
#print axioms recover_native_preserves_safe
#print axioms retired_source_cannot_restore
#print axioms approximate_not_native_by_inverse
#print axioms lossy_recovery_without_source_rejected
#print axioms recovery_available_iff
#print axioms native_capture_same_epoch
#print axioms quotient_not_native_capture
#print axioms native_advance_exact
#print axioms exact_quotient_factored_advance
#print axioms no_inverse_for_lost_state
#print axioms refusal_unchanged
#print axioms atomic_safe
#print axioms unknown_input_ambiguous
#print axioms approximate_inverse_not_exact
end RCWS020
