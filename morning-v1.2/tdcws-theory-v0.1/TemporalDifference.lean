import Std
namespace TemporalDifference
abbrev Field (V : Type) := V → Int
abbrev Op (V : Type) := Field V → Field V
abbrev Rel (V : Type) := V → V → Prop
abbrev SetP (V : Type) := V → Prop

def fadd (a b : Field V) : Field V := fun x => a x+b x
def fsub (a b : Field V) : Field V := fun x => a x-b x
def fzero : Field V := fun _ => 0
def Within (u : Field V) (S : SetP V) : Prop := ∀ x, ¬ S x → u x = 0
def Reach (R : Rel V) (S : SetP V) : SetP V := fun x => ∃ y, S y ∧ R x y
def Respects (Q : Op V) (R : Rel V) : Prop :=
  ∀ u x, (∀ y, R x y → u y = 0) → Q u x = 0

theorem map_within (Q : Op V) (R : Rel V) (u : Field V) (S : SetP V)
    (hq : Respects Q R) (hu : Within u S) : Within (Q u) (Reach R S) := by
  intro x hx
  apply hq u x
  intro y hy
  apply hu y
  intro hs
  exact hx ⟨y, hs, hy⟩

theorem add_within (u v : Field V) (S T : SetP V)
    (hu : Within u S) (hv : Within v T) :
    Within (fadd u v) (fun x => S x ∨ T x) := by
  intro x h
  have hs : ¬ S x := fun hs => h (Or.inl hs)
  have ht : ¬ T x := fun ht => h (Or.inr ht)
  simp [fadd, hu x hs, hv x ht]

def baseline (B : Nat → Op V) (u : Field V) : Nat → Field V
  | 0 => u
  | t+1 => B t (baseline B u t)

def changed (A B : Nat → Op V) (u : Field V) : Nat → Field V
  | 0 => fzero
  | t+1 => fadd (A t (changed A B u t))
                (fsub (A t (baseline B u t)) (B t (baseline B u t)))

def baseReach (RB : Nat → Rel V) (S : SetP V) : Nat → SetP V
  | 0 => S
  | t+1 => Reach (RB t) (baseReach RB S t)

def difference (RA RB RD : Nat → Rel V) (S : SetP V) : Nat → SetP V
  | 0 => fun _ => False
  | t+1 => fun x => Reach (RA t) (difference RA RB RD S t) x ∨
                    Reach (RD t) (baseReach RB S t) x

def Additive (Q : Op V) : Prop := ∀ u v, Q (fadd u v) = fadd (Q u) (Q v)

theorem actual_difference (A B : Nat → Op V) (u : Field V)
    (ha : ∀ t, Additive (A t)) (t : Nat) :
    baseline A u t = fadd (changed A B u t) (baseline B u t) := by
  induction t with
  | zero =>
    funext x
    simp [baseline, changed, fadd, fzero]
  | succ t ih =>
    simp only [baseline, changed]
    rw [ih, ha t]
    funext x
    simp only [fadd, fsub]
    omega

theorem paired_support (A B : Nat → Op V) (RA RB RD : Nat → Rel V)
    (u : Field V) (S : SetP V) (hu : Within u S)
    (ha : ∀ t, Respects (A t) (RA t))
    (hb : ∀ t, Respects (B t) (RB t))
    (hd : ∀ t, Respects (fun v => fsub (A t v) (B t v)) (RD t))
    (t : Nat) : Within (baseline B u t) (baseReach RB S t) ∧
      Within (changed A B u t) (difference RA RB RD S t) := by
  induction t with
  | zero =>
    constructor
    · exact hu
    · intro x _
      rfl
  | succ t ih =>
    constructor
    · exact map_within _ _ _ _ (hb t) ih.1
    · exact add_within _ _ _ _
        (map_within _ _ _ _ (ha t) ih.2)
        (map_within (fun v => fsub (A t v) (B t v)) (RD t) (baseline B u t) (baseReach RB S t) (hd t) ih.1)

theorem reuse_outside_difference (A B : Nat → Op V) (RA RB RD : Nat → Rel V)
    (u : Field V) (S : SetP V) (hu : Within u S)
    (hadd : ∀ t, Additive (A t))
    (ha : ∀ t, Respects (A t) (RA t))
    (hb : ∀ t, Respects (B t) (RB t))
    (hd : ∀ t, Respects (fun v => fsub (A t v) (B t v)) (RD t))
    (t : Nat) (r : V) (hr : ¬ difference RA RB RD S t r) :
    baseline A u t r = baseline B u t r := by
  rw [actual_difference A B u hadd t]
  have h := (paired_support A B RA RB RD u S hu ha hb hd t).2 r hr
  simp [fadd,h]

#print axioms actual_difference
#print axioms paired_support
#print axioms reuse_outside_difference
end TemporalDifference
