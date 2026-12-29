import Std

namespace WSGRuntimeSafety

/-- Proof model identity. Nat is unbounded; the implementation must use
    checked, globally non-reused version/run IDs and verify model identity. -/
structure Scope where
  runId : Nat
  modelId : Nat
  epoch : Nat
  generation : Nat
  contractId : Nat
  historyId : Nat
  deriving DecidableEq, Repr

abbrev Vec (n : Nat) := Fin n → Int
abbrev Caps (n : Nat) := Fin n → Nat

/-- Fixed n in this abstract proof. sourceAvailable is an externally verified
    exact reconstruction source (full state or valid checkpoint/history),
    not a statement that the estimate itself is the full physical state. -/
structure Frame (n : Nat) where
  scope : Scope
  estimate : Vec n
  error : Caps n
  history : List Int
  sourceAvailable : Bool

/-- Hidden truth is indexed by the authenticated frame, not supplied by an
    untrusted caller/permit. The model explicitly abstracts its calculation. -/
def Invariant {n : Nat} (truth : Frame n → Vec n) (f : Frame n) : Prop :=
  ∀ i, (truth f i - f.estimate i).natAbs ≤ f.error i

structure IntervalTerm where
  coeff : Int
  dev : Int
  cap : Nat

def intervalValue : List IntervalTerm → Int
  | [] => 0
  | t::ts => t.coeff*t.dev + intervalValue ts

def intervalCap : List IntervalTerm → Nat
  | [] => 0
  | t::ts => t.coeff.natAbs*t.cap + intervalCap ts

theorem interval_bound (ts : List IntervalTerm)
    (h : ∀ t ∈ ts, t.dev.natAbs ≤ t.cap) :
    (intervalValue ts).natAbs ≤ intervalCap ts := by
  induction ts with
  | nil => simp [intervalValue,intervalCap]
  | cons t ts ih =>
    have h₁ := h t (by simp)
    have h₂ := ih (by intro a ha; exact h a (by simp [ha]))
    simp only [intervalValue,intervalCap]
    apply Nat.le_trans (Int.natAbs_add_le _ _)
    rw [Int.natAbs_mul]
    exact Nat.add_le_add (Nat.mul_le_mul_left _ h₁) h₂

abbrev Row (n : Nat) := List (Int × Fin n)

def dot {n : Nat} : Row n → Vec n → Int
  | [],_ => 0
  | (a,i)::rs,x => a*x i + dot rs x

def dotCap {n : Nat} : Row n → Caps n → Nat
  | [],_ => 0
  | (a,i)::rs,c => a.natAbs*c i + dotCap rs c

theorem dot_bound {n : Nat} (row : Row n) (x : Vec n) (c : Caps n)
    (h : ∀ i, (x i).natAbs ≤ c i) : (dot row x).natAbs ≤ dotCap row c := by
  induction row with
  | nil => simp [dot,dotCap]
  | cons a rs ih =>
    rcases a with ⟨k,i⟩
    simp only [dot,dotCap]
    apply Nat.le_trans (Int.natAbs_add_le _ _)
    rw [Int.natAbs_mul]
    exact Nat.add_le_add (Nat.mul_le_mul_left _ (h i)) ih

/-- Source-bound residual + transported prior error, from AOWS-019.
    The identity and residual premise are obtained by the upstream contract
    verification, not by merely labelling a user-submitted number a bound. -/
structure RowCertificate {n : Nat} (truth : Frame n → Vec n)
    (origin target : Frame n) where
  transport : Fin n → Row n
  residual : Fin n → List IntervalTerm
  identity : ∀ i, truth target i-target.estimate i =
    intervalValue (residual i) + dot (transport i) (fun j => truth origin j-origin.estimate j)
  residualSafe : ∀ i t, t ∈ residual i → t.dev.natAbs ≤ t.cap
  bounded : ∀ i, intervalCap (residual i) + dotCap (transport i) origin.error ≤ target.error i

theorem row_certificate_sound {n : Nat} (truth : Frame n → Vec n)
    (origin target : Frame n) (cert : RowCertificate truth origin target)
    (h : Invariant truth origin) : Invariant truth target := by
  intro i
  rw [cert.identity i]
  exact Nat.le_trans (Int.natAbs_add_le _ _)
    (Nat.le_trans
      (Nat.add_le_add (interval_bound _ (cert.residualSafe i))
        (dot_bound _ _ _ h)) (cert.bounded i))

/-- A selected observation that factors through a represented coordinate row
    is bounded by its row transport of the current componentwise error;
    tighter correlated bounds are separate certificates (AOWS-019). -/
theorem observation_bound {n : Nat} (truth : Frame n → Vec n)
    (frame : Frame n) (row : Row n) (actual observed : Int) (tolerance : Nat)
    (h : Invariant truth frame)
    (identity : actual-observed = dot row (fun j => truth frame j-frame.estimate j))
    (gate : dotCap row frame.error ≤ tolerance) :
    (actual-observed).natAbs ≤ tolerance := by
  rw [identity]
  exact Nat.le_trans (dot_bound row _ _ h) gate

theorem zero_cap_exact {n : Nat} (truth : Frame n → Vec n)
    (frame : Frame n) (h : Invariant truth frame) (i : Fin n)
    (zero : frame.error i = 0) : truth frame i = frame.estimate i := by
  have z := h i
  rw [zero] at z
  omega

/-- Same, actually applied input is required. A different input is another
    source of error and cannot be omitted from the residual certificate. -/
theorem common_input_cancels (f z zhat j u : Int) :
    (f*z+j*u)-(f*zhat+j*u)=f*(z-zhat) := by
  rw [Int.mul_sub]
  omega

theorem exact_source_zero_bound {n : Nat} (truth : Frame n → Vec n) (frame : Frame n)
    (h : ∀ i, frame.estimate i = truth frame i) : Invariant truth frame := by
  intro i
  rw [h i]
  simp

inductive Mode
  | exactReuse | approximateReuse | checkpointReplay | direct
  deriving DecidableEq, Repr

def needsSource : Mode → Bool
  | .checkpointReplay | .direct => true
  | _ => false

inductive Action
  | switchContract
  | advance (input : Int)
  deriving DecidableEq, Repr

/-- Successful transition preserves run/model and strictly increases the
    generation. Switches do not advance time/history; advance records the
    actual input and preserves the current observation contract. History ID
    here is a monotone abstract version, not a cryptographic hash proof. -/
def Shape {n : Nat} (action : Action) (a b : Frame n) : Prop :=
  b.scope.runId = a.scope.runId ∧
  b.scope.modelId = a.scope.modelId ∧
  b.scope.generation = a.scope.generation+1 ∧
  (match action with
   | .switchContract =>
     b.scope.epoch = a.scope.epoch ∧
     b.scope.historyId = a.scope.historyId ∧ b.history = a.history
   | .advance u =>
     b.scope.epoch = a.scope.epoch+1 ∧
     b.scope.historyId = a.scope.historyId+1 ∧
     b.scope.contractId = a.scope.contractId ∧ b.history = a.history++[u])

/-- The checked permit's constructor is private. Its origin/target snapshots
    and proof fields are a specification of trusted internal issuance.
    Lean privacy does not verify the Rust API, hash routine or memory safety. -/
structure Permit {n : Nat} (truth : Frame n → Vec n) where
  private mk ::
  origin : Frame n
  target : Frame n
  action : Action
  mode : Mode
  certificate : RowCertificate truth origin target
  shape : Shape action origin target
  noSourceResurrection : target.sourceAvailable = true → origin.sourceAvailable = true

/-- Abstract issuance only after shape and row certificate have been validated.
    Real implementation must keep this path private/opaque and validate
    provenance of the represented truth, known input, residual and bounds. -/
private def issue {n : Nat} {truth : Frame n → Vec n}
    (a b : Frame n) (action : Action) (mode : Mode)
    (certificate : RowCertificate truth a b) (shape : Shape action a b)
    (sourceFlow : b.sourceAvailable = true → a.sourceAvailable = true) : Permit truth :=
  ⟨a,b,action,mode,certificate,shape,sourceFlow⟩

structure Outcome (n : Nat) where
  accepted : Bool
  frame : Frame n

def refuse {n : Nat} (f : Frame n) : Outcome n := ⟨false,f⟩

def sourceOK {n : Nat} (f : Frame n) (mode : Mode) : Bool :=
  !needsSource mode || f.sourceAvailable

/-- Atomic pure transition: no advance, history mutation, partial update, or
    state change on a failed gate. If preparation failed (none), reject too. -/
def applyPermit {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth) : Outcome n :=
  if cur.scope = p.origin.scope then
    if sourceOK cur p.mode = true then ⟨true,p.target⟩ else refuse cur
  else refuse cur

def execute {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) : Option (Permit truth) → Outcome n
  | none => refuse cur
  | some p => applyPermit cur p

theorem wrong_scope_atomic {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth) (ne : cur.scope ≠ p.origin.scope) :
    applyPermit cur p = refuse cur := by simp [applyPermit,ne]

theorem cross_run_rejected {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth)
    (ne : cur.scope.runId ≠ p.origin.scope.runId) : applyPermit cur p = refuse cur := by
  apply wrong_scope_atomic
  exact fun h => ne (congrArg Scope.runId h)

theorem stale_generation_rejected {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth)
    (ne : cur.scope.generation ≠ p.origin.scope.generation) : applyPermit cur p = refuse cur := by
  apply wrong_scope_atomic
  exact fun h => ne (congrArg Scope.generation h)

theorem stale_epoch_rejected {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth)
    (ne : cur.scope.epoch ≠ p.origin.scope.epoch) : applyPermit cur p = refuse cur := by
  apply wrong_scope_atomic
  exact fun h => ne (congrArg Scope.epoch h)

theorem changed_contract_rejected {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth)
    (ne : cur.scope.contractId ≠ p.origin.scope.contractId) : applyPermit cur p = refuse cur := by
  apply wrong_scope_atomic
  exact fun h => ne (congrArg Scope.contractId h)

theorem changed_model_rejected {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth)
    (ne : cur.scope.modelId ≠ p.origin.scope.modelId) : applyPermit cur p = refuse cur := by
  apply wrong_scope_atomic
  exact fun h => ne (congrArg Scope.modelId h)

theorem changed_history_rejected {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth)
    (ne : cur.scope.historyId ≠ p.origin.scope.historyId) : applyPermit cur p = refuse cur := by
  apply wrong_scope_atomic
  exact fun h => ne (congrArg Scope.historyId h)

theorem unavailable_source_rejected {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth)
    (need : needsSource p.mode = true) (missing : cur.sourceAvailable = false) :
    applyPermit cur p = refuse cur := by
  by_cases hs : cur.scope = p.origin.scope
  · simp [applyPermit,hs,sourceOK,need,missing]
  · exact wrong_scope_atomic cur p hs

theorem failed_preparation_atomic {n : Nat} {truth : Frame n → Vec n} (cur : Frame n) :
    execute (truth:=truth) cur none = refuse cur := rfl

theorem accepted_scope {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth) (h : (applyPermit cur p).accepted = true) :
    cur.scope = p.origin.scope := by
  by_cases hs : cur.scope = p.origin.scope
  · exact hs
  · have e := wrong_scope_atomic cur p hs
    simp [e,refuse] at h

theorem accepted_source_gate {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth) (h : (applyPermit cur p).accepted = true) :
    sourceOK cur p.mode = true := by
  have hs := accepted_scope cur p h
  by_cases hg : sourceOK cur p.mode = true
  · exact hg
  · simp [applyPermit,hs,hg,refuse] at h

theorem accepted_target {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth) (h : (applyPermit cur p).accepted = true) :
    (applyPermit cur p).frame = p.target := by
  simp [applyPermit,accepted_scope cur p h,accepted_source_gate cur p h]

theorem rejected_unchanged {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth) (h : (applyPermit cur p).accepted = false) :
    (applyPermit cur p).frame = cur := by
  by_cases hs : cur.scope = p.origin.scope
  · by_cases hg : sourceOK cur p.mode = true
    · simp [applyPermit,hs,hg] at h
    · simp [applyPermit,hs,hg,refuse]
  · simp [applyPermit,hs,refuse]

theorem accepted_generation {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth) (h : (applyPermit cur p).accepted = true) :
    (applyPermit cur p).frame.scope.generation = cur.scope.generation+1 := by
  rw [accepted_target cur p h,accepted_scope cur p h]
  exact p.shape.2.2.1

theorem accepted_run_unchanged {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth) (h : (applyPermit cur p).accepted = true) :
    (applyPermit cur p).frame.scope.runId = cur.scope.runId := by
  rw [accepted_target cur p h,accepted_scope cur p h]
  exact p.shape.1

theorem accepted_model_unchanged {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth) (h : (applyPermit cur p).accepted = true) :
    (applyPermit cur p).frame.scope.modelId = cur.scope.modelId := by
  rw [accepted_target cur p h,accepted_scope cur p h]
  exact p.shape.2.1

/-- A scope guard alone is not magic: same scope must identify exactly one
    authenticated state/history/key version. This conditional lemma is
    discharged for a single non-forking manager's ledger below. -/
theorem apply_preserves_invariant {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth)
    (unique : cur.scope = p.origin.scope → cur = p.origin)
    (h : Invariant truth cur) : Invariant truth (applyPermit cur p).frame := by
  by_cases ha : (applyPermit cur p).accepted = true
  · rw [accepted_target cur p ha]
    have orig := unique (accepted_scope cur p ha)
    exact row_certificate_sound truth p.origin p.target p.certificate (orig ▸ h)
  · have hf : (applyPermit cur p).accepted = false := by
      cases e : (applyPermit cur p).accepted <;> simp_all
    rw [rejected_unchanged cur p hf]
    exact h

theorem accepted_no_source_resurrection {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth)
    (unique : cur.scope = p.origin.scope → cur = p.origin)
    (ha : (applyPermit cur p).accepted = true)
    (hs : (applyPermit cur p).frame.sourceAvailable = true) : cur.sourceAvailable = true := by
  rw [accepted_target cur p ha] at hs
  rw [unique (accepted_scope cur p ha)]
  exact p.noSourceResurrection hs

theorem accepted_switch_history {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth)
    (unique : cur.scope = p.origin.scope → cur = p.origin)
    (ha : (applyPermit cur p).accepted = true) (act : p.action = .switchContract) :
    (applyPermit cur p).frame.history = cur.history ∧
    (applyPermit cur p).frame.scope.epoch = cur.scope.epoch := by
  rw [accepted_target cur p ha,unique (accepted_scope cur p ha)]
  have hs := p.shape.2.2.2
  rw [act] at hs
  exact ⟨hs.2.2,hs.1⟩

theorem accepted_advance_history {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth) (u : Int)
    (unique : cur.scope = p.origin.scope → cur = p.origin)
    (ha : (applyPermit cur p).accepted = true) (act : p.action = .advance u) :
    (applyPermit cur p).frame.history = cur.history++[u] ∧
    (applyPermit cur p).frame.scope.epoch = cur.scope.epoch+1 ∧
    (applyPermit cur p).frame.scope.contractId = cur.scope.contractId := by
  rw [accepted_target cur p ha,unique (accepted_scope cur p ha)]
  have hs := p.shape.2.2.2
  rw [act] at hs
  exact ⟨hs.2.2.2,hs.1,hs.2.2.1⟩

/-- Ledger records only accepted frames, newest first. It is a proof witness,
    not a requirement that the runtime retains all old full estimates. -/
def Newer {n : Nat} (a b : Frame n) : Prop :=
  b.scope.generation < a.scope.generation

theorem ledger_unique_generation {n : Nat} (frames : List (Frame n))
    (h : frames.Pairwise Newer) (a b : Frame n) (ha : a ∈ frames) (hb : b ∈ frames)
    (same : a.scope.generation = b.scope.generation) : a = b := by
  induction frames with
  | nil => simp at ha
  | cons x xs ih =>
    rw [List.pairwise_cons] at h
    simp only [List.mem_cons] at ha hb
    rcases ha with rfl|ha <;> rcases hb with rfl|hb
    · rfl
    · have e := h.1 b hb
      simp only [Newer] at e
      omega
    · have e := h.1 a ha
      simp only [Newer] at e
      omega
    · exact ih h.2 ha hb

theorem ledger_origin_unique {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (past : List (Frame n)) (p : Permit truth)
    (ledger : (cur::past).Pairwise Newer) (issued : p.origin ∈ cur::past)
    (scope : cur.scope = p.origin.scope) : cur = p.origin :=
  ledger_unique_generation (cur::past) ledger cur p.origin
    (by simp) issued (congrArg Scope.generation scope)

theorem commit_ledger_preserves_order {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (past : List (Frame n)) (p : Permit truth)
    (ledger : (cur::past).Pairwise Newer)
    (ha : (applyPermit cur p).accepted = true) :
    ((applyPermit cur p).frame::cur::past).Pairwise Newer := by
  rw [List.pairwise_cons]
  refine ⟨?_,ledger⟩
  intro f hf
  simp only [List.mem_cons] at hf
  have e := accepted_generation cur p ha
  simp only [Newer]
  rcases hf with rfl|hf
  · omega
  · have z := (List.pairwise_cons.mp ledger).1 f hf
    simp only [Newer] at z
    omega

/-- Unmodified ledger on refusal, strictly newer head on commit. -/
def executeLedger {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (past : List (Frame n)) (p : Option (Permit truth)) :
    Frame n × List (Frame n) :=
  let result := execute cur p
  if result.accepted = true then (result.frame,cur::past) else (cur,past)

theorem execute_ledger_sound {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (past : List (Frame n)) (p : Permit truth)
    (ledger : (cur::past).Pairwise Newer)
    (issued : p.origin ∈ cur::past)
    (h : Invariant truth cur) :
    Invariant truth (executeLedger cur past (some p)).1 ∧
    ((executeLedger cur past (some p)).1::(executeLedger cur past (some p)).2).Pairwise Newer := by
  by_cases ha : (applyPermit cur p).accepted = true
  · simp only [executeLedger,execute,ha,if_true]
    exact ⟨apply_preserves_invariant cur p (ledger_origin_unique cur past p ledger issued) h,
       commit_ledger_preserves_order cur past p ledger ha⟩
  · simp only [executeLedger,execute,ha,if_false]
    exact ⟨h,ledger⟩

theorem execute_ledger_rejected_atomic {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (past : List (Frame n)) (p : Option (Permit truth))
    (h : (execute cur p).accepted = false) :
    executeLedger cur past p = (cur,past) := by simp [executeLedger,h]

/-- Only same-scope permits need membership in this run's ledger. Foreign
    or stale attempts with non-matching scope may be arbitrary and still reject. -/
theorem execute_ledger_sound_scoped {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (past : List (Frame n)) (p : Permit truth)
    (ledger : (cur::past).Pairwise Newer)
    (issued : cur.scope = p.origin.scope → p.origin ∈ cur::past)
    (h : Invariant truth cur) :
    Invariant truth (executeLedger cur past (some p)).1 ∧
    ((executeLedger cur past (some p)).1::(executeLedger cur past (some p)).2).Pairwise Newer := by
  by_cases ha : (applyPermit cur p).accepted = true
  · exact execute_ledger_sound cur past p ledger (issued (accepted_scope cur p ha)) h
  · simp only [executeLedger,execute,ha,if_false]
    exact ⟨h,ledger⟩

/-- Finite execution including failed planning, stale/foreign and accepted
    permits. Same-scope permission origins must be authentic ledger members.
    This recursive predicate is a statement of trusted private issuance. -/
def AuthorizationTrace {n : Nat} {truth : Frame n → Vec n} :
    Frame n → List (Frame n) → List (Option (Permit truth)) → Prop
  | _,_,[] => True
  | cur,past,p::rest =>
    (match p with
     | none => True
     | some a => cur.scope = a.origin.scope → a.origin ∈ cur::past) ∧
    let next := executeLedger cur past p
    AuthorizationTrace next.1 next.2 rest

def runLedger {n : Nat} {truth : Frame n → Vec n} :
    Frame n → List (Frame n) → List (Option (Permit truth)) → Frame n × List (Frame n)
  | cur,past,[] => (cur,past)
  | cur,past,p::rest =>
    let next := executeLedger cur past p
    runLedger next.1 next.2 rest

theorem finite_runtime_sound {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (past : List (Frame n)) (ps : List (Option (Permit truth)))
    (auth : AuthorizationTrace cur past ps)
    (ledger : (cur::past).Pairwise Newer) (h : Invariant truth cur) :
    Invariant truth (runLedger cur past ps).1 ∧
    ((runLedger cur past ps).1::(runLedger cur past ps).2).Pairwise Newer := by
  induction ps generalizing cur past with
  | nil => exact ⟨h,ledger⟩
  | cons p rest ih =>
    simp only [AuthorizationTrace] at auth
    simp only [runLedger]
    apply ih _ _ auth.2
    · cases p with
      | none => simp [executeLedger,execute,refuse,ledger]
      | some a => exact (execute_ledger_sound_scoped cur past a ledger auth.1 h).2
    · cases p with
      | none => simp [executeLedger,execute,refuse,h]
      | some a => exact (execute_ledger_sound_scoped cur past a ledger auth.1 h).1

/-- Once a commit consumes the current generation, the same permit cannot
    execute twice, even if action/epoch/model/contract are otherwise unchanged. -/
theorem accepted_permit_cannot_repeat {n : Nat} {truth : Frame n → Vec n}
    (cur : Frame n) (p : Permit truth) (ha : (applyPermit cur p).accepted = true) :
    applyPermit (applyPermit cur p).frame p = refuse (applyPermit cur p).frame := by
  apply stale_generation_rejected
  rw [accepted_generation cur p ha,accepted_scope cur p ha]
  omega

/-- Concrete scope examples. They test *this proof model*, not a Rust hash or
    unique run-ID generator. -/
def key0 : Scope := ⟨1,5,7,11,3,9⟩
example : key0 ≠ {key0 with runId:=2} := by decide
example : key0 ≠ {key0 with modelId:=6} := by decide
example : key0 ≠ {key0 with epoch:=8} := by decide
example : key0 ≠ {key0 with generation:=12} := by decide
example : key0 ≠ {key0 with contractId:=4} := by decide
example : key0 ≠ {key0 with historyId:=10} := by decide

/-- Generation wrap-around breaks freshness: a two-bit counter repeats. -/
example : (0+4)%4 = 0%4 := by decide
/-- Different known input cannot be cancelled as common input. -/
example : (1*0+1*1)-(1*0+1*0) ≠ 1*(0-0) := by decide
/-- A nonzero old error may amplify; never reset merely on rebind. -/
example : (10*1-10*0 : Int).natAbs = 10 := by decide

/-- One real instantiated abstract transition: old error cap 1, an observation
    rebind multiplies hidden and estimated coordinates by 10, cap must become
    10 rather than 0. The approximate reuse itself needs no exact source. -/
def demoOrigin : Frame 1 := ⟨key0, fun _ => 0, fun _ => 1, [2,3], false⟩
def demoTarget : Frame 1 :=
  ⟨{key0 with generation:=12, contractId:=4}, fun _ => 0, fun _ => 10, [2,3], false⟩
def demoTruth (f : Frame 1) : Vec 1 := fun _ =>
  if f.scope.contractId = 3 then 1 else 10
def demoCertificate : RowCertificate demoTruth demoOrigin demoTarget where
  transport := fun _ => [(10,0)]
  residual := fun _ => []
  identity := by intro _; rfl
  residualSafe := by simp
  bounded := by intro _; change 10 ≤ 10; decide

private def demoPermit (mode : Mode) : Permit demoTruth :=
  issue demoOrigin demoTarget .switchContract mode demoCertificate (by simp [Shape,demoOrigin,demoTarget,key0]) (by simp [demoTarget])

example : (applyPermit demoOrigin (demoPermit .approximateReuse)).accepted = true := by decide
example : (applyPermit demoOrigin (demoPermit .approximateReuse)).frame.error 0 = 10 := by decide
example : (applyPermit demoOrigin (demoPermit .direct)).accepted = false := by decide
example : (applyPermit demoOrigin (demoPermit .checkpointReplay)).accepted = false := by decide
example : (applyPermit demoTarget (demoPermit .approximateReuse)).accepted = false := by decide
example : (applyPermit {demoOrigin with scope:={key0 with runId:=2}} (demoPermit .approximateReuse)).accepted = false := by decide
example : (applyPermit {demoOrigin with scope:={key0 with epoch:=8}} (demoPermit .approximateReuse)).accepted = false := by decide
example : (applyPermit {demoOrigin with scope:={key0 with contractId:=4}} (demoPermit .approximateReuse)).accepted = false := by decide
example : (applyPermit {demoOrigin with scope:={key0 with historyId:=10}} (demoPermit .approximateReuse)).frame.history = demoOrigin.history := by decide

/-- Same key does NOT logically imply same payload if trusted manager identity
    and non-reuse assumptions are violated. The ledger criterion is essential. -/
def corruptOrigin : Frame 1 := {demoOrigin with estimate:=fun _ => 99}
example : corruptOrigin.scope = demoOrigin.scope := rfl
example : corruptOrigin ≠ demoOrigin := by
  intro e
  have z := congrArg (fun f : Frame 1 => f.estimate 0) e
  contradiction
example : ¬ ([corruptOrigin,demoOrigin] : List (Frame 1)).Pairwise Newer := by
  intro h
  have h1 := (List.pairwise_cons.mp h).1 demoOrigin (by simp)
  simp [Newer,corruptOrigin,demoOrigin] at h1

#print axioms row_certificate_sound
#print axioms observation_bound
#print axioms apply_preserves_invariant
#print axioms ledger_origin_unique
#print axioms commit_ledger_preserves_order
#print axioms execute_ledger_sound
#print axioms finite_runtime_sound
#print axioms execute_ledger_rejected_atomic
#print axioms accepted_permit_cannot_repeat
#print axioms accepted_switch_history
#print axioms accepted_advance_history
#print axioms accepted_no_source_resurrection
#print axioms unavailable_source_rejected

end WSGRuntimeSafety
