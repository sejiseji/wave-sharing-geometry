import Std

namespace WSGV04

/-! Abstract exact integer finite dynamics, with known additive input.
    Pure functions are not a verification of Rust, pointer identity, resource
    accounting, machine overflow or external checkpoint authentication. -/
abbrev Vec (n : Nat) := Fin n → Int
abbrev Caps (n : Nat) := Fin n → Nat
abbrev Row (n : Nat) := List (Int × Fin n)
abbrev Rows (n : Nat) := Fin n → Row n
abbrev Mask (n : Nat) := Fin n → Bool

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

structure Step (n : Nat) where
  rows : Rows n
  input : Vec n

def advance {n : Nat} (s : Step n) (x : Vec n) : Vec n :=
  fun i => dot (s.rows i) x + s.input i

def replay {n : Nat} : List (Step n) → Vec n → Vec n
  | [], x => x
  | s::ss, x => replay ss (advance s x)

theorem replay_append {n : Nat} (p s : List (Step n)) (x : Vec n) :
    replay (p++s) x = replay s (replay p x) := by
  induction p generalizing x with
  | nil => simp [replay]
  | cons q qs ih => simp [replay, ih]

/-! 1. Suffix semantics. Contracts are observation rows; they do not
    change the fixed dynamics nor the actual input history. -/
def trace {n : Nat} (model : Nat → Step n) (cut : Nat) (x : Vec n) : Nat → Vec n
  | 0 => x
  | k+1 => advance (model (cut+k)) (trace model cut x k)

theorem trace_suffix {n : Nat} (model : Nat → Step n) (cut t k : Nat) (x : Vec n) :
    trace model cut x (t+k) = trace model (cut+t) (trace model cut x t) k := by
  induction k with
  | zero => simp [trace]
  | succ k ih =>
    rw [Nat.add_succ]
    change advance (model (cut+(t+k))) (trace model cut x (t+k)) =
      advance (model ((cut+t)+k)) (trace model (cut+t) (trace model cut x t) k)
    rw [ih,Nat.add_assoc]

abbrev Contract (n : Nat) := Nat → List (Row n)

def obs {n : Nat} (rows : List (Row n)) (x : Vec n) : List Int :=
  rows.map (fun r => dot r x)

def suffixObs {n : Nat} (model : Nat → Step n) (c : Contract n)
    (cut : Nat) (x : Vec n) (k : Nat) : List Int :=
  obs (c (cut+k)) (trace model cut x k)

theorem suffix_observations_ignore_past {n : Nat} (model : Nat → Step n)
    (a b : Contract n) (t : Nat) (x : Vec n)
    (same : ∀ j, t ≤ j → a j = b j) :
    ∀ k, suffixObs model a t x k = suffixObs model b t x k := by
  intro k
  have h := same (t+k) (Nat.le_add_right t k)
  simp [suffixObs, h]

theorem suffix_relative_matches_global {n : Nat} (model : Nat → Step n)
    (c : Contract n) (cut t k : Nat) (x : Vec n) :
    suffixObs model c cut x (t+k) =
      suffixObs model c (cut+t) (trace model cut x t) k := by
  simp [suffixObs, trace_suffix, Nat.add_assoc]

/-! 2. Structural coordinate support. Projection to the kept coordinates
    is expressed as zeroing the omitted coordinates, purely to model
    embedding of the sparse representation. No dropped value is assumed
    zero in reality; only nonzero dependency rows are preserved. -/
def project {n : Nat} (keep : Mask n) (x : Vec n) : Vec n :=
  fun j => if keep j then x j else 0

def Supported {n : Nat} (r : Row n) (keep : Mask n) : Prop :=
  ∀ a i, (a,i) ∈ r → a ≠ 0 → keep i = true

theorem supported_dot {n : Nat} (r : Row n) (keep : Mask n) (x : Vec n)
    (support : Supported r keep) : dot r (project keep x) = dot r x := by
  induction r with
  | nil => rfl
  | cons p rs ih =>
    obtain ⟨a,i⟩ := p
    have hTail : Supported rs keep := by
      intro b j hm hn
      exact support b j (by simp [hm]) hn
    simp only [dot, ih hTail, project]
    by_cases z : a = 0
    · simp [z]
    · have hk := support a i (by simp) z
      simp [hk]

def Closed {n : Nat} (rows : Rows n) (now next : Mask n) : Prop :=
  ∀ i, next i = true → Supported (rows i) now

theorem projected_advance {n : Nat} (s : Step n) (now next : Mask n) (x : Vec n)
    (closure : Closed s.rows now next) :
    project next (advance s (project now x)) = project next (advance s x) := by
  funext i
  by_cases h : next i = true
  · simp [project, h, advance, supported_dot _ _ _ (closure i h)]
  · simp [project, h]

theorem projected_observations {n : Nat} (rs : List (Row n)) (keep : Mask n)
    (x : Vec n) (h : ∀ r ∈ rs, Supported r keep) :
    obs rs (project keep x) = obs rs x := by
  induction rs with
  | nil => rfl
  | cons r rs ih =>
    simp only [obs,List.map_cons]
    rw [supported_dot _ _ _ (h r (by simp))]
    have hTail : ∀ q ∈ rs, Supported q keep := by
      intro q hq; exact h q (by simp [hq])
    exact congrArg (List.cons (dot r x)) (ih hTail)

/-- Dependency union of finitely selected rows, with zero terms ignored. -/
def rowNeeds {n : Nat} (r : Row n) (i : Fin n) : Bool :=
  r.any (fun (a,j) => decide (a ≠ 0) && decide (i = j))

def unionNeeds {n : Nat} (rs : List (Row n)) : Mask n :=
  fun i => rs.any (fun r => rowNeeds r i)

theorem rowNeeds_contains {n : Nat} (r : Row n) (a : Int) (i : Fin n)
    (hm : (a,i) ∈ r) (hn : a ≠ 0) : rowNeeds r i = true := by
  apply List.any_eq_true.mpr
  exact ⟨(a,i),hm,by simp [hn]⟩

theorem union_support {n : Nat} (rs : List (Row n)) (r : Row n)
    (hr : r ∈ rs) : Supported r (unionNeeds rs) := by
  intro a i hmem hn
  apply List.any_eq_true.mpr
  exact ⟨r,hr,rowNeeds_contains r a i hmem hn⟩

/-- The selected rows are indexed by Fin n rather than their values (duplicates
    among row values are legal and don't change the union). -/
def selectedRows {n : Nat} (rows : Rows n) (next : Mask n) : List (Row n) :=
  ((List.ofFn (fun i : Fin n => i)).filter next).map rows

def closeNeeds {n : Nat} (outputs : List (Row n)) (rows : Rows n)
    (next : Mask n) : Mask n :=
  unionNeeds (outputs ++ selectedRows rows next)

theorem selected_row_mem {n : Nat} (rows : Rows n) (next : Mask n)
    (i : Fin n) (h : next i = true) : rows i ∈ selectedRows rows next := by
  unfold selectedRows
  apply List.mem_map.mpr
  refine ⟨i,?_,rfl⟩
  exact List.mem_filter.mpr ⟨List.mem_ofFn.mpr ⟨i,rfl⟩,h⟩

theorem close_observation_supported {n : Nat} (outputs : List (Row n))
    (rows : Rows n) (next : Mask n) (r : Row n) (hr : r ∈ outputs) :
    Supported r (closeNeeds outputs rows next) :=
  union_support _ _ (List.mem_append_left _ hr)

theorem close_transport_supported {n : Nat} (outputs : List (Row n))
    (rows : Rows n) (next : Mask n) :
    Closed rows (closeNeeds outputs rows next) next := by
  intro i hi
  exact union_support _ _ (List.mem_append_right _ (selected_row_mem rows next i hi))

/-- Finite backward support schedule: end is the desired terminal mask.
    Each stage describes current output rows and the transition to the next epoch. -/
structure Stage (n : Nat) where
  output : List (Row n)
  step : Step n

def backwards {n : Nat} : List (Stage n) → Mask n → Mask n
  | [], terminal => terminal
  | s::ss, terminal => closeNeeds s.output s.step.rows (backwards ss terminal)

def runProjected {n : Nat} : List (Stage n) → Mask n → Vec n → Vec n
  | [], terminal, x => project terminal x
  | s::ss, terminal, x =>
      runProjected ss terminal (advance s.step (project (backwards (s::ss) terminal) x))

def runUnprojected {n : Nat} : List (Stage n) → Vec n → Vec n
  | [], x => x
  | s::ss, x => runUnprojected ss (advance s.step x)

theorem runProjected_depends_on_mask {n : Nat} (ss : List (Stage n))
    (terminal : Mask n) (x y : Vec n)
    (same : project (backwards ss terminal) x = project (backwards ss terminal) y) :
    runProjected ss terminal x = runProjected ss terminal y := by
  cases ss with
  | nil => exact same
  | cons s ss => simp only [runProjected, same]

theorem structural_terminal_exact {n : Nat} (ss : List (Stage n))
    (terminal : Mask n) (x : Vec n) :
    runProjected ss terminal x = project terminal (runUnprojected ss x) := by
  induction ss generalizing x with
  | nil => rfl
  | cons s ss ih =>
    simp only [runProjected,runUnprojected]
    have eqp := projected_advance s.step (backwards (s::ss) terminal)
      (backwards ss terminal) x
      (close_transport_supported s.output s.step.rows (backwards ss terminal))
    rw [runProjected_depends_on_mask ss terminal _ _ eqp]
    exact ih _

/-- Current outputs of the first layer of a schedule are preserved by its mask. -/
theorem current_output_exact {n : Nat} (s : Stage n) (ss : List (Stage n))
    (terminal : Mask n) (x : Vec n) :
    obs s.output (project (backwards (s::ss) terminal) x) = obs s.output x :=
  projected_observations _ _ _ (fun r hr => close_observation_supported _ _ _ r hr)

/-- The successive current-output list, not only the terminal state. The
    projected variant reprojects to the computed structural mask each step. -/
def observedProjected {n : Nat} : List (Stage n) → Mask n → Vec n → List (List Int)
  | [], _, _ => []
  | s::ss, terminal, x =>
    let z := project (backwards (s::ss) terminal) x
    obs s.output z :: observedProjected ss terminal (advance s.step z)

def observedUnprojected {n : Nat} : List (Stage n) → Vec n → List (List Int)
  | [], _ => []
  | s::ss, x => obs s.output x :: observedUnprojected ss (advance s.step x)

theorem observedProjected_depends_on_mask {n : Nat} (ss : List (Stage n))
    (terminal : Mask n) (x y : Vec n)
    (same : project (backwards ss terminal) x = project (backwards ss terminal) y) :
    observedProjected ss terminal x = observedProjected ss terminal y := by
  cases ss with
  | nil => rfl
  | cons s ss => simp only [observedProjected,same]

theorem structural_all_observations_exact {n : Nat} (ss : List (Stage n))
    (terminal : Mask n) (x : Vec n) :
    observedProjected ss terminal x = observedUnprojected ss x := by
  induction ss generalizing x with
  | nil => rfl
  | cons s ss ih =>
    simp only [observedProjected,observedUnprojected]
    rw [current_output_exact]
    have eqp := projected_advance s.step (backwards (s::ss) terminal)
      (backwards ss terminal) x
      (close_transport_supported s.output s.step.rows (backwards ss terminal))
    rw [observedProjected_depends_on_mask ss terminal _ _ eqp]
    rw [ih]

/-! 3. Absolute state envelope: known input is the exact additive B*u,
    not an arbitrary self-reported uncertainty. -/
def absVec {n : Nat} (x : Vec n) : Caps n := fun i => (x i).natAbs

def advanceBound {n : Nat} (s : Step n) (b : Caps n) : Caps n :=
  fun i => dotCap (s.rows i) b + (s.input i).natAbs

def replayBound {n : Nat} : List (Step n) → Caps n → Caps n
  | [], b => b
  | s::ss, b => replayBound ss (advanceBound s b)

def Bounds {n : Nat} (x : Vec n) (b : Caps n) : Prop :=
  ∀ i, (x i).natAbs ≤ b i

theorem advance_bound_sound {n : Nat} (s : Step n) (x : Vec n) (b : Caps n)
    (h : Bounds x b) : Bounds (advance s x) (advanceBound s b) := by
  intro i
  unfold advance advanceBound
  exact Nat.le_trans (Int.natAbs_add_le _ _)
    (Nat.add_le_add_right (dot_bound _ _ _ h) _)

theorem replay_bound_sound {n : Nat} (ss : List (Step n))
    (x : Vec n) (b : Caps n) (h : Bounds x b) :
    Bounds (replay ss x) (replayBound ss b) := by
  induction ss generalizing x b with
  | nil => exact h
  | cons s ss ih =>
    apply ih
    exact advance_bound_sound s x b h

theorem replay_bound_append {n : Nat} (p s : List (Step n)) (b : Caps n) :
    replayBound (p++s) b = replayBound s (replayBound p b) := by
  induction p generalizing b with
  | nil => rfl
  | cons q qs ih => simp [replayBound, ih]

theorem lazy_from_exact_checkpoint_sound {n : Nat} (xcp actual : Vec n)
    (hist : List (Step n)) (trusted : replay hist xcp = actual) :
    Bounds actual (replayBound hist (absVec xcp)) := by
  rw [← trusted]
  exact replay_bound_sound hist xcp (absVec xcp) (fun _ => Nat.le_refl _)

theorem lazy_matches_eager_from_same_origin {n : Nat} (xcp : Vec n)
    (p s : List (Step n)) :
    replayBound (p++s) (absVec xcp) =
      replayBound s (replayBound p (absVec xcp)) :=
  replay_bound_append p s (absVec xcp)

/-- An internally refreshed exact checkpoint may start with a tighter
    envelope than the historical eager envelope at the same epoch. -/
theorem dotCap_mono {n : Nat} (r : Row n) (a b : Caps n)
    (h : ∀ i, a i ≤ b i) : dotCap r a ≤ dotCap r b := by
  induction r with
  | nil => simp [dotCap]
  | cons t rs ih =>
    obtain ⟨v,i⟩ := t
    simp only [dotCap]
    exact Nat.add_le_add (Nat.mul_le_mul_left _ (h i)) ih

theorem advanceBound_mono {n : Nat} (s : Step n) (a b : Caps n)
    (h : ∀ i, a i ≤ b i) : ∀ i, advanceBound s a i ≤ advanceBound s b i := by
  intro i
  exact Nat.add_le_add_right (dotCap_mono (s.rows i) a b h) _

theorem replayBound_mono {n : Nat} (ss : List (Step n)) (a b : Caps n)
    (h : ∀ i, a i ≤ b i) : ∀ i, replayBound ss a i ≤ replayBound ss b i := by
  induction ss generalizing a b with
  | nil => exact h
  | cons s ss ih =>
    exact ih _ _ (advanceBound_mono s a b h)

theorem refreshed_checkpoint_no_wider {n : Nat} (x : Vec n)
    (eager : Caps n) (hist : List (Step n)) (valid : Bounds x eager) :
    ∀ i, replayBound hist (absVec x) i ≤ replayBound hist eager i :=
  replayBound_mono hist _ _ valid

/-- This models a current-epoch authenticated replay source. The proof field
    deliberately rules out merely calling arbitrary vectors a checkpoint. -/
structure TrustedSource {n : Nat} (actual : Vec n) where
  checkpoint : Vec n
  history : List (Step n)
  exact : replay history checkpoint = actual

def lazyBound {n : Nat} {actual : Vec n}
    (source : Option (TrustedSource actual)) : Option (Caps n) :=
  source.map (fun s => replayBound s.history (absVec s.checkpoint))

theorem lazy_some_sound {n : Nat} {actual : Vec n}
    (src : Option (TrustedSource actual)) (b : Caps n)
    (h : lazyBound src = some b) : Bounds actual b := by
  cases src with
  | none => simp [lazyBound] at h
  | some s =>
    simp [lazyBound] at h
    rw [← h]
    exact lazy_from_exact_checkpoint_sound s.checkpoint actual s.history s.exact

theorem absent_source_no_bound {n : Nat} (actual : Vec n) :
    lazyBound (actual:=actual) none = none := rfl

/-- Admission gate: mathematical residual+transport validation is separately
    necessary. A disabled or unavailable absolute bound must not be fabricated. -/
def approxAllowed {n : Nat} (bound : Option (Caps n)) (validated : Bool) : Bool :=
  bound.isSome && validated

theorem approx_requires_bound {n : Nat} (b : Option (Caps n)) (v : Bool)
    (h : approxAllowed b v = true) : ∃ cap, b = some cap := by
  cases b with
  | none => simp [approxAllowed] at h
  | some c => exact ⟨c,rfl⟩

theorem approx_requires_validation {n : Nat} (b : Option (Caps n)) (v : Bool)
    (h : approxAllowed b v = true) : v = true := by
  cases b <;> simp_all [approxAllowed]

theorem no_bound_no_approx {n : Nat} (v : Bool) :
    approxAllowed (n:=n) none v = false := by simp [approxAllowed]

/-! 4. Zero-error fast path. This is about the arithmetic error cap, not
    skipping shape checks, model verification or representability of values. -/
theorem dotCap_zero {n : Nat} (r : Row n) (c : Caps n)
    (zero : ∀ i, c i = 0) : dotCap r c = 0 := by
  induction r with
  | nil => rfl
  | cons a rs ih =>
    obtain ⟨k,i⟩ := a
    simp [dotCap,zero,ih]

def transportError {n : Nat} (rows : Rows n) (c : Caps n) : Caps n :=
  fun i => dotCap (rows i) c

def fastTransport {n : Nat} (rows : Rows n) (c : Caps n) (allZero : Bool) : Caps n :=
  if allZero then fun _ => 0 else transportError rows c

theorem fast_transport_equivalent {n : Nat} (rows : Rows n) (c : Caps n)
    (allZero : Bool) (cert : allZero = true → ∀ i, c i = 0) :
    fastTransport rows c allZero = transportError rows c := by
  cases hz : allZero
  · rfl
  · funext i
    simp [fastTransport,hz,transportError,dotCap_zero _ _ (cert hz)]

theorem zero_error_exact {n : Nat} (x estimate : Vec n) (c : Caps n)
    (h : Bounds (fun i => x i - estimate i) c)
    (zero : ∀ i, c i = 0) : x = estimate := by
  funext i
  have hp : (x i - estimate i).natAbs ≤ c i := h i
  rw [zero i] at hp
  omega

/-! 5. Cache scopes. The exact model identity is a trusted immutable owner
    token; no cryptographic or pointer identity property is asserted here.
    Observation row data are compared in full, not rank/hash alone. -/
inductive Strategy | rowSpace | coordinate | full
  deriving DecidableEq, Repr
structure CacheKey where
  modelToken : Nat
  validFrom : Nat
  strategy : Strategy
  observations : List (List (List (Int × Nat)))
  deriving DecidableEq, Repr

def cacheMatch (requested stored : CacheKey) : Bool := decide (requested = stored)

theorem cacheMatch_exact (request stored : CacheKey) :
    cacheMatch request stored = true ↔ request = stored := by
  simp [cacheMatch]

theorem cacheHit_scope (request stored : CacheKey) (h : cacheMatch request stored = true) :
    request.modelToken = stored.modelToken ∧
    request.validFrom = stored.validFrom ∧
    request.strategy = stored.strategy ∧
    request.observations = stored.observations := by
  have eq := (cacheMatch_exact _ _).mp h
  subst stored
  simp

def validAt (k : CacheKey) (epoch : Nat) : Bool := decide (k.validFrom ≤ epoch)

theorem rejects_before_validFrom (k : CacheKey) (epoch : Nat)
    (h : epoch < k.validFrom) : validAt k epoch = false := by
  simp [validAt,Nat.not_le.mpr h]

theorem cache_and_epoch_guard (requested stored : CacheKey) (epoch : Nat)
    (h : (cacheMatch requested stored && validAt stored epoch) = true) :
    requested = stored ∧ stored.validFrom ≤ epoch := by
  have h' : cacheMatch requested stored = true ∧ validAt stored epoch = true := by simpa using h
  exact ⟨(cacheMatch_exact _ _).mp h'.1, of_decide_eq_true h'.2⟩

def validInterval (k : CacheKey) (epoch horizon : Nat) : Bool :=
  validAt k epoch && decide (epoch ≤ horizon)

theorem validInterval_exact (k : CacheKey) (epoch horizon : Nat) :
    validInterval k epoch horizon = true ↔ k.validFrom ≤ epoch ∧ epoch ≤ horizon := by
  simp [validInterval,validAt]

/-! 6. Finite sanity checks and counterexamples. -/
def key0 : CacheKey := ⟨3,4,.coordinate,[[[(1,0)]]]⟩
example : cacheMatch key0 key0 = true := by decide
example : cacheMatch key0 {key0 with modelToken:=4} = false := by decide
example : cacheMatch key0 {key0 with validFrom:=5} = false := by decide
example : cacheMatch key0 {key0 with strategy:=.rowSpace} = false := by decide
example : cacheMatch key0 {key0 with observations:=[[[ (1,1) ]]]} = false := by decide
example : validAt key0 3 = false := by decide
example : validAt key0 4 = true := by decide
example : approxAllowed (n:=1) none true = false := by decide
example : approxAllowed (n:=1) (some (fun _ => 0)) false = false := by decide

/-- Missing support: dropping coordinate 1 while row depends on it is invalid. -/
def badMask : Mask 2 := fun i => decide (i = 0)
def badRow : Row 2 := [(1,1)]
def sample : Vec 2 := fun i => if i = 0 then 2 else 7
example : dot badRow (project badMask sample) ≠ dot badRow sample := by decide
example : ¬ Supported badRow badMask := by
  intro h
  have z := h 1 (1:Fin 2) (by decide) (by decide)
  contradiction

/-- A zero flag supplied without verification may understate nonzero error. -/
example : fastTransport (fun _ => [(1,0)] : Rows 1) (fun _ => 7) true 0 ≠
    transportError (fun _ => [(1,0)] : Rows 1) (fun _ => 7) 0 := by decide

def singleStep (b : Int) : Step 1 := ⟨fun _ => [(1,0)], fun _ => b⟩
def origin : Vec 1 := fun _ => 0
/-- Missing input history is not a zero input. -/
example : replay [singleStep 0] origin 0 ≠ replay [singleStep 8] origin 0 := by decide
example : replayBound [singleStep 0] (absVec origin) 0 = 0 := by decide
example : ¬ Bounds (replay [singleStep 8] origin)
    (replayBound [singleStep 0] (absVec origin)) := by
  intro h
  have z := h (0:Fin 1)
  contradiction

/-- Resetting absolute envelope to the current observation estimate is invalid
    if hidden coordinates are not reconstructible. -/
example : ¬ Bounds sample (fun _ => 2) := by
  intro h
  have z := h (1:Fin 2)
  contradiction

#print axioms trace_suffix
#print axioms suffix_observations_ignore_past
#print axioms suffix_relative_matches_global
#print axioms structural_terminal_exact
#print axioms structural_all_observations_exact
#print axioms current_output_exact
#print axioms close_transport_supported
#print axioms lazy_from_exact_checkpoint_sound
#print axioms lazy_matches_eager_from_same_origin
#print axioms lazy_some_sound
#print axioms refreshed_checkpoint_no_wider
#print axioms approx_requires_bound
#print axioms fast_transport_equivalent
#print axioms zero_error_exact
#print axioms cacheHit_scope
#print axioms cache_and_epoch_guard
#print axioms validInterval_exact
end WSGV04
