import Std

namespace WSGV05

/-! Finite abstract semantic model. Checked Rust arithmetic, allocations,
actual timing and authentication of input data are NOT formalized here.
A proved candidate represents the output of an internal verifier, not an
untrusted caller's claim that a number is correct. -/

abbrev Vec (n : Nat) := Fin n → Int
abbrev Caps (n : Nat) := Fin n → Nat

structure Origin where
  run : Nat
  model : Nat
  epoch : Nat
  historyVersion : Nat
  deriving DecidableEq, Repr

structure Key where
  origin : Origin
  contract : Nat
  generation : Nat
  deriving DecidableEq, Repr

inductive BoundMode | eager | lazy | disabled
  deriving DecidableEq, Repr

structure State (n : Nat) where
  key : Key
  estimate : Vec n
  cap : Caps n
  tolerance : Nat
  mode : BoundMode
  envelope : Option Nat
  exactReplayAvailable : Bool

structure Semantics (n : Nat) where
  coord : Origin → Nat → Vec n
  /-- Worst actual observation error of the given estimate over the entire
      specified future observation contract. A model oracle; not inferred
      from a cost estimate, nor a proof of physical prediction. -/
  futureError : Origin → Nat → Vec n → Nat
  hiddenMagnitude : Origin → Nat

def CoordinateSafe {n : Nat} (sem : Semantics n) (s : State n) : Prop :=
  (∀ i, (sem.coord s.key.origin s.key.contract i - s.estimate i).natAbs ≤ s.cap i) ∧
  sem.futureError s.key.origin s.key.contract s.estimate ≤ s.tolerance

def EnvelopeSafe {n : Nat} (sem : Semantics n) (s : State n) : Prop :=
  (∀ b, s.envelope = some b → sem.hiddenMagnitude s.key.origin ≤ b) ∧
  (s.mode = .eager → s.envelope.isSome = true)

def Safe {n : Nat} (sem : Semantics n) (s : State n) : Prop :=
  CoordinateSafe sem s ∧ EnvelopeSafe sem s

/-- Typed result of the trusted complete checkpoint/input replay verifier.
    Real code must keep the issuer private, verify the actual immutable
    model and epoch and actual input history. These proof fields express
    mathematical prerequisites; they cannot be fabricated by setting bools. -/
structure ReplayBound {n : Nat} (sem : Semantics n) where
  private mk ::
  origin : Origin
  cap : Nat
  verified : sem.hiddenMagnitude origin ≤ cap

def certifyReplayBound {n : Nat} (sem : Semantics n) (o : Origin) (b : Nat)
    (proof : sem.hiddenMagnitude o ≤ b) : ReplayBound sem := ⟨o,b,proof⟩

def bumpMode {n : Nat} (s : State n) (target : BoundMode)
    (b : Option Nat) : State n :=
  {s with key := {s.key with generation := s.key.generation+1},
          mode := target, envelope := b}

/-- Configuration changes neither the observation contract, nor the reduced
    estimate, inherited errors, tolerance, current physical epoch or history.
    Eager reactivation is conservatively authorized only by a retained exact
    source and an authenticated same-origin replay bound. -/
def changeMode {n : Nat} {sem : Semantics n} (s : State n)
    (target : BoundMode) (evidence : Option (ReplayBound sem)) : Option (State n) :=
  if target = s.mode then some s else
  match target with
  | .disabled => some (bumpMode s target none)
  | .lazy => some (bumpMode s target none)
  | .eager =>
    match evidence with
    | none => none
    | some rp =>
      if s.exactReplayAvailable && decide (rp.origin = s.key.origin) then
        some (bumpMode s target (some rp.cap))
      else none

def applyMode {n : Nat} {sem : Semantics n} (s : State n)
    (target : BoundMode) (evidence : Option (ReplayBound sem)) : State n :=
  (changeMode s target evidence).getD s

theorem bumpMode_data {n : Nat} (s : State n) (t : BoundMode) (b : Option Nat) :
    (bumpMode s t b).key.origin = s.key.origin ∧
    (bumpMode s t b).key.contract = s.key.contract ∧
    (bumpMode s t b).estimate = s.estimate ∧
    (bumpMode s t b).cap = s.cap ∧
    (bumpMode s t b).tolerance = s.tolerance ∧
    (bumpMode s t b).exactReplayAvailable = s.exactReplayAvailable := by
  simp [bumpMode]

theorem mode_change_retains_coordinates {n : Nat} {sem : Semantics n}
    (s r : State n) (t : BoundMode) (ticket : Option (ReplayBound sem))
    (h : changeMode s t ticket = some r) :
    r.key.origin = s.key.origin ∧ r.key.contract = s.key.contract ∧
    r.estimate = s.estimate ∧ r.cap = s.cap ∧ r.tolerance = s.tolerance ∧
    r.exactReplayAvailable = s.exactReplayAvailable := by
  by_cases same : t = s.mode
  · simp [changeMode,same] at h
    subst r
    simp
  · cases t with
    | disabled =>
      simp [changeMode,same] at h
      subst r
      exact bumpMode_data _ _ _
    | lazy =>
      simp [changeMode,same] at h
      subst r
      exact bumpMode_data _ _ _
    | eager =>
      cases ticket with
      | none => simp [changeMode,same] at h
      | some rp =>
        simp [changeMode,same] at h
        rcases h with ⟨_,hr⟩
        subst r
        exact bumpMode_data _ _ _

theorem mode_change_generation {n : Nat} {sem : Semantics n}
    (s r : State n) (t : BoundMode) (ticket : Option (ReplayBound sem))
    (changed : t ≠ s.mode) (h : changeMode s t ticket = some r) :
    r.key.generation = s.key.generation + 1 := by
  cases t with
  | disabled => simp [changeMode,changed] at h; subst r; rfl
  | lazy => simp [changeMode,changed] at h; subst r; rfl
  | eager =>
    cases ticket with
    | none => simp [changeMode,changed] at h
    | some rp =>
      simp [changeMode,changed] at h
      rcases h with ⟨_,hr⟩
      subst r
      rfl

theorem mode_refusal_unchanged {n : Nat} {sem : Semantics n}
    (s : State n) (t : BoundMode) (rp : Option (ReplayBound sem))
    (h : changeMode s t rp = none) : applyMode s t rp = s := by
  simp [applyMode,h]

theorem eager_reactivation_requires_source {n : Nat} {sem : Semantics n}
    (s r : State n) (ticket : Option (ReplayBound sem))
    (old : s.mode ≠ .eager) (h : changeMode s .eager ticket = some r) :
    s.exactReplayAvailable = true ∧
    ∃ rp, ticket = some rp ∧ rp.origin = s.key.origin ∧ r.envelope = some rp.cap := by
  have hn : BoundMode.eager ≠ s.mode := Ne.symm old
  cases ticket with
  | none => simp [changeMode, hn] at h
  | some rp =>
    simp [changeMode,hn] at h
    rcases h with ⟨good,hr⟩
    subst r
    exact ⟨good.1,rp,rfl,good.2,rfl⟩

theorem mode_change_preserves_safe {n : Nat} (sem : Semantics n)
    (s r : State n) (t : BoundMode) (ticket : Option (ReplayBound sem))
    (hs : Safe sem s) (h : changeMode s t ticket = some r) : Safe sem r := by
  have d := mode_change_retains_coordinates s r t ticket h
  have hc : CoordinateSafe sem r := by
    unfold CoordinateSafe
    rw [d.1,d.2.1,d.2.2.1,d.2.2.2.1,d.2.2.2.2.1]
    exact hs.1
  refine ⟨hc,?_⟩
  by_cases same : t = s.mode
  · simp [changeMode,same] at h
    subst r
    exact hs.2
  · cases t with
    | disabled =>
      simp [changeMode,same] at h
      subst r
      simp [EnvelopeSafe,bumpMode]
    | lazy =>
      simp [changeMode,same] at h
      subst r
      simp [EnvelopeSafe,bumpMode]
    | eager =>
      cases ticket with
      | none => simp [changeMode,same] at h
      | some rp =>
        simp [changeMode,same] at h
        rcases h with ⟨good,hr⟩
        subst r
        simp [EnvelopeSafe,bumpMode,← good.2,rp.verified]

/-- A successful mode-only change renders old-key prepared candidates stale,
    even though the physical epoch and state are unchanged. -/
theorem changed_mode_key_stale {n : Nat} {sem : Semantics n}
    (s r : State n) (t : BoundMode) (ticket : Option (ReplayBound sem))
    (change : t ≠ s.mode) (h : changeMode s t ticket = some r) :
    r.key ≠ s.key := by
  intro eq
  have hg := congrArg Key.generation eq
  rw [mode_change_generation s r t ticket change h] at hg
  omega

/-! Admission-before-cost. Routes that need an exact source cannot be
    invented. A fresh approximate projection additionally requires an
    authenticated absolute envelope; bounded algebraic transport of existing
    uncertainty is distinct and does not magically create or erase it. -/
inductive Route | exactRebind | boundedRebind | partialReplay | directReplay | approximate
  deriving DecidableEq, Repr

def needsReplay : Route → Bool
  | .partialReplay | .directReplay => true
  | _ => false

inductive Policy | exactOnly | bounded
  deriving DecidableEq, Repr

structure Request where
  targetContract : Nat
  tolerance : Nat
  policy : Policy
  workLimit : Nat
  deriving DecidableEq, Repr

def zeroCaps {n : Nat} (e : Caps n) : Bool :=
  (List.ofFn e).all (fun c => decide (c=0))

theorem zeroCaps_sound {n : Nat} (c : Caps n) (h : zeroCaps c = true) : ∀ i, c i = 0 := by
  intro i
  have hm : c i ∈ List.ofFn c := List.mem_ofFn.mpr ⟨i,rfl⟩
  have hh : decide (c i = 0) = true := List.all_eq_true.mp h _ hm
  exact of_decide_eq_true hh

/-- Lazy replay and eager stored envelopes are mathematically different
    sources; both must be current, and Disabled refuses new approximation.
    A lazy cache at the current epoch, if implemented, must carry its own
    same-origin authenticated witness. -/
def boundAvailable {n : Nat} {sem : Semantics n} (s : State n)
    (ticket : Option (ReplayBound sem)) : Bool :=
  match s.mode with
  | .disabled => false
  | .eager => s.envelope.isSome
  | .lazy =>
    s.exactReplayAvailable &&
     (match ticket with | none => false | some rp => decide (rp.origin = s.key.origin))

theorem disabled_no_bound {n : Nat} {sem : Semantics n} (s : State n)
    (rp : Option (ReplayBound sem)) (h : s.mode = .disabled) :
    boundAvailable s rp = false := by simp [boundAvailable,h]

theorem usable_bound_sound {n : Nat} (sem : Semantics n) (s : State n)
    (rp : Option (ReplayBound sem)) (hs : EnvelopeSafe sem s)
    (h : boundAvailable s rp = true) : ∃ b, sem.hiddenMagnitude s.key.origin ≤ b := by
  cases hm : s.mode with
  | disabled => simp [boundAvailable,hm] at h
  | eager =>
    cases henv : s.envelope with
    | none => simp [boundAvailable,hm,henv] at h
    | some b => exact ⟨b,hs.1 b henv⟩
  | lazy =>
    cases rp with
    | none => simp [boundAvailable,hm] at h
    | some t =>
      simp [boundAvailable,hm] at h
      exact ⟨t.cap,h.2 ▸ t.verified⟩

/-- Internal verifier result. proof fields certify actual mathematical
    prerequisites for the origin's immutable staged model/input history.
    Work and score are merely estimates. Neither authorizes computation. -/
structure Candidate {n : Nat} (sem : Semantics n) where
  private mk ::
  origin : Key
  targetContract : Nat
  route : Route
  estimate : Vec n
  cap : Caps n
  observationBound : Nat
  work : Nat
  predicted : Nat
  coordVerified : ∀ i, (sem.coord origin.origin targetContract i - estimate i).natAbs ≤ cap i
  observationVerified : sem.futureError origin.origin targetContract estimate ≤ observationBound

def certifyCandidate {n : Nat} (sem : Semantics n)
    (o : Key) (target : Nat) (route : Route) (estimate : Vec n) (cap : Caps n)
    (obsBound work predicted : Nat)
    (coordinateProof : ∀ i, (sem.coord o.origin target i - estimate i).natAbs ≤ cap i)
    (observationProof : sem.futureError o.origin target estimate ≤ obsBound) :
    Candidate sem :=
  ⟨o,target,route,estimate,cap,obsBound,work,predicted,coordinateProof,observationProof⟩

def permittedPolicy {n : Nat} {sem : Semantics n}
    (req : Request) (c : Candidate sem) : Bool :=
  match req.policy with
  | .bounded => true
  | .exactOnly => decide (c.route ≠ .approximate) && zeroCaps c.cap

def admission {n : Nat} {sem : Semantics n} (s : State n) (req : Request)
    (ticket : Option (ReplayBound sem)) (c : Candidate sem) : Bool :=
  decide (s.key = c.origin) && decide (req.targetContract = c.targetContract) &&
  (!needsReplay c.route || s.exactReplayAvailable) &&
  (decide (c.route ≠ .approximate) || boundAvailable s ticket) &&
  permittedPolicy req c &&
  decide (c.observationBound ≤ req.tolerance) &&
  decide (c.work ≤ req.workLimit)

theorem admitted_context {n : Nat} {sem : Semantics n} (s : State n) (req : Request)
    (ticket : Option (ReplayBound sem)) (c : Candidate sem)
    (h : admission s req ticket c = true) :
    s.key = c.origin ∧ req.targetContract = c.targetContract := by
  simp [admission] at h
  exact h.1.1.1.1.1

theorem admitted_needs_replay {n : Nat} {sem : Semantics n} (s : State n) (req : Request)
    (ticket : Option (ReplayBound sem)) (c : Candidate sem)
    (h : admission s req ticket c = true) (need : needsReplay c.route = true) :
    s.exactReplayAvailable = true := by
  simp [admission,need] at h
  exact h.1.1.1.1.2

theorem admitted_approx_needs_bound {n : Nat} {sem : Semantics n} (s : State n) (req : Request)
    (ticket : Option (ReplayBound sem)) (c : Candidate sem)
    (h : admission s req ticket c = true) (fresh : c.route = .approximate) :
    boundAvailable s ticket = true := by
  simp [admission,fresh] at h
  exact h.1.1.1.2

theorem disabled_rejects_approximate {n : Nat} {sem : Semantics n}
    (s : State n) (req : Request) (ticket : Option (ReplayBound sem))
    (c : Candidate sem) (disabled : s.mode = .disabled) (approx : c.route = .approximate) :
    admission s req ticket c = false := by
  simp [admission,approx,boundAvailable,disabled]

theorem admitted_budget {n : Nat} {sem : Semantics n} (s : State n) (req : Request)
    (ticket : Option (ReplayBound sem)) (c : Candidate sem)
    (h : admission s req ticket c = true) :
    c.observationBound ≤ req.tolerance ∧ c.work ≤ req.workLimit := by
  simp [admission] at h
  exact ⟨h.1.2,h.2⟩

theorem admitted_exact_only {n : Nat} {sem : Semantics n} (s : State n) (req : Request)
    (ticket : Option (ReplayBound sem)) (c : Candidate sem)
    (h : admission s req ticket c = true) (pol : req.policy = .exactOnly) :
    ∀ i, sem.coord c.origin.origin c.targetContract i = c.estimate i := by
  have hz : zeroCaps c.cap = true := by
    simp [admission,permittedPolicy,pol] at h
    exact h.1.1.2.2
  intro i
  have cap0 := zeroCaps_sound _ hz i
  have hp := c.coordVerified i
  rw [cap0] at hp
  omega

theorem admitted_exact_no_fresh_approx {n : Nat} {sem : Semantics n} (s : State n)
    (req : Request) (ticket : Option (ReplayBound sem)) (c : Candidate sem)
    (h : admission s req ticket c = true) (pol : req.policy = .exactOnly) :
    c.route ≠ .approximate := by
  simp [admission,permittedPolicy,pol] at h
  exact h.1.1.2.1

/-- An ordinary integer score is a caller-selected ranking preference,
    e.g. predicted work, or a conservative heuristic score. The theorem is
    only about the provided finite set and this score, not actual time or
    all future routes. Tie order is specified by the list order. -/
def best {α : Type} (admit : α→Bool) (score : α→Nat) : List α → Option α
  | [] => none
  | a::as =>
    if admit a then
      match best admit score as with
      | none => some a
      | some b => if score a ≤ score b then some a else some b
    else best admit score as

theorem best_some_admitted {α : Type} (admit : α→Bool) (score : α→Nat)
    (xs : List α) (c : α) (h : best admit score xs = some c) :
    c ∈ xs ∧ admit c = true := by
  induction xs with
  | nil => simp [best] at h
  | cons a as ih =>
    cases ha : admit a with
    | false =>
      simp [best,ha] at h
      have g := ih h
      exact ⟨by simp [g.1],g.2⟩
    | true =>
      cases hb : best admit score as with
      | none =>
        simp [best,ha,hb] at h
        subst c
        simp [ha]
      | some b =>
        by_cases hc : score a ≤ score b
        · simp [best,ha,hb,hc] at h
          subst c
          simp [ha]
        · simp [best,ha,hb,hc] at h
          have g := ih (hb.trans (congrArg some h))
          exact ⟨by simp [g.1],g.2⟩

theorem best_none_iff {α : Type} (admit : α→Bool) (score : α→Nat)
    (xs : List α) : best admit score xs = none ↔ ∀ c ∈ xs, admit c = false := by
  induction xs with
  | nil => simp [best]
  | cons a as ih =>
    cases ha : admit a with
    | false => simp [best,ha,ih]
    | true =>
      constructor
      · intro h
        cases hb : best admit score as with
        | none => simp [best,ha,hb] at h
        | some b =>
          by_cases hc : score a ≤ score b <;> simp [best,ha,hb,hc] at h
      · intro h
        have z := h a (by simp)
        simp [ha] at z

theorem best_score_minimum {α : Type} (admit : α→Bool) (score : α→Nat)
    (xs : List α) (c : α) (h : best admit score xs = some c) :
    ∀ b ∈ xs, admit b = true → score c ≤ score b := by
  induction xs generalizing c with
  | nil => simp [best] at h
  | cons a as ih =>
    intro q hq had
    cases ha : admit a with
    | false =>
      simp [best,ha] at h
      cases List.mem_cons.mp hq with
      | inl e => subst q; simp [ha] at had
      | inr hm => exact ih c h q hm had
    | true =>
      cases hb : best admit score as with
      | none =>
        simp [best,ha,hb] at h
        subst c
        cases List.mem_cons.mp hq with
        | inl e => subst q; exact Nat.le_refl _
        | inr qt =>
          have hh := (best_none_iff admit score as).mp hb q qt
          simp [had] at hh
      | some b =>
        have lo := ih b hb
        by_cases hc : score a ≤ score b
        · simp [best,ha,hb,hc] at h
          subst c
          cases List.mem_cons.mp hq with
          | inl e => subst q; exact Nat.le_refl _
          | inr hm => exact Nat.le_trans hc (lo q hm had)
        · simp [best,ha,hb,hc] at h
          subst c
          cases List.mem_cons.mp hq with
          | inl e => subst q; omega
          | inr hm => exact lo q hm had

def choose {n : Nat} {sem : Semantics n} (s : State n) (req : Request)
    (ticket : Option (ReplayBound sem)) (score : Candidate sem → Nat)
    (candidates : List (Candidate sem)) : Option (Candidate sem) :=
  best (admission s req ticket) score candidates

theorem choose_only_admitted {n : Nat} {sem : Semantics n} (s : State n) (req : Request)
    (t : Option (ReplayBound sem)) (score : Candidate sem → Nat)
    (xs : List (Candidate sem)) (c : Candidate sem)
    (h : choose s req t score xs = some c) :
    c ∈ xs ∧ admission s req t c = true :=
  best_some_admitted _ _ xs c h

theorem choose_minimum_admitted {n : Nat} {sem : Semantics n} (s : State n) (req : Request)
    (t : Option (ReplayBound sem)) (score : Candidate sem → Nat)
    (xs : List (Candidate sem)) (c : Candidate sem)
    (h : choose s req t score xs = some c) :
    ∀ b ∈ xs, admission s req t b = true → score c ≤ score b :=
  best_score_minimum _ _ xs c h

theorem choose_none_iff {n : Nat} {sem : Semantics n} (s : State n) (req : Request)
    (t : Option (ReplayBound sem)) (score : Candidate sem → Nat)
    (xs : List (Candidate sem)) :
    choose s req t score xs = none ↔ ∀ c ∈ xs, admission s req t c = false :=
  best_none_iff _ _ xs

def commit {n : Nat} {sem : Semantics n} (s : State n) (req : Request)
    (c : Candidate sem) : State n :=
  { s with
    key:={s.key with contract:=c.targetContract, generation:=s.key.generation+1}
    estimate:=c.estimate, cap:=c.cap, tolerance:=req.tolerance }

theorem commit_preserves_physical_source {n : Nat} {sem : Semantics n}
    (s : State n) (req : Request) (c : Candidate sem) :
    (commit s req c).key.origin = s.key.origin ∧
    (commit s req c).key.generation = s.key.generation+1 ∧
    (commit s req c).mode = s.mode ∧
    (commit s req c).envelope = s.envelope ∧
    (commit s req c).exactReplayAvailable = s.exactReplayAvailable := by
  simp [commit]

theorem admitted_commit_safe {n : Nat} (sem : Semantics n) (s : State n) (req : Request)
    (ticket : Option (ReplayBound sem)) (c : Candidate sem)
    (hs : Safe sem s) (h : admission s req ticket c = true) :
    Safe sem (commit s req c) := by
  have k := (admitted_context s req ticket c h).1
  have obs := (admitted_budget s req ticket c h).1
  have oc : s.key.origin = c.origin.origin := congrArg Key.origin k
  refine ⟨⟨?_,?_⟩,?_⟩
  · intro i
    simp only [commit]
    rw [oc]
    exact c.coordVerified i
  · simp only [commit]
    rw [oc]
    exact Nat.le_trans c.observationVerified obs
  · exact hs.2

def execute {n : Nat} {sem : Semantics n} (s : State n) (req : Request)
    (ticket : Option (ReplayBound sem)) (score : Candidate sem → Nat)
    (xs : List (Candidate sem)) : State n :=
  match choose s req ticket score xs with
  | none => s
  | some c => commit s req c

theorem refusal_unchanged {n : Nat} {sem : Semantics n} (s : State n) (req : Request)
    (t : Option (ReplayBound sem)) (score : Candidate sem → Nat)
    (xs : List (Candidate sem)) (h : choose s req t score xs = none) :
    execute s req t score xs = s := by simp [execute,h]

theorem execute_safe {n : Nat} (sem : Semantics n) (s : State n) (req : Request)
    (ticket : Option (ReplayBound sem)) (score : Candidate sem → Nat)
    (xs : List (Candidate sem)) (hs : Safe sem s) :
    Safe sem (execute s req ticket score xs) := by
  cases hc : choose s req ticket score xs with
  | none => simpa [execute,hc] using hs
  | some c =>
    simp [execute,hc]
    exact admitted_commit_safe sem s req ticket c hs (choose_only_admitted _ _ _ _ _ _ hc).2

/-! Independent finite counterexamples to overclaiming the cost heuristic. -/
structure AbstractRoute where
  admissible : Bool
  estimate : Nat
  actual : Nat
  deriving DecidableEq, Repr

def cheapUnavailable : AbstractRoute := ⟨false,1,1⟩
def retained : AbstractRoute := ⟨true,10,10⟩
example : best AbstractRoute.admissible AbstractRoute.estimate [cheapUnavailable,retained] =
    some retained := by decide
example : best (fun _ => true) AbstractRoute.estimate [cheapUnavailable,retained] =
    some cheapUnavailable := by decide

/-- Predicted lower cost does not imply actual lower time. -/
def optimistic : AbstractRoute := ⟨true,1,100⟩
def conservative : AbstractRoute := ⟨true,4,4⟩
example : best AbstractRoute.admissible AbstractRoute.estimate [optimistic,conservative] =
    some optimistic := by decide
example : optimistic.actual > conservative.actual := by decide

/-- Local choice without checking later availability can strand the runtime. -/
structure RouteSequence where
  nowCost : Nat
  retainsExact : Bool
  futureCost : Nat
  deriving DecidableEq, Repr
def drop : RouteSequence := ⟨1,false,0⟩
def keep : RouteSequence := ⟨3,true,2⟩
example : best (fun _ => true) RouteSequence.nowCost [drop,keep] = some drop := by decide
example : best RouteSequence.retainsExact RouteSequence.nowCost [drop,keep] = some keep := by decide
/-- A future forecast can reverse a ranking even with both paths retained. -/
example : (1 + 100 : Nat) > 3 + 2 := by decide

structure ForecastPath where
  now : Nat
  estimatedFuture : Nat
  realizedFuture : Nat
  deriving DecidableEq, Repr

def shortSighted : ForecastPath := ⟨1,1,100⟩
def stable : ForecastPath := ⟨3,2,2⟩

def forecastScore (p : ForecastPath) : Nat := p.now + p.estimatedFuture
def actualScore (p : ForecastPath) : Nat := p.now + p.realizedFuture
example : best (fun _ => true) forecastScore [shortSighted,stable] = some shortSighted := by decide
example : actualScore shortSighted > actualScore stable := by decide

/-- The route of least immediate cost can make exact replay unavailable.
    Admission for the next request must be re-evaluated against retained
    capabilities, regardless of its predicted cost. -/
def futureReplayAdmission (p : RouteSequence) : Bool := p.retainsExact
example : best (fun (_ : Nat) => futureReplayAdmission drop) (fun j => j) [1,2] = none := by decide
example : best (fun (_ : Nat) => futureReplayAdmission keep) (fun j => j) [1,2] = some 1 := by decide

def o0 : Origin := ⟨1,2,3,4⟩
def key0 : Key := ⟨o0,7,9⟩
def sem0 : Semantics 1 := ⟨fun _ _ _ => 5, fun _ _ x => (5-x 0).natAbs, fun _ => 10⟩
def state0 : State 1 := ⟨key0,fun _=>3,fun _=>2,2,.disabled,none,true⟩
def ticket0 : ReplayBound sem0 := certifyReplayBound sem0 o0 10 (by decide)
example : (applyMode state0 .eager (some ticket0)).cap 0 = 2 := by decide
example : (applyMode state0 .eager (some ticket0)).tolerance = 2 := by decide
example : (applyMode state0 .eager (some ticket0)).key.generation = 10 := by decide
example : (applyMode state0 .eager (some ticket0)).key.origin.epoch = 3 := by decide
example : (applyMode (sem:=sem0) state0 .eager none).mode = .disabled := by decide
example : (applyMode {state0 with exactReplayAvailable:=false} .eager (some ticket0)).mode =
    .disabled := by decide
example : (applyMode state0 .eager (some (certifyReplayBound sem0 {o0 with epoch:=4} 10 (by decide)))).mode =
    .disabled := by decide
example : ¬ CoordinateSafe sem0 {state0 with cap:=fun _=>0} := by
  intro h
  have z := h.1 (0 : Fin 1)
  contradiction

def candidate0 : Candidate sem0 := certifyCandidate sem0 key0 8 .approximate
    (fun _=>3) (fun _=>2) 2 1 1 (by intro i; change (2:Int).natAbs ≤ 2; decide) (by decide)
def req0 : Request := ⟨8,2,.bounded,10⟩
example : admission state0 req0 (some ticket0) candidate0 = false := by decide
example : admission {state0 with mode:=.lazy} req0 (some ticket0) candidate0 = true := by decide
example : admission {state0 with mode:=.lazy} {req0 with policy:=.exactOnly} (some ticket0) candidate0 = false := by decide
example : admission {state0 with mode:=.lazy,key:={key0 with generation:=10}}
    req0 (some ticket0) candidate0 = false := by decide

#print axioms mode_change_retains_coordinates
#print axioms mode_change_generation
#print axioms mode_refusal_unchanged
#print axioms eager_reactivation_requires_source
#print axioms mode_change_preserves_safe
#print axioms changed_mode_key_stale
#print axioms usable_bound_sound
#print axioms disabled_rejects_approximate
#print axioms admitted_exact_only
#print axioms admitted_exact_no_fresh_approx
#print axioms best_some_admitted
#print axioms best_none_iff
#print axioms best_score_minimum
#print axioms choose_only_admitted
#print axioms choose_minimum_admitted
#print axioms choose_none_iff
#print axioms commit_preserves_physical_source
#print axioms admitted_commit_safe
#print axioms refusal_unchanged
#print axioms execute_safe
end WSGV05
