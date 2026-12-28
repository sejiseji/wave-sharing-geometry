import Std

namespace LinearBasisSharing

abbrev Trace := Nat → Int
def zeroBefore (a : Nat) (k : Trace) : Prop := ∀ t, t<a → k t=0
def shift (d : Nat) (k : Trace) (t : Nat) : Int := if t<d then 0 else k (t-d)
def scale (g : Int) (k : Trace) (t : Nat) : Int := g*k t

/-- Each term identifies its own basis trace; the caller may share its
    finite payload among several decoded traces. No equality of distinct
    supports is inferred from shared membership in a basis. -/
abbrev Term := Int × Trace
def combination (terms : List Term) (t : Nat) : Int :=
  match terms with
  | [] => 0
  | (c,k)::rest => c*k t + combination rest t

def certified (H : Nat) (k : Trace) (terms : List Term) : Prop :=
  ∀ t, t<H → combination terms t=k t

/-- Conservative common lower bound of participating terms. Terms with
    zero coefficients may be ignored. -/
theorem combination_support (terms : List Term) (a : Nat)
    (h : ∀ p, p ∈ terms → p.1=0 ∨ zeroBefore a p.2) :
    zeroBefore a (combination terms) := by
  induction terms with
  | nil => intro _ _; rfl
  | cons p rest ih =>
    obtain ⟨c,k⟩ := p
    intro t ht
    have hz := ih (fun p hp => h p (by simp [hp])) t ht
    have hp := h (c,k) (by simp)
    rcases hp with hc | hk
    · change c=0 at hc
      simp [combination,hc,hz]
    · change zeroBefore a k at hk; simp [combination,hk t ht,hz]

theorem certified_support (H a : Nat) (k : Trace) (terms : List Term)
    (cert : certified H k terms) (h : ∀ p, p ∈ terms → p.1=0 ∨ zeroBefore a p.2)
    (t : Nat) (ht : t<H) (ha : t<a) : k t=0 := by
  rw [← cert t ht]
  exact combination_support terms a h t ha

/-- If a reconstructed trace has a stronger independently certified
    cutoff, masking it is exact. The cutoff need not hold for each basis. -/
theorem independently_masked (H a : Nat) (k : Trace) (terms : List Term)
    (cert : certified H k terms) (h : ∀ t, t<H → t<a → k t=0)
    (t : Nat) (ht : t<H) :
    (if t<a then 0 else combination terms t)=k t := by
  by_cases ha : t<a
  · simp [ha,h t ht ha]
  · simp [ha,cert t ht]

theorem shifted_combination (d : Nat) (terms : List Term) (t : Nat) :
    shift d (combination terms) t =
    combination (terms.map fun p => (p.1,shift d p.2)) t := by
  induction terms with
  | nil => by_cases h : t<d <;> simp [shift,combination,h]
  | cons p rest ih =>
    obtain ⟨c,k⟩ := p
    by_cases h : t<d
    · simp [shift,combination,h,← ih]
    · simp [shift,combination,h,← ih]

theorem scaled_combination (g : Int) (terms : List Term) (t : Nat) :
    scale g (combination terms) t =
    combination (terms.map fun p => (g*p.1,p.2)) t := by
  induction terms with
  | nil => simp [scale,combination]
  | cons p rest ih =>
    obtain ⟨c,k⟩ := p
    simp only [scale,combination,List.map_cons]
    rw [Int.mul_add,Int.mul_assoc]
    exact congrArg (fun x => _+x) ih

theorem shift_certified (H d : Nat) (k : Trace) (terms : List Term)
    (cert : certified H k terms) (t : Nat) (ht : t<H) :
    shift d (combination terms) t=shift d k t := by
  by_cases hd : t<d
  · simp [shift,hd]
  · simp [shift,hd,cert (t-d) (by omega)]

theorem scale_certified (H : Nat) (g : Int) (k : Trace) (terms : List Term)
    (cert : certified H k terms) (t : Nat) (ht : t<H) :
    scale g (combination terms) t=scale g k t := by
  simp [scale,cert t ht]

structure Event where
  original : Trace
  terms : List Term
  delay : Nat
  gain : Int

def direct (es : List Event) (t : Nat) : Int :=
  match es with
  | [] => 0
  | e::rest => e.gain*shift e.delay e.original t + direct rest t

def decoded (es : List Event) (t : Nat) : Int :=
  match es with
  | [] => 0
  | e::rest => e.gain*shift e.delay (combination e.terms) t + decoded rest t

theorem finite_events_exact (H : Nat) (es : List Event) (t : Nat) (ht : t<H)
    (h : ∀ e, e ∈ es → certified H e.original e.terms) :
    decoded es t=direct es t := by
  induction es with
  | nil => rfl
  | cons e rest ih =>
    have he := shift_certified H e.delay e.original e.terms (h e (by simp)) t ht
    simp [decoded,direct,he,ih (fun p hp => h p (by simp [hp]))]

/-- H is part of certificate scope; shortening is safe, extending is not
    proved by a finite-prefix relation. -/
theorem truncate_certificate (H h : Nat) (k : Trace) (terms : List Term)
    (hle : h≤H) (cert : certified H k terms) :
    certified h k terms := fun t ht => cert t (by omega)

def query (H : Nat) (terms : List Term) (t : Nat) : Option Int :=
  if t<H then some (combination terms t) else none

theorem query_exact (H : Nat) (k : Trace) (terms : List Term)
    (cert : certified H k terms) (t : Nat) (ht : t<H) :
    query H terms t=some (k t) := by simp [query,ht,cert t ht]

theorem query_outside (H t : Nat) (terms : List Term) (ht : H≤t) :
    query H terms t=none := by simp [query,show ¬ t<H by omega]

/-- Example: two nonzero initial samples may cancel; the reconstructed
    trace starts later although neither basis trace does. -/
def k1 : Trace := fun t => if t=0 then 1 else 2
def k2 : Trace := fun t => if t=0 then 1 else 0

example : combination [(1,k1),(-1,k2)] 0=0 := by decide
example : combination [(1,k1),(-1,k2)] 1=2 := by decide
example : k1 0≠0 ∧ k2 0≠0 := by decide

/-- Finite certificate says nothing about later samples. -/
def late : Trace := fun t => if t<2 then 0 else 1
example : certified 2 late [] := by
  intro t ht
  simp [late,combination,ht]
example : combination [] 2≠late 2 := by decide

#print axioms finite_events_exact
#print axioms certified_support
#print axioms independently_masked
end LinearBasisSharing
