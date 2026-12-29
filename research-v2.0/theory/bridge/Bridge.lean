import Std
namespace Bridge

inductive Mode where | direct | bounded deriving DecidableEq, Repr

structure Key where
  run : Nat
  model : Nat
  epoch : Nat
  generation : Nat
  deriving DecidableEq, Repr

/-- Private state is represented abstractly. The Rust owner must enforce
    uniqueness of run/model tokens, immutability and access control separately. -/
structure Run (S I : Type) where
  run : Nat
  model : Nat
  step : S → I → S
  initial : S
  initialSlots : Nat
  inputSlots : I → Nat
  history : List I
  mode : Mode
  generation : Nat
  sourceCap : Nat

def replay {S I : Type} (r : Run S I) : S := r.history.foldl r.step r.initial
def epoch {S I : Type} (r : Run S I) := r.history.length
def key {S I : Type} (r : Run S I) : Key := ⟨r.run,r.model,epoch r,r.generation⟩
def historySlots {I : Type} (cost : I → Nat) : List I → Nat
  | [] => 0
  | u::us => cost u + historySlots cost us
def privateSlots {S I : Type} (r : Run S I) :=
  r.initialSlots + historySlots r.inputSlots r.history
def totalSlots {S I : Type} (r : Run S I) :=
  match r.mode with
  | .direct => privateSlots r
  | .bounded => privateSlots r + privateSlots r

/-- Same actual history and deterministic model reconstruct the same state.
    Matching dimensions or a claimed key alone do not suffice. -/
theorem replay_deterministic {S I : Type} (a b : Run S I)
    (hs : a.step = b.step) (hx : a.initial = b.initial) (hh : a.history = b.history) :
    replay a = replay b := by simp [replay, hs, hx, hh]

def appended {S I : Type} (r : Run S I) (u : I) : Run S I :=
  { r with history := r.history ++ [u] }

theorem replay_extension {S I : Type} (r : Run S I) (u : I) :
    replay (appended r u) = r.step (replay r) u := by
  simp [appended, replay, List.foldl_append]

/-- Every accepted input adds exactly its own source slots once to private
    history; the persistent active bounded copy is counted separately. -/
theorem append_private_slots {S I : Type} (r : Run S I) (u : I) :
    privateSlots (appended r u) = privateSlots r + r.inputSlots u := by
  have hh : ∀ xs : List I, historySlots r.inputSlots (xs ++ [u]) =
      historySlots r.inputSlots xs + r.inputSlots u := by
    intro xs
    induction xs with
    | nil => simp [historySlots]
    | cons a as ih => simp [historySlots, ih, Nat.add_assoc]
  simp [privateSlots, appended, hh, Nat.add_assoc]

theorem append_epoch {S I : Type} (r : Run S I) (u : I) :
    epoch (appended r u) = epoch r + 1 := by simp [appended, epoch]

/-- Admission bool represents result of active-branch verification and commit;
    caller cannot supply a successful branch result without performing it in real code. -/
def advance {S I : Type} (r : Run S I) (u : I) (admitted : Bool) : Option (Run S I) :=
  if admitted = true ∧ totalSlots (appended r u) ≤ r.sourceCap then some (appended r u) else none

theorem advance_spec {S I : Type} (r out : Run S I) (u : I) (admitted : Bool)
    (h : advance r u admitted = some out) :
    admitted = true ∧ out.history = r.history ++ [u] ∧
    replay out = r.step (replay r) u ∧ epoch out = epoch r+1 ∧
    totalSlots out ≤ r.sourceCap := by
  by_cases ha : admitted = true ∧ totalSlots (appended r u) ≤ r.sourceCap
  · have he : appended r u = out := by simpa [advance,ha] using h
    subst out
    exact ⟨ha.1, rfl, replay_extension r u, append_epoch r u, ha.2⟩
  · simp [advance,ha] at h

theorem advance_resource_refusal {S I : Type} (r : Run S I) (u : I) (b : Bool)
    (h : r.sourceCap < totalSlots (appended r u)) :
    advance r u b = none := by
  simp [advance, Nat.not_le_of_gt h]

theorem rejected_branch_refusal {S I : Type} (r : Run S I) (u : I) :
    advance r u false = none := by simp [advance]

def commitOrKeep {S I : Type} (r : Run S I) (o : Option (Run S I)) :=
  o.getD r
theorem refusal_atomic {S I : Type} (r : Run S I) (o : Option (Run S I)) (h : o = none) :
    commitOrKeep r o = r := by simp [commitOrKeep, h]

/-- A routing-name change does not modify current contents or error evidence. -/
structure Observation where
  estimate : Int
  cap : Nat
  deriving DecidableEq, Repr

def Contains (o : Observation) (truth : Int) : Prop :=
  (o.estimate - truth).natAbs ≤ o.cap

def lower (o : Observation) := o.estimate - (o.cap : Int)
def upper (o : Observation) := o.estimate + (o.cap : Int)

theorem contains_iff_interval (o : Observation) (truth : Int) :
    Contains o truth ↔ lower o ≤ truth ∧ truth ≤ upper o := by
  constructor
  · intro h
    have hn : (o.estimate-truth).natAbs ≤ o.cap := h
    unfold lower upper
    omega
  · intro h
    change (o.estimate-truth).natAbs ≤ o.cap
    unfold lower upper at h
    omega

inductive Classification where
  | heard | notHeard | uncertain
  deriving DecidableEq, Repr

/-- Inclusive threshold: heard iff true observed scalar >= threshold. -/
def classify (o : Observation) (threshold : Int) : Classification :=
  if threshold ≤ lower o then .heard
  else if upper o < threshold then .notHeard else .uncertain

theorem heard_sound (o : Observation) (threshold truth : Int)
    (hc : Contains o truth) (h : classify o threshold = .heard) : threshold ≤ truth := by
  have hin := (contains_iff_interval o truth).mp hc
  by_cases hl : threshold ≤ lower o
  · exact Int.le_trans hl hin.1
  · by_cases hu : upper o < threshold <;> simp [classify,hl,hu] at h

theorem not_heard_sound (o : Observation) (threshold truth : Int)
    (hc : Contains o truth) (h : classify o threshold = .notHeard) : truth < threshold := by
  have hin := (contains_iff_interval o truth).mp hc
  by_cases hl : threshold ≤ lower o
  · simp [classify,hl] at h
  · by_cases hu : upper o < threshold
    · exact Int.lt_of_le_of_lt hin.2 hu
    · simp [classify,hl,hu] at h

/-- Both classifications possible for the interval alone, when uncertain.
    Physical constraints not modeled may rule out one endpoint. -/
theorem uncertain_witnesses (o : Observation) (threshold : Int)
    (h : classify o threshold = .uncertain) :
    ∃ a b : Int, Contains o a ∧ Contains o b ∧ a < threshold ∧ threshold ≤ b := by
  unfold classify at h
  have hl : lower o < threshold := by
    by_cases hn : threshold ≤ lower o
    · simp [hn] at h
    · omega
  have hu : threshold ≤ upper o := by
    by_cases hn : upper o < threshold
    · simp [Int.not_le.mpr hl, hn] at h
    · omega
  have horder : lower o ≤ upper o := by unfold lower upper; omega
  exact ⟨lower o,upper o,(contains_iff_interval o _).mpr ⟨Int.le_refl _,horder⟩,
    (contains_iff_interval o _).mpr ⟨horder,Int.le_refl _⟩,hl,hu⟩
end Bridge

namespace Bridge
/-- Evidence of authentic replay from the exact source of THIS run. Merely
    matching key or result hash cannot construct the proof obligations. -/
structure NativeProof {S I : Type} (r : Run S I) where
  expected : Key
  checkpoint : S
  actualLog : List I
  reconstructed : S
  sameInitial : checkpoint = r.initial
  sameLog : actualLog = r.history
  realReplay : reconstructed = actualLog.foldl r.step checkpoint

def authenticatedReplay {S I : Type} (r : Run S I) : NativeProof r :=
  ⟨key r, r.initial, r.history, replay r, rfl, rfl, rfl⟩

theorem authentic_replay_exact {S I : Type} (r : Run S I) (p : NativeProof r) :
    p.reconstructed = replay r := by
  simp [replay,p.realReplay,p.sameLog,p.sameInitial]

/-- Internal physical-route bookkeeping only. Does not mutate retained input
    history, and does not carry a witness that approximation became exact. -/
def routed {S I : Type} (r : Run S I) (mode : Mode) : Run S I :=
  { r with mode := mode, generation := r.generation+1 }

/-- Initial exact-to-bounded bridge requires zero-error observation agreement
    and charges both persistent replay source copies before publishing state. -/
def enterBounded {S I : Type} (r : Run S I) (observe : S → Int) (o : Observation) : Option (Run S I) :=
  if r.mode = .direct ∧ o.estimate = observe (replay r) ∧ o.cap = 0 ∧
      totalSlots (routed r .bounded) ≤ r.sourceCap then
    some (routed r .bounded)
  else none

theorem enter_bounded_preserves_source {S I : Type} (r out : Run S I) (observe : S → Int)
    (o : Observation) (h : enterBounded r observe o = some out) :
    out.mode = .bounded ∧ out.history = r.history ∧ epoch out = epoch r ∧
    replay out = replay r ∧ o.estimate = observe (replay out) ∧ o.cap = 0 ∧
    totalSlots out = privateSlots r + privateSlots r ∧ totalSlots out ≤ r.sourceCap ∧
    out.generation = r.generation+1 := by
  by_cases ha : r.mode = .direct ∧ o.estimate = observe (replay r) ∧ o.cap = 0 ∧
    totalSlots (routed r .bounded) ≤ r.sourceCap
  · have he : routed r .bounded = out := by simpa [enterBounded,ha] using h
    subst out
    exact ⟨rfl,rfl,rfl,rfl,ha.2.1,ha.2.2.1,rfl,ha.2.2.2,rfl⟩
  · simp [enterBounded,ha] at h

/-- Enter exact direct mode only after genuine replay and old certified interval
    check at the same epoch. The old estimate/cap themselves are not transformed
    into exact state. A missing certificate is a refusal. -/
def recoverDirect {S I : Type} (r : Run S I) (observe : S → Int) (old : Observation)
    (p : Option (NativeProof r)) : Option (Run S I) :=
  match p with
  | none => none
  | some proof =>
    if r.mode = .bounded ∧ proof.expected = key r ∧
       (old.estimate-observe proof.reconstructed).natAbs ≤ old.cap ∧
       totalSlots (routed r .direct) ≤ r.sourceCap then
      some (routed r .direct)
    else none

theorem recovery_sound {S I : Type} (r out : Run S I) (observe : S → Int)
    (old : Observation) (p : Option (NativeProof r))
    (h : recoverDirect r observe old p = some out) :
    out.mode = .direct ∧ out.history = r.history ∧ epoch out = epoch r ∧
    replay out = replay r ∧ Contains old (observe (replay out)) ∧
    totalSlots out = privateSlots r ∧ totalSlots out ≤ r.sourceCap ∧
    out.generation = r.generation+1 := by
  cases p with
  | none => simp [recoverDirect] at h
  | some p =>
    by_cases ha : r.mode = .bounded ∧ p.expected = key r ∧
       (old.estimate-observe p.reconstructed).natAbs ≤ old.cap ∧
       totalSlots (routed r .direct) ≤ r.sourceCap
    · have he : routed r .direct = out := by simpa [recoverDirect,ha] using h
      subst out
      have hc : Contains old (observe (replay r)) := by
        simpa [Contains, ← authentic_replay_exact r p] using ha.2.2.1
      exact ⟨rfl,rfl,rfl,rfl,hc,rfl,ha.2.2.2,rfl⟩
    · simp [recoverDirect,ha] at h

theorem recovery_refuses_unverified {S I : Type} (r : Run S I) (observe : S → Int)
    (old : Observation) :
    recoverDirect r observe old none = none ∧
    (∀ p : NativeProof r, p.expected ≠ key r → recoverDirect r observe old (some p) = none) ∧
    (∀ p : NativeProof r, ¬ Contains old (observe (replay r)) →
       recoverDirect r observe old (some p) = none) := by
  refine ⟨rfl, ?_, ?_⟩
  · intro p hn; simp [recoverDirect,hn]
  · intro p hc
    have hn : ¬ (old.estimate-observe p.reconstructed).natAbs ≤ old.cap := by
      simpa [Contains, authentic_replay_exact r p] using hc
    simp [recoverDirect,hn]

/-- New exact observation justified by genuine recovery, not by route naming. -/
theorem restored_exact_observation {S I : Type} (r out : Run S I) (observe : S → Int)
    (old : Observation) (p : Option (NativeProof r))
    (h : recoverDirect r observe old p = some out) :
    Contains ⟨observe (replay out), 0⟩ (observe (replay r)) := by
  obtain ⟨_,_,_,he,_⟩ := recovery_sound r out observe old p h
  simp [Contains,he]

/-- A pure near/far computation route label can never reset a stored cap. -/
def relabel (o : Observation) (_ : Mode) : Observation := o
theorem relabel_does_not_reset (o : Observation) (m : Mode) :
    (relabel o m).estimate = o.estimate ∧ (relabel o m).cap = o.cap := ⟨rfl,rfl⟩

/-- Same logical input event count across route changes: a switch is not a step.
    Combined with advance_spec, successful step adds one and only one. -/
theorem roundtrip_no_extra_event {S I : Type} (r middle out : Run S I)
    (observe : S → Int) (initial old : Observation) (p : Option (NativeProof middle))
    (ha : enterBounded r observe initial = some middle)
    (hb : recoverDirect middle observe old p = some out) :
    out.history = r.history ∧ epoch out = epoch r ∧ replay out = replay r ∧
    out.generation = r.generation+2 ∧ totalSlots out = privateSlots r := by
  obtain ⟨_,h1,h2,h3,_,_,_,_,h4⟩ := enter_bounded_preserves_source r middle observe initial ha
  obtain ⟨_,j1,j2,j3,_,j4,_,j5⟩ := recovery_sound middle out observe old p hb
  have hm : middle = routed r .bounded := by
    by_cases he : r.mode = .direct ∧ initial.estimate = observe (replay r) ∧ initial.cap = 0 ∧
      totalSlots (routed r .bounded) ≤ r.sourceCap
    · simpa [enterBounded,he] using ha.symm
    · simp [enterBounded,he] at ha
  exact ⟨j1.trans h1,j2.trans h2,j3.trans h3,by omega,j4.trans (by rw [hm]; rfl)⟩

end Bridge

namespace Bridge

def stepExample (s u : Int) := 2*s + u
def startExample : Run Int Int :=
  ⟨1,7,stepExample,0,1,fun _ => 1,[],.direct,0,6⟩
def stateA := appended (appended startExample 1) 2
def stateB := appended (appended startExample 2) 1
example : replay stateA = 4 := rfl
example : replay stateB = 5 := rfl
example : replay stateA ≠ replay stateB := by decide
example : privateSlots stateA = 3 := rfl
example : (commitOrKeep stateA (advance stateA 11 false)).history = [1,2] := rfl
example : (commitOrKeep stateA (advance stateA 11 true)).history = [1,2,11] := rfl
def boundedA := routed stateA .bounded
example : totalSlots boundedA = 6 := rfl
example : advance boundedA 11 true = none := by
  apply advance_resource_refusal
  decide
example : (commitOrKeep boundedA (advance boundedA 11 true)).history = [1,2] := rfl
example : (commitOrKeep stateA (enterBounded stateA id ⟨4,0⟩)).history = [1,2] := rfl
example : enterBounded stateA id ⟨4,1⟩ = none := rfl
example : recoverDirect boundedA id ⟨3,1⟩ none = none := rfl
example : recoverDirect boundedA id ⟨3,0⟩ (some (authenticatedReplay boundedA)) = none := rfl
def staleProof : NativeProof boundedA := { authenticatedReplay boundedA with expected := key stateA }
example : recoverDirect boundedA id ⟨3,1⟩ (some staleProof) = none := rfl
example : (commitOrKeep boundedA (recoverDirect boundedA id ⟨3,1⟩ (some (authenticatedReplay boundedA)))).mode = .direct := rfl
example : (commitOrKeep boundedA (recoverDirect boundedA id ⟨3,1⟩ (some (authenticatedReplay boundedA)))).history = [1,2] := rfl
example : classify ⟨9,1⟩ 10 = .uncertain := rfl
example : classify ⟨11,1⟩ 10 = .heard := rfl
example : classify ⟨8,1⟩ 10 = .notHeard := rfl
example : classify ⟨10,0⟩ 10 = .heard := rfl
example : classify ⟨-2,3⟩ 0 = .uncertain := rfl
example : (relabel ⟨3,1⟩ .direct).cap = 1 := rfl

#print axioms replay_deterministic
#print axioms replay_extension
#print axioms append_private_slots
#print axioms advance_spec
#print axioms advance_resource_refusal
#print axioms refusal_atomic
#print axioms contains_iff_interval
#print axioms heard_sound
#print axioms not_heard_sound
#print axioms uncertain_witnesses
#print axioms authentic_replay_exact
#print axioms enter_bounded_preserves_source
#print axioms recovery_sound
#print axioms recovery_refuses_unverified
#print axioms restored_exact_observation
#print axioms relabel_does_not_reset
#print axioms roundtrip_no_extra_event

end Bridge
