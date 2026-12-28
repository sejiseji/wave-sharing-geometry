import GraphFoundations
open GraphWave

namespace Cycle4
abbrev V := Fin 4

def rot (x : V) : V := ⟨(x.val+1)%4,by omega⟩
def unrot (x : V) : V := ⟨(x.val+3)%4,by omega⟩
def refl (x : V) : V := ⟨(4-x.val)%4,by omega⟩

def E (x y : V) : Prop := y=rot x ∨ y=unrot x

instance (x y : V) : Decidable (E x y) := inferInstanceAs (Decidable (y=rot x ∨ y=unrot x))
theorem E_sym : ∀ x y, E x y → E y x := by decide

def rotAuto : Auto E where
  f := rot
  inv := unrot
  left := by decide
  right := by decide
  edge := by decide

def reflAuto : Auto E where
  f := refl
  inv := refl
  left := by decide
  right := by decide
  edge := by decide

/-- Degree-two graph, Q = sum of the two adjacent samples.
    This is exactly 2I+L for this graph with A=1, B=0.
    The example tests operator locality/equivariance, not CFL. -/
def Q : Op V := fun u v => u (rot v) + u (unrot v)

theorem rot_unrot : ∀ x : V, rot (unrot x)=x := by decide
theorem unrot_rot : ∀ x : V, unrot (rot x)=x := by decide
theorem rot_refl : ∀ x : V, rot (refl x)=refl (unrot x) := by decide
theorem unrot_refl : ∀ x : V, unrot (refl x)=refl (rot x) := by decide

def rotCert : Certified E Q where
  auto := rotAuto
  commute := by
    intro u; funext x
    simp [Q,pull,rotAuto,rot_unrot,unrot_rot]

def reflCert : Certified E Q where
  auto := reflAuto
  commute := by
    intro u; funext x
    simp [Q,pull,reflAuto,rot_refl,unrot_refl]
    omega

theorem Q_local : Local E 1 Q := by
  intro u v h
  have p₁ : Reach E 1 (rot v) v := ⟨1,by decide,Walk.cons (E_sym v (rot v) (Or.inl rfl)) (Walk.nil v)⟩
  have p₂ : Reach E 1 (unrot v) v := ⟨1,by decide,Walk.cons (E_sym v (unrot v) (Or.inr rfl)) (Walk.nil v)⟩
  simp [Q,h _ p₁,h _ p₂]

def G : List (Certified E Q) := [rotCert,reflCert]
def p : Pair V := (0,2)
def mid : Pair V := (1,3)
def q : Pair V := (3,1)

theorem orbit_multi : EquivPairs E Q G false p q := by
  have a : EquivPairs E Q G false p mid := by
    exact EquivPairs.gen rotCert (by simp [G]) p
  have b : EquivPairs E Q G false mid q := by
    exact EquivPairs.gen reflCert (by simp [G]) mid
  exact EquivPairs.trans a b

theorem all_time_same : ∀ t, pairResponse Q q t = pairResponse Q p t := by
  intro t
  apply equiv_response _ orbit_multi t
  intro h
  contradiction

theorem shortest_02 : Shortest E (0:V) (2:V) 2 := by
  refine ⟨Walk.cons (show E (0:V) (1:V) by decide)
            (Walk.cons (show E (1:V) (2:V) by decide) (Walk.nil (2:V))),?_⟩
  intro m pm
  by_cases hm : 2≤m
  · exact hm
  · have small : m=0 ∨ m=1 := by omega
    rcases small with rfl|rfl
    · cases pm
    · cases pm with
      | cons e w =>
        cases w
        have noedge : ¬ E (0:V) (2:V) := by decide
        exact False.elim (noedge e)

def labels (x : V) : Nat := min x.val (4-x.val)
theorem labels_edge : ∀ x y, E x y → labels y ≤ labels x+1 := by decide
theorem shortest_02_independent_certificate : Shortest E (0:V) (2:V) 2 :=
  shortest_from_label labels labels_edge (by decide) (by decide)
    (Walk.cons (show E (0:V) (1:V) by decide)
      (Walk.cons (show E (1:V) (2:V) by decide) (Walk.nil (2:V))))

theorem cutoff_p : Cutoff E 1 8 p 2 := by
  exact cutoff_from_shortest (E:=E) (p:=p) (rho:=1) (H:=8) (d:=2) shortest_02 (Or.inl rfl)

theorem cutoff_q : Cutoff E 1 8 q 2 :=
  cutoff_transport E_sym orbit_multi cutoff_p

theorem example_exact (t : Nat) (ht : t<8) :
    (if t<2 then 0 else pairResponse Q q t) = pairResponse Q p t := by
  apply representative_suffix_exact E_sym _ 1 8 Q_local orbit_multi cutoff_q t ht
  intro h
  contradiction

-- Negative example: graph automorphism alone is inadequate because the
-- local coefficient now distinguishes vertex 0.
def Qbad : Op V := fun u v => (if v=0 then 2 else 1)*Q u v

example : Qbad (pull rot (delta (0:V))) 0 ≠ pull rot (Qbad (delta (0:V))) 0 := by decide

-- The same unequal coefficient can also break reciprocity.
example : pairResponse Qbad ((0:V),(1:V)) 1 ≠
    pairResponse Qbad ((1:V),(0:V)) 1 := by decide

-- The example's two first samples are provably zero, at the cutoff the
-- response is nonzero; thus t<a (not t<=a) is the correct safe deletion.
example : pairResponse Q p 0=0 ∧ pairResponse Q p 1=0 ∧ pairResponse Q p 2=2 := by decide

#print axioms all_time_same
#print axioms example_exact
end Cycle4
