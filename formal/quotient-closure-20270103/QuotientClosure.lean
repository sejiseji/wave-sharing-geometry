import Std
namespace QuotientClosure

-- A row has already been grouped by source class, in a common fixed order.
-- The grouping contract is external: every original coefficient appears once.
def aggregate : List Int → Int
  | [] => 0
  | a::as => a + aggregate as

def directBlock : List Int → Int → Int
  | [], _ => 0
  | a::as, x => a*x + directBlock as x

theorem block_factor (a : List Int) (x : Int) :
    directBlock a x = aggregate a * x := by
  induction a with
  | nil => simp [directBlock, aggregate]
  | cons a as ih => simp [directBlock, aggregate, ih, Int.add_mul]

def signature (row : List (List Int)) : List Int := row.map aggregate

def dot : List Int → List Int → Int
  | a::as, x::xs => a*x + dot as xs
  | _, _ => 0

def directRow : List (List Int) → List Int → Int
  | a::as, x::xs => directBlock a x + directRow as xs
  | _, _ => 0

theorem row_factor (row : List (List Int)) (x : List Int) :
    directRow row x = dot (signature row) x := by
  induction row generalizing x with
  | nil => simp [directRow, signature, dot]
  | cons a as ih =>
    cases x with
    | nil => simp [directRow, dot, signature]
    | cons x xs =>
      simp [directRow, signature, dot, block_factor, ih]

theorem row_certificate (a b : List (List Int)) (x : List Int)
    (h : signature a = signature b) : directRow a x = directRow b x := by
  rw [row_factor, row_factor, h]

theorem dot_zero (a : List Int) : dot a [] = 0 := by
  cases a <;> rfl

theorem equal_all_states_iff (a b : List Int) (hlen : a.length = b.length) :
    (∀ x : List Int, dot a x = dot b x) ↔ a = b := by
  constructor
  · intro h
    induction a generalizing b with
    | nil =>
      cases b with
      | nil => rfl
      | cons b bs => simp at hlen
    | cons a as ih =>
      cases b with
      | nil => simp at hlen
      | cons b bs =>
        have hab := h [1]
        simp [dot, dot_zero] at hab
        have htail : ∀ x : List Int, dot as x = dot bs x := by
          intro x
          have hz := h (0::x)
          simpa [dot] using hz
        have hl : as.length = bs.length := by simpa using hlen
        simp [hab, ih bs hl htail]
  · intro h; subst b; intro x; rfl

theorem universal_certificate_iff (a b : List (List Int))
    (h : a.length = b.length) :
    (∀ x : List Int, directRow a x = directRow b x) ↔ signature a = signature b := by
  have hl : (signature a).length = (signature b).length := by simpa [signature] using h
  rw [← equal_all_states_iff (signature a) (signature b) hl]
  constructor <;> intro he x <;> simpa only [row_factor] using he x

theorem dot_replicate_zero (a : List Int) (n : Nat) :
    dot a (List.replicate n 0) = 0 := by
  induction a generalizing n with
  | nil => simp [dot]
  | cons a as ih =>
    cases n with
    | zero => simp [dot]
    | succ n => simp [List.replicate_succ, dot, ih]

theorem full_states_iff (a b : List Int) (hlen : a.length = b.length) :
    (∀ x : List Int, x.length = a.length → dot a x = dot b x) ↔ a = b := by
  constructor
  · intro h
    induction a generalizing b with
    | nil =>
      cases b with
      | nil => rfl
      | cons b bs => simp at hlen
    | cons a as ih =>
      cases b with
      | nil => simp at hlen
      | cons b bs =>
        have hl : as.length = bs.length := by simpa using hlen
        have hab := h (1 :: List.replicate as.length 0) (by simp)
        simp [dot, dot_replicate_zero] at hab
        have htail : ∀ x : List Int, x.length = as.length → dot as x = dot bs x := by
          intro x hx
          have hz := h (0::x) (by simp [hx])
          simpa [dot] using hz
        simp [hab, ih bs hl htail]
  · intro h; subst b; intro x hx; rfl

theorem finite_full_certificate_iff (a b : List (List Int))
    (h : a.length = b.length) :
    (∀ x : List Int, x.length = a.length → directRow a x = directRow b x) ↔ signature a = signature b := by
  have hl : (signature a).length = (signature b).length := by simpa [signature] using h
  rw [← full_states_iff (signature a) (signature b) hl]
  constructor
  · intro he x hx
    have hx' : x.length = a.length := by simpa [signature] using hx
    simpa only [row_factor] using he x hx'
  · intro he x hx
    have hx' : x.length = (signature a).length := by simpa [signature] using hx
    simpa only [row_factor] using he x hx'

-- A commuting update diagram gives the same result at every discrete step.
def evolve {S : Type} (f : Nat → S → S) (s : S) : Nat → S
  | 0 => s
  | n+1 => f n (evolve f s n)

theorem exact_trace {Q P : Type} (lift : Q → P)
    (direct : Nat → P → P) (shared : Nat → Q → Q)
    (q : Q) (commutes : ∀ t y, direct t (lift y) = lift (shared t y)) :
    ∀ n, evolve direct (lift q) n = lift (evolve shared q n) := by
  intro n
  induction n with
  | zero => rfl
  | succ n ih =>
    simp only [evolve, ih, commutes]

-- Finite transition in a fixed number of blocks. Each physical row has
-- a class; the quotient row must have that row's complete signature.
def step (row : Nat → List (List Int)) (input : Nat → Int)
    (x : List Int) (n : Nat) : Int := directRow (row n) x + input n

def qstep (sig : Nat → List Int) (input : Nat → Int)
    (x : List Int) (n : Nat) : Int := dot (sig n) x + input n

theorem invariant_one_step
    (row : Nat → List (List Int)) (sig : Nat → List Int) (cls : Nat → Nat)
    (input qinput : Nat → Int) (x : List Int)
    (hrow : ∀ n, signature (row n) = sig (cls n))
    (hin : ∀ n, input n = qinput (cls n)) :
    ∀ n, step row input x n = qstep sig qinput x (cls n) := by
  intro n
  simp [step, qstep, row_factor, hrow n, hin n]

theorem same_class_next
    (row : Nat → List (List Int)) (input : Nat → Int) (x : List Int)
    (i j : Nat) (h : signature (row i) = signature (row j))
    (hin : input i = input j) :
    step row input x i = step row input x j := by
  simp [step, row_factor, h, hin]

-- Same value now does not imply equal coefficients or next response.
example : directRow [[1], [0]] [2,2] = directRow [[0], [1]] [2,2] := by decide
example : directRow [[1], [0]] [2,3] ≠ directRow [[0], [1]] [2,3] := by decide
-- Different internal rows CAN be equivalent on class-constant states.
example : ∀ x, directRow [[1,2],[3]] x = directRow [[3],[1,2]] x := by
  intro x; apply row_certificate; decide
-- Individual forcing breaks an otherwise identical signature.
example : directRow [[1]] [2] + 0 ≠ directRow [[1]] [2] + 1 := by decide

#print axioms block_factor
#print axioms row_factor
#print axioms universal_certificate_iff
#print axioms finite_full_certificate_iff
#print axioms exact_trace
#print axioms invariant_one_step
#print axioms same_class_next
end QuotientClosure
