import Std
namespace PMWS022
/-- Natural-valued, nonnegative scalar abstract bound model. -/
structure Step where
  g : Nat
  d : Nat
  deriving DecidableEq, Repr
def bound (s : Step) (e : Nat) := s.g * e + s.d

theorem bound_mono (s : Step) {a b : Nat} (h : a ≤ b) :
    bound s a ≤ bound s b :=
  Nat.add_le_add_right (Nat.mul_le_mul_left s.g h) s.d

/-- A verifier checks actual transition's coefficient bounds against the
    forecast (or directly certifies its error inequality). This is sufficient
    even if actual choices vary arbitrarily at every step. -/
def Covered (actual proposed : Step) : Prop :=
  actual.g ≤ proposed.g ∧ actual.d ≤ proposed.d

theorem actual_step_covered (actual proposed : Step) (a b c : Nat)
    (hcov : Covered actual proposed) (hab : a ≤ b) (hc : c ≤ bound actual a) :
    c ≤ bound proposed b := by
  have hm : actual.g * a ≤ proposed.g * a := Nat.mul_le_mul_right a hcov.1
  have hj : actual.g * a + actual.d ≤ proposed.g * a + proposed.d :=
    Nat.add_le_add hm hcov.2
  exact Nat.le_trans hc (Nat.le_trans hj (bound_mono proposed hab))

/-- Includes current error at index 0, then one per step. -/
def envelope (e : Nat) : List Step → List Nat
  | [] => [e]
  | s::ss => e :: envelope (bound s e) ss

/-- Every actual transition need only satisfy the envelope inequality; it need not
    be equal to the bound transition. -/
def Trace : List Step → List Nat → Prop
  | [], [_] => True
  | s::ss, a::b::es => b ≤ bound s a ∧ Trace ss (b::es)
  | _, _ => False

def Safe (tol : Nat) (es : List Nat) := ∀ x ∈ es, x ≤ tol

theorem envelope_length (e : Nat) (ss : List Step) :
    (envelope e ss).length = ss.length + 1 := by
  induction ss generalizing e with
  | nil => rfl
  | cons s ss ih => simp [envelope, ih, Nat.add_assoc]

theorem envelope_trace (e : Nat) (ss : List Step) :
    Trace ss (envelope e ss) := by
  induction ss generalizing e with
  | nil => trivial
  | cons s ss ih =>
    cases ss with
    | nil => simp [envelope, Trace, bound]
    | cons q qs =>
      simpa [envelope, Trace] using ih (bound s e)

theorem trace_safe_of_bound (tol : Nat) (ss : List Step) (a b : Nat)
    (tail : List Nat) (h : a ≤ b) (ht : Trace ss (a::tail))
    (hs : Safe tol (envelope b ss)) : Safe tol (a::tail) := by
  induction ss generalizing a b tail with
  | nil =>
    cases tail with
    | nil =>
      intro x hx
      simp only [List.mem_cons, List.not_mem_nil, or_false] at hx
      subst x
      exact Nat.le_trans h (hs b (by simp [envelope]))
    | cons x xs => simp [Trace] at ht
  | cons s ss ih =>
    cases tail with
    | nil => simp [Trace] at ht
    | cons c cs =>
      have ht' : c ≤ bound s a ∧ Trace ss (c::cs) := ht
      have hs' : Safe tol (envelope (bound s b) ss) := by
        intro x hx
        exact hs x (by simp [envelope, hx])
      have htail := ih c (bound s b) cs
        (Nat.le_trans ht'.1 (bound_mono s h)) ht'.2 hs'
      intro x hx
      simp only [List.mem_cons] at hx
      rcases hx with rfl | hx
      · exact Nat.le_trans h (hs b (by simp [envelope]))
      · exact htail x (List.mem_cons.mpr hx)

def Robust (e tol : Nat) (ss : List Step) :=
  ∀ a tail, a ≤ e → Trace ss (a::tail) → Safe tol (a::tail)

/-- Necessity is only for scalar uncertainty allowing simultaneous saturation. -/
theorem robust_iff_envelope (e tol : Nat) (ss : List Step) :
    Robust e tol ss ↔ Safe tol (envelope e ss) := by
  constructor
  · intro h
    cases ss with
    | nil => exact h e [] (Nat.le_refl e) (by trivial)
    | cons s ss =>
      exact h e (envelope (bound s e) ss) (Nat.le_refl e) (envelope_trace e (s::ss))
  · intro hs a tail h ht
    exact trace_safe_of_bound tol ss a e tail h ht hs
end PMWS022

namespace PMWS022
structure Scope where
  run : Nat
  model : Nat
  epoch : Nat
  historyVersion : Nat
  deriving DecidableEq, Repr
/-- Abstract evidence, not an untrusted bool supplied by caller.
    Source is retained and supports authentic replay at lead. Exact checkpoint
    and complete actual log have to be checked separately at completion. -/
structure Reserve where
  scope : Scope
  lead : Nat
  sourceId : Nat
  deriving DecidableEq, Repr

/-- Only scope-matched reserve may shorten the approximate prefix.
    Absent reserve: full horizon. Lead >= horizon: full horizon. -/
def required (k : Scope) (h : Nat) : Option Reserve → Nat
  | none => h
  | some r => if r.scope = k then min h r.lead else h

def Guard (k : Scope) (h e tol : Nat) (r : Option Reserve) (ss : List Step) :=
  required k h r ≤ ss.length ∧ Safe tol (envelope e (ss.take (required k h r)))

theorem required_le_horizon (k : Scope) (h : Nat) (r : Option Reserve) :
    required k h r ≤ h := by
  cases r with
  | none => simp [required]
  | some r => by_cases he : r.scope = k <;> simp [required, he, Nat.min_le_left]
theorem no_reserve_requires_entire_horizon (k : Scope) (h : Nat) :
    required k h none = h := rfl
theorem stale_reserve_requires_entire_horizon (k : Scope) (h : Nat) (r : Reserve)
    (hn : r.scope ≠ k) : required k h (some r) = h := by simp [required, hn]
theorem reserve_lead_beyond_horizon (k : Scope) (h : Nat) (r : Reserve)
    (hl : h ≤ r.lead) : required k h (some r) = h := by
  by_cases he : r.scope = k <;> simp [required, he, Nat.min_eq_left hl]
theorem reserve_exact_lead (k : Scope) (h : Nat) (r : Reserve)
    (he : r.scope = k) (hl : r.lead ≤ h) :
    required k h (some r) = r.lead := by simp [required, he, Nat.min_eq_right hl]

theorem guard_robust_prefix (k : Scope) (h e tol : Nat) (r : Option Reserve)
    (ss : List Step) (hg : Guard k h e tol r ss) :
    Robust e tol (ss.take (required k h r)) :=
  (robust_iff_envelope e tol _).mpr hg.2

theorem guard_iff_robust_prefix (k : Scope) (h e tol : Nat) (r : Option Reserve)
    (ss : List Step) :
    Guard k h e tol r ss ↔
      required k h r ≤ ss.length ∧ Robust e tol (ss.take (required k h r)) := by
  constructor
  · intro hg
    exact ⟨hg.1, guard_robust_prefix k h e tol r ss hg⟩
  · intro hg
    exact ⟨hg.1, (robust_iff_envelope e tol _).mp hg.2⟩

theorem guard_checks_current (k : Scope) (h e tol : Nat) (r : Option Reserve)
    (ss : List Step) (hg : Guard k h e tol r ss) : e ≤ tol := by
  have hm : e ∈ envelope e (ss.take (required k h r)) := by
    cases ss.take (required k h r) <;> simp [envelope]
  exact hg.2 e hm

theorem guard_zero_horizon (k : Scope) (e tol : Nat) (r : Option Reserve)
    (ss : List Step) :
    Guard k 0 e tol r ss ↔ e ≤ tol := by
  have hz : required k 0 r = 0 := Nat.eq_zero_of_le_zero (required_le_horizon k 0 r)
  simp [Guard, hz, envelope, Safe]

theorem guard_zero_lead (k : Scope) (h e tol : Nat) (r : Reserve)
    (ss : List Step) (he : r.scope = k) (hl : r.lead = 0) :
    Guard k h e tol (some r) ss ↔ e ≤ tol := by
  simp [Guard, required, he, hl, envelope, Safe]

/-- Actual error must be covered at every committed approximate epoch,
    not only at the planned recovery point. -/
structure State where
  scope : Scope
  estimate : Int
  cap : Nat
  deriving DecidableEq, Repr

def StateSafe (truth : Int) (s : State) := (s.estimate - truth).natAbs ≤ s.cap
/-- Certificate delivered only by authentic native/replay reconstruction, at
    this epoch, with same actual model/history. Proof is abstract verifier output. -/
structure ExactCert (truth : Int) where
  scope : Scope
  restored : Int
  exact : restored = truth

def reset (truth : Int) (s : State) (c : Option (ExactCert truth)) : State :=
  match c with
  | none => s
  | some cert => if cert.scope = s.scope then
      { s with estimate := cert.restored, cap := 0 }
    else s

theorem reset_none (truth : Int) (s : State) : reset truth s none = s := rfl
theorem reset_stale (truth : Int) (s : State) (c : ExactCert truth)
    (hn : c.scope ≠ s.scope) : reset truth s (some c) = s := by simp [reset, hn]

theorem reset_valid (truth : Int) (s : State) (c : ExactCert truth)
    (he : c.scope = s.scope) :
    (reset truth s (some c)).estimate = truth ∧ (reset truth s (some c)).cap = 0 := by
  simp [reset, he, c.exact]
theorem reset_scope (truth : Int) (s : State) (c : Option (ExactCert truth)) :
    (reset truth s c).scope = s.scope := by
  cases c with
  | none => rfl
  | some c => by_cases h : c.scope = s.scope <;> simp [reset, h]
theorem reset_safe (truth : Int) (s : State) (c : Option (ExactCert truth))
    (hs : StateSafe truth s) : StateSafe truth (reset truth s c) := by
  cases c with
  | none => exact hs
  | some c => by_cases h : c.scope = s.scope <;> simp_all [reset, StateSafe, c.exact]

/-- Reserve and forecast do not reset an inherited cap. -/
def planOnly (s : State) (_r : Option Reserve) (_ss : List Step) := s
theorem planning_preserves_error (s : State) (r : Option Reserve) (ss : List Step) :
    (planOnly s r ss).cap = s.cap := rfl

/-- Safe cycle: admit robust prefix; actual certificate must arrive before early
    truncation can be treated as completed. If missing, do not commit another
    approximate transition from that plan. -/
def complete (truth : Int) (s : State) (c : Option (ExactCert truth)) : Option State :=
  match c with
  | none => none
  | some cert => if cert.scope = s.scope then some (reset truth s c) else none

theorem completion_requires_cert (truth : Int) (s v : State)
    (c : Option (ExactCert truth)) (h : complete truth s c = some v) :
    ∃ cert, c = some cert ∧ cert.scope = s.scope ∧ v.estimate = truth ∧ v.cap = 0 := by
  cases c with
  | none => simp [complete] at h
  | some c =>
    by_cases he : c.scope = s.scope
    · have hv : reset truth s (some c) = v := by simpa [complete, he] using h
      exact ⟨c, rfl, he, hv ▸ reset_valid truth s c he⟩
    · simp [complete, he] at h

theorem missing_completion_refuses (truth : Int) (s : State) :
    complete truth s none = none := rfl

/-- The source model token denotes the immutable transition FAMILY, while
    actual transition choices and inputs advance historyVersion. This is the
    expected epoch; actual endpoint historyVersion is separately supplied by
    the verified complete replay log. -/
def endpoint (origin : Scope) (n actualHistoryVersion : Nat) : Scope :=
  { origin with epoch := origin.epoch + n, historyVersion := actualHistoryVersion }

def completeAt (origin : Scope) (n historyVersion : Nat) (truth : Int)
    (s : State) (c : Option (ExactCert truth)) : Option State :=
  if s.scope = endpoint origin n historyVersion then complete truth s c else none

theorem completeAt_refuses_wrong_endpoint (origin : Scope) (n v : Nat)
    (truth : Int) (s : State) (c : Option (ExactCert truth))
    (hn : s.scope ≠ endpoint origin n v) :
    completeAt origin n v truth s c = none := by simp [completeAt, hn]

theorem completeAt_sound (origin : Scope) (n v : Nat) (truth : Int) (s out : State)
    (c : Option (ExactCert truth)) (h : completeAt origin n v truth s c = some out) :
    s.scope = endpoint origin n v ∧ out.estimate = truth ∧ out.cap = 0 := by
  by_cases he : s.scope = endpoint origin n v
  · have hc : complete truth s c = some out := by simpa [completeAt, he] using h
    obtain ⟨_, _, _, ht, hz⟩ := completion_requires_cert truth s out c hc
    exact ⟨he, ht, hz⟩
  · simp [completeAt, he] at h

end PMWS022

namespace PMWS022

theorem guard_has_full_required_prefix (k : Scope) (h e tol : Nat) (r : Option Reserve)
    (ss : List Step) (hg : Guard k h e tol r ss) :
    (envelope e (ss.take (required k h r))).length = required k h r + 1 := by
  rw [envelope_length, List.length_take, Nat.min_eq_left hg.1]

theorem guard_refuses_short_envelope (k : Scope) (h e tol : Nat) (r : Option Reserve)
    (ss : List Step) (hs : ss.length < required k h r) :
    ¬ Guard k h e tol r ss := by
  intro hg
  exact (Nat.not_le_of_gt hs) hg.1

theorem safe_append (tol : Nat) (xs ys : List Nat)
    (hx : Safe tol xs) (hy : Safe tol ys) : Safe tol (xs ++ ys) := by
  intro x hxmem
  rcases List.mem_append.mp hxmem with hm|hm
  · exact hx x hm
  · exact hy x hm

/-- Post-recovery exact path has zero mathematical error only, independent of
    numeric implementation roundoff. -/
theorem exact_tail_safe (tol n : Nat) : Safe tol (List.replicate n 0) := by
  intro x hx
  have he : x = 0 := List.eq_of_mem_replicate hx
  simp [he]

theorem completed_prefix_and_exact_tail_safe (k : Scope) (h e tol : Nat)
    (r : Option Reserve) (ss : List Step) (hg : Guard k h e tol r ss)
    (a : Nat) (tail : List Nat) (ha : a ≤ e)
    (ht : Trace (ss.take (required k h r)) (a::tail))
    (truth : Int) (state recovered : State) (cert : Option (ExactCert truth))
    (actualHistoryVersion : Nat)
    (hc : completeAt k (required k h r) actualHistoryVersion truth state cert = some recovered) :
    recovered.estimate = truth ∧ recovered.cap = 0 ∧
      Safe tol (a::tail ++ List.replicate (h - required k h r) 0) := by
  obtain ⟨_, he, hz⟩ := completeAt_sound k (required k h r) actualHistoryVersion truth state recovered cert hc
  exact ⟨he, hz, safe_append tol _ _ (guard_robust_prefix k h e tol r ss hg a tail ha ht)
    (exact_tail_safe tol _)⟩

def k0 : Scope := ⟨1, 2, 0, 3⟩
def k1 : Scope := ⟨1, 2, 1, 4⟩
def r0 : Reserve := ⟨k0, 1, 9⟩

/-- Gain/defect and timing checked against every prefix including current. -/
example : envelope 1 [⟨2,1⟩, ⟨3,2⟩] = [1,3,11] := rfl
example : envelope 1 [⟨10,0⟩, ⟨0,0⟩] = [1,10,0] := rfl
example : ¬ Safe 2 (envelope 1 [⟨10,0⟩, ⟨0,0⟩]) := by
  intro h
  have bad := h 10 (by simp [envelope, bound])
  omega
example : Safe 3 (envelope 1 [⟨2,1⟩]) := by
  simp [Safe, envelope, bound]
example : required k0 2 none = 2 := rfl
example : required k0 2 (some r0) = 1 := by decide
example : required k1 2 (some r0) = 2 := by decide
example : required k0 0 (some r0) = 0 := by decide
example : Guard k0 2 1 3 (some r0) [⟨2,1⟩] := by
  simp [Guard, required, r0, k0, Safe, envelope, bound, Nat.min_eq_right (by decide : 1 ≤ 2)]
example : ¬ Guard k0 2 1 3 none [⟨2,1⟩] := by
  simp [Guard, required]
example : ¬ Guard k0 0 4 3 none [] := by
  simp [Guard, required, envelope, Safe]
example : ¬ Guard k0 10 4 3 (some ⟨k0,0,9⟩) [] := by
  simp [Guard, required, envelope, Safe]
/-- Valid transition assumption violated: claimed g=1,d=0, actual g=2. -/
example : ¬ Trace [⟨1,0⟩] [1,2] := by simp [Trace, bound]
example : Trace [⟨2,0⟩] [1,2] := by simp [Trace, bound]
example : ¬ Safe 1 [1,2] := by simp [Safe]
/-- Same counterexample for missed additive defect, even at zero error. -/
example : ¬ Trace [⟨1,0⟩] [0,1] := by simp [Trace, bound]
example : Trace [⟨1,1⟩] [0,1] := by simp [Trace, bound]
/-- Reserve is not completion; no fabricated zero when source vanishes. -/
def s0 : State := ⟨k1, 7, 2⟩
example : StateSafe 6 s0 := by unfold StateSafe s0; decide
example : (planOnly s0 (some r0) [⟨0,0⟩]).cap = 2 := rfl
example : complete 6 s0 none = none := rfl
example : reset 6 s0 (some ⟨k0, 6, rfl⟩) = s0 := by decide
example : (reset 6 s0 (some ⟨k1, 6, rfl⟩)).estimate = 6 := by decide
example : (reset 6 s0 (some ⟨k1, 6, rfl⟩)).cap = 0 := by decide

example : completeAt k0 1 4 6 s0 (some ⟨k1, 6, rfl⟩) ≠ none := by
  simp [completeAt, endpoint, k0, k1, s0, complete, reset]
example : completeAt k0 2 4 6 s0 (some ⟨k1, 6, rfl⟩) = none := by
  simp [completeAt, endpoint, k0, k1, s0]

example : Covered ⟨1,1⟩ ⟨2,1⟩ := by simp [Covered]
example : ¬ Covered ⟨2,0⟩ ⟨1,0⟩ := by simp [Covered]
example : ¬ Covered ⟨1,1⟩ ⟨1,0⟩ := by simp [Covered]
#print axioms actual_step_covered
#print axioms completeAt_sound
#print axioms bound_mono
#print axioms envelope_length
#print axioms envelope_trace
#print axioms trace_safe_of_bound
#print axioms robust_iff_envelope
#print axioms required_le_horizon
#print axioms guard_robust_prefix
#print axioms guard_iff_robust_prefix
#print axioms guard_checks_current
#print axioms guard_zero_horizon
#print axioms guard_zero_lead
#print axioms reset_valid
#print axioms reset_scope
#print axioms reset_safe
#print axioms planning_preserves_error
#print axioms completion_requires_cert
#print axioms guard_has_full_required_prefix
#print axioms guard_refuses_short_envelope
#print axioms completed_prefix_and_exact_tail_safe
end PMWS022
