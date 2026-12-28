import Std

namespace TVCausalSupport
abbrev Field (V : Type) := V → Int
abbrev SetV (V : Type) := V → Prop
abbrev State (V : Type) := Field V × Field V
abbrev MaskState (V : Type) := SetV V × SetV V
abbrev Op (V : Type) := Field V → Field V
abbrev Edge (V : Type) := V → V → Prop

def Supported (u : Field V) (s : SetV V) : Prop := ∀ x, ¬ s x → u x=0

/-- Directed dependency convention E x y means output row x can depend on
    input y. Symmetry is unnecessary for this support proof. β=0 weighted
    undirected edges are the intended application. Include the diagonal. -/
def Local (E : Edge V) (Q : Op V) : Prop :=
  ∀ u x, (∀ y, y=x ∨ E x y → u y=0) → Q u x=0

def widen (E : Edge V) (s : SetV V) (x : V) : Prop :=
  s x ∨ ∃ y, E x y ∧ s y

def nextMask (E : Edge V) (s : MaskState V) (f : SetV V) : MaskState V :=
  (fun x => widen E s.1 x ∨ s.2 x ∨ f x, s.1)

def advance (Q : Op V) (s : State V) (f : Field V) : State V :=
  (fun x => Q s.1 x - s.2 x + f x, s.1)

theorem next_supported (E : Edge V) (Q : Op V) (hQ : Local E Q)
    (s : State V) (m : MaskState V) (f : Field V) (sf : SetV V)
    (hcur : Supported s.1 m.1) (hprev : Supported s.2 m.2)
    (hf : Supported f sf) :
    Supported (advance Q s f).1 (nextMask E m sf).1 := by
  intro x hx
  have hcur' : ¬ m.1 x := fun h => hx (Or.inl (Or.inl h))
  have hprev' : ¬ m.2 x := fun h => hx (Or.inr (Or.inl h))
  have hf' : ¬ sf x := fun h => hx (Or.inr (Or.inr h))
  have hrow : ∀ y, y=x ∨ E x y → s.1 y=0 := by
    intro y hy
    cases hy with
    | inl h => rw [h]; exact hcur x hcur'
    | inr h => exact hcur y (fun hm => hx (Or.inl (Or.inr ⟨y,h,hm⟩)))
  simp [advance,hQ s.1 x hrow,hprev x hprev',hf x hf']

def solution (Q : Nat → Op V) (f : Nat → Field V) : Nat → State V
  | 0 => (f 0, fun _ => 0)
  | t+1 => advance (Q t) (solution Q f t) (f (t+1))

def mask (E : Nat → Edge V) (sf : Nat → SetV V) : Nat → MaskState V
  | 0 => (sf 0, fun _ => False)
  | t+1 => nextMask (E t) (mask E sf t) (sf (t+1))

/-- Superset of potentially nonzero fields in a strictly time-indexed
    dependency graph. Does not assert actual nonzero arrival. -/
theorem dynamic_support (Q : Nat → Op V) (E : Nat → Edge V)
    (f : Nat → Field V) (sf : Nat → SetV V)
    (hQ : ∀ t, Local (E t) (Q t)) (hf : ∀ t, Supported (f t) (sf t))
    (t : Nat) : Supported (solution Q f t).1 (mask E sf t).1 ∧
                 Supported (solution Q f t).2 (mask E sf t).2 := by
  induction t with
  | zero => exact ⟨hf 0,fun _ _ => rfl⟩
  | succ t ih =>
    exact ⟨next_supported (E t) (Q t) (hQ t) _ _ _ _ ih.1 ih.2 (hf (t+1)),ih.1⟩

theorem zero_outside (Q : Nat → Op V) (E : Nat → Edge V)
    (f : Nat → Field V) (sf : Nat → SetV V)
    (hQ : ∀ t, Local (E t) (Q t)) (hf : ∀ t, Supported (f t) (sf t))
    (t : Nat) (x : V) (h : ¬ (mask E sf t).1 x) :
    (solution Q f t).1 x=0 :=
  (dynamic_support Q E f sf hQ hf t).1 x h

/-- Row finite sum. All nonzero entries must use a permitted dependency. -/
def rowRead (u : Field V) : List (V × Int) → Int
  | [] => 0
  | (y,w)::rest => w*u y + rowRead u rest

theorem row_zero (E : Edge V) (x : V) (u : Field V) (row : List (V × Int))
    (hr : ∀ p, p ∈ row → p.1=x ∨ E x p.1 ∨ p.2=0)
    (hu : ∀ y, y=x ∨ E x y → u y=0) : rowRead u row=0 := by
  induction row with
  | nil => rfl
  | cons p rest ih =>
    obtain ⟨y,w⟩ := p
    have ht := hr (y,w) (by simp)
    have htail := ih (fun p hp => hr p (by simp [hp]))
    rcases ht with h | h | h
    · simp [rowRead,hu y (Or.inl h),htail]
    · simp [rowRead,hu y (Or.inr h),htail]
    · change w=0 at h; simp [rowRead,h,htail]

def stencil (rows : V → List (V × Int)) : Op V := fun u x => rowRead u (rows x)

theorem stencil_local (E : Edge V) (rows : V → List (V × Int))
    (hr : ∀ x p, p ∈ rows x → p.1=x ∨ E x p.1 ∨ p.2=0) :
    Local E (stencil rows) := by
  intro u x h
  exact row_zero E x u (rows x) (hr x) h

/-- Enlarging every permitted temporal edge/source set can only enlarge
    this conservative structural support; useful for uncertain schedules. -/
def Subset (a b : SetV V) : Prop := ∀ x, a x → b x

theorem next_mono (E F : Edge V) (a b : MaskState V) (g h : SetV V)
    (he : ∀ x y, E x y → F x y) (hcur : Subset a.1 b.1)
    (hprev : Subset a.2 b.2) (hf : Subset g h) :
    Subset (nextMask E a g).1 (nextMask F b h).1 := by
  intro x hx
  rcases hx with (hx | ⟨y,hey,hy⟩) | hx | hx
  · exact Or.inl (Or.inl (hcur x hx))
  · exact Or.inl (Or.inr ⟨y,he x y hey,hcur y hy⟩)
  · exact Or.inr (Or.inl (hprev x hx))
  · exact Or.inr (Or.inr (hf x hx))

theorem temporal_mono (E F : Nat → Edge V) (g h : Nat → SetV V)
    (he : ∀ t x y, E t x y → F t x y) (hf : ∀ t, Subset (g t) (h t))
    (t : Nat) : Subset (mask E g t).1 (mask F h t).1 ∧
                 Subset (mask E g t).2 (mask F h t).2 := by
  induction t with
  | zero => exact ⟨hf 0,fun _ h => h⟩
  | succ t ih => exact ⟨next_mono (E t) (F t) _ _ _ _ (he t) ih.1 ih.2 (hf (t+1)),ih.1⟩

/-- Current support is monotonically accumulated because the structural
    bound explicitly permits waiting (whether or not actual field cancels). -/
theorem support_wait (E : Nat → Edge V) (sf : Nat → SetV V) (t : Nat) :
    Subset (mask E sf t).1 (mask E sf (t+1)).1 :=
  fun _ hx => Or.inl (Or.inl hx)

#print axioms zero_outside
#print axioms temporal_mono

end TVCausalSupport
