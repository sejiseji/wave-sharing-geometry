import Std
namespace RetentionDP
/-- Minimum over a finite set of prefix costs. None is no admissible prefix. -/
def best : List Nat → Option Nat
  | [] => none
  | x::xs => match best xs with
    | none => some x
    | some y => some (min x y)

theorem best_none_iff (xs : List Nat) : best xs = none ↔ xs = [] := by
  cases xs with
  | nil => simp [best]
  | cons x xs =>
    unfold best
    cases h : best xs <;> simp

theorem best_is_member (xs : List Nat) (m : Nat) (h : best xs = some m) : m ∈ xs := by
  induction xs generalizing m with
  | nil => simp [best] at h
  | cons x xs ih =>
    unfold best at h
    cases htail : best xs with
    | none =>
      rw [htail] at h
      simp at h
      subst m
      simp
    | some y =>
      rw [htail] at h
      simp at h
      subst m
      by_cases hxy : x ≤ y
      · simp [Nat.min_eq_left hxy]
      · have hyx : y ≤ x := by omega
        simp [Nat.min_eq_right hyx, ih y htail]

theorem best_le_every (xs : List Nat) (m x : Nat) (h : best xs = some m) (hx : x ∈ xs) : m ≤ x := by
  induction xs generalizing m with
  | nil => simp at hx
  | cons y ys ih =>
    unfold best at h
    cases ht : best ys with
    | none =>
      rw [ht] at h
      simp at h
      subst m
      have hy : ys = [] := (best_none_iff ys).mp ht
      subst ys
      simp at hx
      subst x
      exact Nat.le_refl _
    | some z =>
      rw [ht] at h
      simp at h
      subst m
      simp at hx
      cases hx with
      | inl eq => subst x; exact Nat.min_le_left _ _
      | inr mem =>
        exact Nat.le_trans (Nat.min_le_right _ _) (ih z ht mem)

private theorem min_add (x y c : Nat) : min (x+c) (y+c) = min x y + c := by
  by_cases h : x ≤ y
  · rw [Nat.min_eq_left h, Nat.min_eq_left (Nat.add_le_add_right h c)]
  · have hy : y ≤ x := by omega
    rw [Nat.min_eq_right hy, Nat.min_eq_right (Nat.add_le_add_right hy c)]

/-- At one *complete* information-state vertex, every valid prefix has the
same set of allowed future suffixes. Extending by any fixed suffix cost
therefore preserves the minimum prefix; the empty case stays empty. -/
theorem best_extend (xs : List Nat) (suffix : Nat) :
    best (xs.map (fun x => x+suffix)) = (best xs).map (fun x => x+suffix) := by
  induction xs with
  | nil => rfl
  | cons x xs ih =>
    simp only [List.map_cons, best, ih]
    cases ht : best xs <;> simp [ht,min_add]

theorem prefix_pruning_sound (prefixA prefixB suffix : Nat) (cheaper : prefixA ≤ prefixB) :
    prefixA + suffix ≤ prefixB + suffix := Nat.add_le_add_right cheaper suffix

example : best [15,22,76] = some 15 := by decide
example : best ([] : List Nat) = none := by decide

#print axioms best_is_member
#print axioms best_le_every
#print axioms best_extend
#print axioms prefix_pruning_sound
end RetentionDP
