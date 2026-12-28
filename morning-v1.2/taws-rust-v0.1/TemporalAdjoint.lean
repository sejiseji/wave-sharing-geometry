import Std

/- Exact ordered adjoint composition, with local pairing law supplied.
   No assumptions of commutativity, reciprocity, or time-translation. -/
namespace TAWS
variable {V W Z : Type}

def forward : List ((V → V) × (W → W)) → V → V
  | [], x => x
  | (f, _) :: rest, x => forward rest (f x)

def backward : List ((V → V) × (W → W)) → W → W
  | [], y => y
  | (_, a) :: rest, y => a (backward rest y)

theorem orderedAdjoint (pair : V → W → Z)
    (steps : List ((V → V) × (W → W)))
    (law : ∀ p ∈ steps, ∀ x y, pair (p.1 x) y = pair x (p.2 y))
    (x : V) (y : W) :
    pair (forward steps x) y = pair x (backward steps y) := by
  induction steps generalizing x y with
  | nil => rfl
  | cons p rest ih =>
    simp only [forward, backward]
    rw [ih (fun q h => law q (List.mem_cons_of_mem p h)) (p.1 x) y]
    exact law p (List.mem_cons_self) x (backward rest y)

#print axioms orderedAdjoint
end TAWS
