/- Abstract key/value lookup only. No claims about Rust pointers, memory,
   arithmetic, schedule certificates or complexity. Keys need not be finite;
   any finite key space is a specialization. -/
universe u v
namespace OverlayLookup

abbrev ValueMap (K : Type u) (V : Type v) := K → V
abbrev Patch (K : Type u) (V : Type v) := K → Option V

def applyPatch {K : Type u} {V : Type v}
    (old : ValueMap K V) (p : Patch K V) : ValueMap K V :=
  fun k => (p k).getD (old k)

def delta {K : Type u} {V : Type v} [DecidableEq V]
    (old new : ValueMap K V) : Patch K V :=
  fun k => if new k = old k then none else some (new k)

theorem delta_exact {K : Type u} {V : Type v} [DecidableEq V]
    (old new : ValueMap K V) : applyPatch old (delta old new) = new := by
  funext k
  unfold applyPatch delta
  by_cases h : new k = old k
  · simp [h]
  · simp [h]

-- Explicit zero is a value, unlike None. This is the crucial masking rule.
theorem some_overrides {K : Type u} {V : Type v}
    (old : ValueMap K V) (p : Patch K V) (k : K) (v : V)
    (h : p k = some v) : applyPatch old p k = v := by
  simp [applyPatch,h]

theorem none_inherits {K : Type u} {V : Type v}
    (old : ValueMap K V) (p : Patch K V) (k : K)
    (h : p k = none) : applyPatch old p k = old k := by
  simp [applyPatch,h]

-- Newest-first lookup, matching the abstract overlay contract.
def lookup {K : Type u} {V : Type v}
    (base : ValueMap K V) : List (Patch K V) → ValueMap K V
  | [] => base
  | p :: ps => applyPatch (lookup base ps) p

-- A patch chain is valid if every step applies an exact previous→new patch.
inductive Valid {K : Type u} {V : Type v} (base : ValueMap K V) :
    List (Patch K V) → ValueMap K V → Prop
  | root : Valid base [] base
  | push {ps : List (Patch K V)} {old new : ValueMap K V} {p : Patch K V} :
      Valid base ps old → applyPatch old p = new → Valid base (p :: ps) new

theorem chain_exact {K : Type u} {V : Type v}
    {base : ValueMap K V} {ps : List (Patch K V)} {final : ValueMap K V}
    (h : Valid base ps final) : lookup base ps = final := by
  induction h with
  | root => rfl
  | push _ hp ih => simp only [lookup, ih]; exact hp

-- Exact parent->child delta, including a dirty value reverting to zero.
theorem push_delta {K : Type u} {V : Type v} [DecidableEq V]
    {base old : ValueMap K V} {ps : List (Patch K V)}
    (h : Valid base ps old) (new : ValueMap K V) :
    Valid base (delta old new :: ps) new :=
  Valid.push h (delta_exact old new)

-- Materialization: use the final abstract map as the next base; the empty
-- chain has exactly the same observable value. This proves semantic
-- compaction, not the Rust copy loop or peak memory.
theorem compact_exact {K : Type u} {V : Type v}
    {base : ValueMap K V} {ps : List (Patch K V)} {final : ValueMap K V}
    (h : Valid base ps final) : lookup (lookup base ps) [] = final := by
  simpa only [lookup] using (chain_exact h)

-- A coalesced patch from the original base to the final resulting map is
-- also equivalent, independently of how many ancestor keys were overwritten.
theorem coalesce_exact {K : Type u} {V : Type v} [DecidableEq V]
    (base : ValueMap K V) (ps : List (Patch K V)) :
    lookup base [delta base (lookup base ps)] = lookup base ps := by
  exact delta_exact base (lookup base ps)

#print axioms delta_exact
#print axioms chain_exact
#print axioms compact_exact
#print axioms coalesce_exact
end OverlayLookup
