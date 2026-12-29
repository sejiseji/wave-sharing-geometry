import Std
namespace ObservationBank
def Vec (n : Nat) := Fin n → Int
def vadd {n : Nat} (a b : Vec n) : Vec n := fun i => a i + b i
def vsub {n : Nat} (a b : Vec n) : Vec n := fun i => a i - b i
def vzero {n : Nat} : Vec n := fun _ => 0

/-- Additive observation row, abstracting exact coefficients. -/
structure Row (n : Nat) where
  eval : Vec n → Int
  zero : eval vzero = 0
  add : ∀ a b, eval (vadd a b) = eval a + eval b
  sub : ∀ a b, eval (vsub a b) = eval a - eval b

abbrev Candidate (n : Nat) := List (Row n)
abbrev Bank (n : Nat) := List (Candidate n)
def stacked {n : Nat} (bank : Bank n) : Candidate n := bank.flatten
def evaluate {n : Nat} (rows : Candidate n) (x : Vec n) : List Int :=
  rows.map (fun r => r.eval x)

theorem evaluate_append {n : Nat} (a b : Candidate n) (x : Vec n) :
    evaluate (a ++ b) x = evaluate a x ++ evaluate b x := by
  simp [evaluate]

theorem evaluate_stacked {n : Nat} (bank : Bank n) (x : Vec n) :
    evaluate (stacked bank) x = (bank.map (fun rows => evaluate rows x)).flatten := by
  induction bank with
  | nil => rfl
  | cons rows bank ih => simp [stacked, evaluate, ih, List.flatten]

theorem candidate_rows_in_bank {n : Nat} (bank : Bank n) (rows : Candidate n)
    (h : rows ∈ bank) : ∀ r ∈ rows, r ∈ stacked bank := by
  intro r hr
  exact List.mem_flatten.mpr ⟨rows, h, hr⟩

/-- A verified row-index map (including duplicate rows) from candidate to bank. -/
structure Projection {n : Nat} (rows flat : Candidate n) where
  index : Fin rows.length → Fin flat.length
  valid : ∀ i, rows[i.val]'i.isLt = flat[(index i).val]'(index i).isLt

theorem declared_has_projection {n : Nat} (bank : Bank n) (rows : Candidate n)
    (hr : rows ∈ bank) : Nonempty (Projection rows (stacked bank)) := by
  classical
  have hex : ∀ i : Fin rows.length, ∃ j : Fin (stacked bank).length,
      rows[i.val]'i.isLt = (stacked bank)[j.val]'j.isLt := by
    intro i
    have hm := candidate_rows_in_bank bank rows hr (rows[i.val]'i.isLt) (List.getElem_mem i.isLt)
    obtain ⟨j, hj⟩ := List.get_of_mem hm
    exact ⟨j, hj.symm⟩
  exact ⟨⟨fun i => Classical.choose (hex i), fun i => Classical.choose_spec (hex i)⟩⟩

theorem eval_get {n : Nat} (rows : Candidate n) (x : Vec n) (i : Fin rows.length) :
    (evaluate rows x)[i.val]'(by simp [evaluate]) = (rows[i.val]'i.isLt).eval x := by
  simp [evaluate]

theorem projection_exact {n : Nat} (rows flat : Candidate n) (p : Projection rows flat)
    (x : Vec n) (i : Fin rows.length) :
    (evaluate rows x)[i.val]'(by simp [evaluate]) =
      (evaluate flat x)[(p.index i).val]'(by simp [evaluate]) := by
  rw [eval_get, eval_get, p.valid]

/-- Coordinatewise absolute scalar error caps in bank row order. -/
def BankCap {n : Nat} (rows : Candidate n) (actual approx : Vec n)
    (caps : Fin rows.length → Nat) : Prop :=
  ∀ i, (((rows[i.val]'i.isLt).eval approx) - ((rows[i.val]'i.isLt).eval actual)).natAbs ≤ caps i

theorem projection_preserves_cap {n : Nat} (rows flat : Candidate n)
    (p : Projection rows flat) (actual approx : Vec n) (caps : Fin flat.length → Nat)
    (h : BankCap flat actual approx caps) :
    BankCap rows actual approx (fun i => caps (p.index i)) := by
  intro i
  rw [p.valid]
  exact h (p.index i)

theorem projection_uniform_tol {n : Nat} (rows flat : Candidate n)
    (p : Projection rows flat) (actual approx : Vec n) (caps : Fin flat.length → Nat)
    (tol : Nat) (h : BankCap flat actual approx caps) (ht : ∀ i, caps i ≤ tol) :
    ∀ i : Fin rows.length, ((rows[i.val]'i.isLt).eval approx - (rows[i.val]'i.isLt).eval actual).natAbs ≤ tol := by
  intro i
  exact Nat.le_trans (projection_preserves_cap rows flat p actual approx caps h i) (ht (p.index i))

/-- Projection preserves inherited row error, not magically exactness. -/
theorem additive_error_observation {n : Nat} (row : Row n) (actual approx : Vec n) :
    row.eval approx - row.eval actual = row.eval (vsub approx actual) :=
  (row.sub approx actual).symm

def BankEquivalent {n : Nat} (bank : Bank n) (a b : Vec n) : Prop :=
  ∀ r ∈ stacked bank, r.eval a = r.eval b

theorem bank_equivalent_all_declared {n : Nat} (bank : Bank n) (a b : Vec n)
    (he : BankEquivalent bank a b) :
    ∀ rows ∈ bank, evaluate rows a = evaluate rows b := by
  intro rows hr
  apply List.map_congr_left
  intro r hm
  exact he r (candidate_rows_in_bank bank rows hr r hm)

theorem all_declared_bank_equivalent {n : Nat} (bank : Bank n) (a b : Vec n)
    (ha : ∀ rows ∈ bank, evaluate rows a = evaluate rows b) :
    BankEquivalent bank a b := by
  intro r hr
  obtain ⟨rows, hrows, hr⟩ := List.mem_flatten.mp hr
  have hm := ha rows hrows
  obtain ⟨i, hi⟩ := List.get_of_mem hr
  have hget := congrArg (fun l : List Int => l[i.val]?) hm
  simp [evaluate, List.getElem?_eq_getElem, i.isLt, ← hi] at hget
  rw [← hi]
  exact hget

theorem bank_equiv_iff_all_declared {n : Nat} (bank : Bank n) (a b : Vec n) :
    BankEquivalent bank a b ↔ (∀ rows ∈ bank, evaluate rows a = evaluate rows b) :=
  ⟨bank_equivalent_all_declared bank a b, all_declared_bank_equivalent bank a b⟩
end ObservationBank

namespace ObservationBank
/-- Sequence of banks declared before actual choices. Choices are known only at
    reveal, independently at each epoch. -/
def AdmittedChoices {n : Nat} : List (Bank n) → List (Candidate n) → Prop
  | [], [] => True
  | b::bs, c::cs => c ∈ b ∧ AdmittedChoices bs cs
  | _, _ => False

def AllEquivalent {n : Nat} : List (Bank n) → List (Vec n) → List (Vec n) → Prop
  | [], [], [] => True
  | b::bs, a::as, v::vs => BankEquivalent b a v ∧ AllEquivalent bs as vs
  | _, _, _ => False

def observedTrace {n : Nat} (states : List (Vec n)) (choices : List (Candidate n)) :=
  List.zipWith (fun x rows => evaluate rows x) states choices

theorem every_future_choice_exact {n : Nat} (banks : List (Bank n))
    (actual approx : List (Vec n)) (choices : List (Candidate n))
    (ha : AllEquivalent banks actual approx)
    (hc : AdmittedChoices banks choices) :
    observedTrace actual choices = observedTrace approx choices := by
  induction banks generalizing actual approx choices with
  | nil =>
    cases actual <;> cases approx <;> cases choices <;> simp_all [AllEquivalent, AdmittedChoices, observedTrace]
  | cons b bs ih =>
    cases actual with
    | nil => simp [AllEquivalent] at ha
    | cons a as =>
      cases approx with
      | nil => simp [AllEquivalent] at ha
      | cons v vs =>
        cases choices with
        | nil => simp [AdmittedChoices] at hc
        | cons c cs =>
          have h1 : BankEquivalent b a v ∧ AllEquivalent bs as vs := ha
          have h2 : c ∈ b ∧ AdmittedChoices bs cs := hc
          simp only [observedTrace, List.zipWith_cons_cons]
          rw [bank_equivalent_all_declared b a v h1.1 c h2.1]
          exact congrArg (List.cons (evaluate c v)) (ih as vs cs h1.2 h2.2)

theorem choices_length {n : Nat} (banks : List (Bank n)) (choices : List (Candidate n))
    (hc : AdmittedChoices banks choices) : choices.length = banks.length := by
  induction banks generalizing choices with
  | nil => cases choices <;> simp_all [AdmittedChoices]
  | cons b bs ih =>
    cases choices with
    | nil => simp [AdmittedChoices] at hc
    | cons c cs =>
      have h : c ∈ b ∧ AdmittedChoices bs cs := hc
      simp [ih cs h.2]

def CloseRows (tol : Nat) : List Int → List Int → Prop
  | [], [] => True
  | a::as, b::bs => (b-a).natAbs ≤ tol ∧ CloseRows tol as bs
  | _, _ => False

def BankTol {n : Nat} (bank : Bank n) (a b : Vec n) (tol : Nat) : Prop :=
  ∀ r ∈ stacked bank, (r.eval b-r.eval a).natAbs ≤ tol

theorem rowwise_to_close {n : Nat} (rows : Candidate n) (a b : Vec n) (tol : Nat)
    (h : ∀ r ∈ rows, (r.eval b-r.eval a).natAbs ≤ tol) :
    CloseRows tol (evaluate rows a) (evaluate rows b) := by
  induction rows with
  | nil => trivial
  | cons r rs ih =>
    have hhead := h r (by simp)
    have htail : ∀ r ∈ rs, (r.eval b-r.eval a).natAbs ≤ tol := by
      intro rr hm
      exact h rr (by simp [hm])
    exact ⟨hhead, ih htail⟩

theorem every_candidate_within_tol {n : Nat} (bank : Bank n) (rows : Candidate n) (a b : Vec n)
    (tol : Nat) (h : BankTol bank a b tol) (hr : rows ∈ bank) :
    CloseRows tol (evaluate rows a) (evaluate rows b) :=
  rowwise_to_close rows a b tol (fun r hm => h r (candidate_rows_in_bank bank rows hr r hm))

def AllBankTol {n : Nat} (tol : Nat) : List (Bank n) → List (Vec n) → List (Vec n) → Prop
  | [], [], [] => True
  | b::bs, a::as, v::vs => BankTol b a v tol ∧ AllBankTol tol bs as vs
  | _, _, _ => False

def TraceClose (tol : Nat) : List (List Int) → List (List Int) → Prop
  | [], [] => True
  | a::as, b::bs => CloseRows tol a b ∧ TraceClose tol as bs
  | _, _ => False

theorem every_future_choice_within_tol {n : Nat} (banks : List (Bank n))
    (actual approx : List (Vec n)) (choices : List (Candidate n)) (tol : Nat)
    (ha : AllBankTol tol banks actual approx) (hc : AdmittedChoices banks choices) :
    TraceClose tol (observedTrace actual choices) (observedTrace approx choices) := by
  induction banks generalizing actual approx choices with
  | nil =>
    cases actual <;> cases approx <;> cases choices <;> simp_all [AllBankTol, AdmittedChoices, observedTrace, TraceClose]
  | cons b bs ih =>
    cases actual with
    | nil => simp [AllBankTol] at ha
    | cons a as =>
      cases approx with
      | nil => simp [AllBankTol] at ha
      | cons v vs =>
        cases choices with
        | nil => simp [AdmittedChoices] at hc
        | cons c cs =>
          have h1 : BankTol b a v tol ∧ AllBankTol tol bs as vs := ha
          have h2 : c ∈ b ∧ AdmittedChoices bs cs := hc
          exact ⟨every_candidate_within_tol b c a v tol h1.1 h2.1, ih as vs cs h1.2 h2.2⟩

/-- Exact observed history is an immutable prefix. A new bank at current epoch
    changes only suffix selection. -/
def appendFuture (past future : List (List Int)) := past ++ future
theorem past_unchanged (past future : List (List Int)) :
    (appendFuture past future).take past.length = past := by
  simp [appendFuture]

structure Key where
  run : Nat
  modelFamily : Nat
  epoch : Nat
  historyVersion : Nat
  generation : Nat
  deriving DecidableEq, Repr
structure State (n : Nat) where
  key : Key
  bank : Bank n
  estimate : Vec n
  inherited : Fin n → Nat
  tolerance : Nat
  replaySource : Option Nat
  past : List (List Int)
  revealed : Bool

def CoordinateSafe {n : Nat} (truth : Vec n) (s : State n) : Prop :=
  ∀ i, (s.estimate i - truth i).natAbs ≤ s.inherited i

/-- Validated evidence that current physical state representation suffices for
    the new bank. In abstract model proof certifies all bank row errors; actual
    Rust verifier derives exact/approx reconstruction from retained representation.
    Evidence must not be manufactured from a requested tolerance or a cache hash. -/
structure Replacement {n : Nat} (truth : Vec n) (current : State n) where
  expected : Key
  newBank : Bank n
  caps : Fin (stacked newBank).length → Nat
  boundProof : BankCap (stacked newBank) truth current.estimate caps
  withinTolerance : ∀ i, caps i ≤ current.tolerance

def replace {n : Nat} (truth : Vec n) (s : State n) (p : Replacement truth s) : Option (State n) :=
  if p.expected = s.key ∧ s.revealed = false then
    some { s with bank := p.newBank, key := {s.key with generation := s.key.generation + 1} }
  else none

theorem reveal_blocks_replace {n : Nat} (truth : Vec n) (s : State n) (p : Replacement truth s)
    (hr : s.revealed = true) : replace truth s p = none := by simp [replace, hr]
theorem stale_blocks_replace {n : Nat} (truth : Vec n) (s : State n) (p : Replacement truth s)
    (hn : p.expected ≠ s.key) : replace truth s p = none := by simp [replace, hn]
theorem replacement_spec {n : Nat} (truth : Vec n) (s out : State n)
    (p : Replacement truth s) (h : replace truth s p = some out) :
    p.expected = s.key ∧ s.revealed = false ∧
    out.bank = p.newBank ∧ out.estimate = s.estimate ∧ out.inherited = s.inherited ∧
    out.replaySource = s.replaySource ∧ out.past = s.past ∧ out.revealed = false ∧
    out.key = {s.key with generation := s.key.generation + 1} := by
  by_cases he : p.expected = s.key ∧ s.revealed = false
  · have hout : { s with bank := p.newBank, key := {s.key with generation := s.key.generation + 1} } = out := by
      simpa [replace, he] using h
    subst out
    simp_all
  · simp [replace, he] at h

theorem replacement_preserves_coordinate_safe {n : Nat} (truth : Vec n) (s out : State n)
    (p : Replacement truth s) (h : replace truth s p = some out)
    (hs : CoordinateSafe truth s) : CoordinateSafe truth out := by
  obtain ⟨_, _, _, he, hi, _⟩ := replacement_spec truth s out p h
  simpa [CoordinateSafe, he, hi] using hs

theorem replacement_new_bank_safe {n : Nat} (truth : Vec n) (s out : State n)
    (p : Replacement truth s) (h : replace truth s p = some out) :
    BankCap (stacked p.newBank) truth out.estimate p.caps := by
  obtain ⟨_, _, _, he, _⟩ := replacement_spec truth s out p h
  rw [he]
  exact p.boundProof

theorem replacement_tolerance_unchanged {n : Nat} (truth : Vec n) (s out : State n)
    (p : Replacement truth s) (h : replace truth s p = some out) :
    out.tolerance = s.tolerance := by
  by_cases he : p.expected = s.key ∧ s.revealed = false
  · have hout : { s with bank := p.newBank, key := {s.key with generation := s.key.generation + 1} } = out := by
      simpa [replace, he] using h
    subst out
    rfl
  · simp [replace, he] at h

theorem replacement_projection_within_tol {n : Nat} (truth : Vec n) (s out : State n)
    (p : Replacement truth s) (h : replace truth s p = some out)
    (rows : Candidate n) (q : Projection rows (stacked p.newBank)) :
    ∀ i : Fin rows.length,
      ((rows[i.val]'i.isLt).eval out.estimate - (rows[i.val]'i.isLt).eval truth).natAbs
      ≤ out.tolerance := by
  rw [replacement_tolerance_unchanged truth s out p h]
  exact projection_uniform_tol rows (stacked p.newBank) q truth out.estimate p.caps
    s.tolerance (replacement_new_bank_safe truth s out p h) p.withinTolerance

def commitOrKeep {n : Nat} (truth : Vec n) (s : State n) (p : Replacement truth s) :=
  (replace truth s p).getD s

theorem refusal_atomic {n : Nat} (truth : Vec n) (s : State n) (p : Replacement truth s)
    (h : replace truth s p = none) : commitOrKeep truth s p = s := by
  simp [commitOrKeep, h]
theorem reusing_retired_generation_refuses {n : Nat} (truth : Vec n) (s out : State n)
    (p : Replacement truth s) (q : Replacement truth out) (h : replace truth s p = some out)
    (hq : q.expected = s.key) : replace truth out q = none := by
  apply stale_blocks_replace
  rw [hq]
  intro hsame
  obtain ⟨_, _, _, _, _, _, _, _, hk⟩ := replacement_spec truth s out p h
  have hg := congrArg Key.generation (hsame.trans hk)
  simp at hg

end ObservationBank

namespace ObservationBank

def rowAt {n : Nat} (i : Fin n) : Row n :=
  ⟨fun v => v i, rfl, fun _ _ => rfl, fun _ _ => rfl⟩
def zeroState : Vec 2 := vzero
def hiddenState : Vec 2 := fun i => if i.val = 0 then 0 else 10
def firstRow : Row 2 := rowAt 0
def secondRow : Row 2 := rowAt 1
def reducedBank : Bank 2 := [[firstRow]]
def fullBank : Bank 2 := [[firstRow], [secondRow]]
example : evaluate [firstRow] hiddenState = evaluate [firstRow] zeroState := rfl
example : evaluate [secondRow] hiddenState ≠ evaluate [secondRow] zeroState := by decide
example : evaluate (stacked fullBank) hiddenState = [0,10] := rfl
example : evaluate (stacked fullBank) zeroState = [0,0] := rfl
/-- Omission invalidates claims that ALL actual future choices are supported. -/
example : BankEquivalent reducedBank hiddenState zeroState := by
  intro r hr
  simp [stacked, reducedBank] at hr
  subst r
  rfl
example : ¬ BankEquivalent fullBank hiddenState zeroState := by
  intro h
  have bad := h secondRow (by simp [stacked, fullBank])
  change (10 : Int) = 0 at bad
  omega
example : AdmittedChoices [fullBank, fullBank] [[firstRow], [secondRow]] := by
  simp [AdmittedChoices, fullBank]
example : ¬ AdmittedChoices [reducedBank] [[secondRow]] := by
  simp [AdmittedChoices, reducedBank]
  intro he
  have h := congrArg (fun r : Row 2 => r.eval hiddenState) he
  change (10 : Int) = 0 at h
  omega

def reversed : Candidate 2 := [secondRow,firstRow]
def reverseProjection : Projection reversed (stacked fullBank) where
  index := fun i => ⟨1-i.val, by dsimp [stacked, fullBank]; omega⟩
  valid := by
    intro i
    rcases i with ⟨i,hi⟩
    have h : i = 0 ∨ i = 1 := by change i < 2 at hi; omega
    rcases h with h|h <;> subst i <;> rfl

example : evaluate reversed hiddenState = [10,0] := rfl
example : BankCap (stacked fullBank) hiddenState zeroState (fun i => if i.val = 0 then 0 else 10) := by
  intro i
  rcases i with ⟨i,hi⟩
  have h : i = 0 ∨ i = 1 := by change i < 2 at hi; omega
  rcases h with h|h <;> subst i <;> decide +revert

def key0 : Key := ⟨5, 7, 0, 2, 0⟩
def key1 : Key := ⟨5, 7, 1, 3, 0⟩
def st : State 2 :=
  ⟨key1, reducedBank, zeroState, fun _ => 10, 10, some 8, [[21]], false⟩
def replaceGood : Replacement hiddenState st where
  expected := key1
  newBank := fullBank
  caps := fun _ => 10
  boundProof := by
    intro i
    rcases i with ⟨i,hi⟩
    have h : i = 0 ∨ i = 1 := by change i < 2 at hi; omega
    rcases h with h|h <;> subst i <;> decide +revert
  withinTolerance := fun _ => Nat.le_refl 10
def replaceStale : Replacement hiddenState st := {replaceGood with expected := key0}

example : replace hiddenState st replaceStale = none := rfl
example : (commitOrKeep hiddenState st replaceGood).past = [[21]] := rfl
example : (commitOrKeep hiddenState st replaceGood).replaySource = some 8 := rfl
example : (commitOrKeep hiddenState st replaceGood).inherited 1 = 10 := rfl
example : (commitOrKeep hiddenState st replaceGood).key.generation = 1 := rfl
example : (commitOrKeep hiddenState st replaceStale).key = key1 := rfl

/-- Even an honest inherited cap cannot justify a new bank of tolerance 1. -/
def stringent : State 2 := {st with tolerance := 1}
theorem no_fabricated_small_cap :
    ¬ ∃ p : Replacement hiddenState stringent, p.newBank = fullBank := by
  intro h
  obtain ⟨p, hp⟩ := h
  cases p with
  | mk expected bank caps proof tol =>
    dsimp at hp
    subst bank
    have hBound := proof ⟨1, by decide⟩
    have hTol := tol ⟨1, by decide⟩
    have hh : 10 ≤ caps ⟨1, by decide⟩ := hBound
    have ht : caps ⟨1, by decide⟩ ≤ 1 := hTol
    omega

#print axioms evaluate_stacked
#print axioms declared_has_projection
#print axioms projection_exact
#print axioms projection_preserves_cap
#print axioms projection_uniform_tol
#print axioms additive_error_observation
#print axioms bank_equiv_iff_all_declared
#print axioms every_future_choice_exact
#print axioms every_future_choice_within_tol
#print axioms past_unchanged
#print axioms replacement_spec
#print axioms replacement_preserves_coordinate_safe
#print axioms replacement_new_bank_safe
#print axioms replacement_projection_within_tol
#print axioms refusal_atomic
#print axioms reusing_retired_generation_refuses
#print axioms no_fabricated_small_cap
end ObservationBank
