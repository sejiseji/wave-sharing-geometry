import Std
namespace WSGCorrelatedObservation

/-! Exact finite signed integer algebra. Error source IDs denote the *same*
coordinate/time deviation only when the supplied model certifies that identity.
No floating point, physical wave equation, model-fit claim or runtime guarantee. -/
abbrev Row (α : Type) := List (Int × α)
abbrev Vec (α : Type) := α → Int
abbrev Caps (α : Type) := α → Nat

def dot {α} : Row α → Vec α → Int
  | [],_ => 0
  | (a,i)::rs,x => a*x i + dot rs x

def cap {α} : Row α → Caps α → Nat
  | [],_ => 0
  | (a,i)::rs,c => a.natAbs*c i + cap rs c

theorem dot_append {α} (r s : Row α) (x : Vec α) :
    dot (r++s) x = dot r x + dot s x := by
  induction r with
  | nil => simp [dot]
  | cons a rs ih =>
    rcases a with ⟨k,i⟩
    simp [dot,ih,Int.add_assoc]

theorem dot_bound {α} (r : Row α) (x : Vec α) (c : Caps α)
    (h : ∀ i, (x i).natAbs ≤ c i) : (dot r x).natAbs ≤ cap r c := by
  induction r with
  | nil => simp [dot,cap]
  | cons a rs ih =>
    rcases a with ⟨k,i⟩
    simp only [dot,cap]
    apply Nat.le_trans (Int.natAbs_add_le _ _)
    rw [Int.natAbs_mul]
    exact Nat.add_le_add (Nat.mul_le_mul_left _ (h i)) ih

def scale {α} (k : Int) (r : Row α) : Row α :=
  r.map fun ⟨v,i⟩ => (k*v,i)

theorem dot_scale {α} (k : Int) (r : Row α) (x : Vec α) :
    dot (scale k r) x = k*dot r x := by
  induction r with
  | nil => simp [dot,scale]
  | cons a rs ih =>
    rcases a with ⟨v,i⟩
    simp only [scale,List.map_cons,dot]
    change (k*v)*x i+dot (scale k rs) x = k*(v*x i+dot rs x)
    rw [ih,Int.mul_add,Int.mul_assoc]

/-- Signed pullback (composition of an observation with concrete sparse rows). -/
def compose {α β} : Row α → (α → Row β) → Row β
  | [],_ => []
  | (a,i)::r,f => scale a (f i) ++ compose r f

theorem dot_compose {α β} (r : Row α) (f : α → Row β) (x : Vec β) :
    dot (compose r f) x = dot r (fun i => dot (f i) x) := by
  induction r with
  | nil => rfl
  | cons a rs ih =>
    rcases a with ⟨k,i⟩
    simp [compose,dot,dot_append,dot_scale,ih]

/-- Combine terms only if their error-source identity is exactly the same. -/
def insert {α} [DecidableEq α] (k : Int) (i : α) : Row α → Row α
  | [] => [(k,i)]
  | (a,j)::rs => if i=j then (k+a,j)::rs else (a,j)::insert k i rs

theorem dot_insert {α} [DecidableEq α] (k : Int) (i : α) (r : Row α) (x : Vec α) :
    dot (insert k i r) x = k*x i + dot r x := by
  induction r with
  | nil => simp [insert,dot]
  | cons a rs ih =>
    rcases a with ⟨v,j⟩
    by_cases h : i=j
    · subst j
      simp [insert,dot,Int.add_mul,Int.add_assoc]
    · simp only [insert,if_neg h,dot,ih]
      omega

theorem cap_insert {α} [DecidableEq α] (k : Int) (i : α) (r : Row α) (c : Caps α) :
    cap (insert k i r) c ≤ k.natAbs*c i + cap r c := by
  induction r with
  | nil => simp [insert,cap]
  | cons a rs ih =>
    rcases a with ⟨v,j⟩
    by_cases h : i=j
    · subst j
      simp [insert,cap]
      have hh := Nat.mul_le_mul_right (c i) (Int.natAbs_add_le k v)
      rw [Nat.add_mul] at hh
      omega
    · simp only [insert,if_neg h,cap]
      omega

def normalize {α} [DecidableEq α] : Row α → Row α
  | [] => []
  | (a,i)::r => insert a i (normalize r)

theorem normalize_exact {α} [DecidableEq α] (r : Row α) (x : Vec α) :
    dot (normalize r) x = dot r x := by
  induction r with
  | nil => rfl
  | cons a rs ih =>
    rcases a with ⟨k,i⟩
    simp [normalize,dot_insert,dot,ih]

theorem normalize_cap_not_larger {α} [DecidableEq α] (r : Row α) (c : Caps α) :
    cap (normalize r) c ≤ cap r c := by
  induction r with
  | nil => exact Nat.le_refl _
  | cons a rs ih =>
    rcases a with ⟨k,i⟩
    apply Nat.le_trans (cap_insert k i (normalize rs) c)
    exact Nat.add_le_add_left ih _

structure Step (α β : Type) where
  transition : α → Row α
  injected : α → Row β

/-- Concrete state derived from previous errors and supplied residual source values. -/
def advance {α β} (s : Step α β) (x : Vec α) (u : Vec β) : Vec α :=
  fun i => dot (s.transition i) x + dot (s.injected i) u

/-- Symbolic state derives signed coefficients over primitive source identities. -/
def advanceRows {α β} [DecidableEq β] (s : Step α β) (r : α → Row β) : α → Row β :=
  fun i => normalize (compose (s.transition i) r ++ s.injected i)

theorem advanceRows_sound {α β} [DecidableEq β] (s : Step α β)
    (r : α → Row β) (u : Vec β) :
    (fun i => dot (advanceRows s r i) u) = advance s (fun i => dot (r i) u) u := by
  funext i
  simp [advanceRows,advance,normalize_exact,dot_append,dot_compose]

def trace {α β} : List (Step α β) → Vec α → Vec β → Vec α
  | [],x,_ => x
  | s::ss,x,u => trace ss (advance s x u) u

def traceRows {α β} [DecidableEq β] : List (Step α β) → (α → Row β) → (α → Row β)
  | [],r => r
  | s::ss,r => traceRows ss (advanceRows s r)

theorem traceRows_sound {α β} [DecidableEq β] (ss : List (Step α β))
    (r : α → Row β) (u : Vec β) :
    (fun i => dot (traceRows ss r i) u) = trace ss (fun i => dot (r i) u) u := by
  induction ss generalizing r with
  | nil => rfl
  | cons s ss ih => simp only [trace,traceRows,ih,advanceRows_sound]

/-- A bounded error source tree may satisfy a tighter observation certificate
    after merging identical source IDs. Coefficient pullback uses signed
    rows over the actual prescribed finite transition sequence, not eigenvalues. -/
def observationRow {α β} [DecidableEq β] (o : Row α) (ss : List (Step α β))
    (r : α → Row β) : Row β :=
  normalize (compose o (traceRows ss r))

theorem observationRow_exact {α β} [DecidableEq β] (o : Row α) (ss : List (Step α β))
    (r : α → Row β) (u : Vec β) :
    dot (observationRow o ss r) u = dot o (trace ss (fun i => dot (r i) u) u) := by
  simp [observationRow,normalize_exact,dot_compose,traceRows_sound]

theorem observationRow_cap {α β} [DecidableEq β] (o : Row α) (ss : List (Step α β))
    (r : α → Row β) (u : Vec β) (c : Caps β)
    (h : ∀ i, (u i).natAbs ≤ c i) :
    (dot o (trace ss (fun i => dot (r i) u) u)).natAbs ≤ cap (observationRow o ss r) c := by
  rw [← observationRow_exact o ss r u]
  exact dot_bound _ _ _ h

-- A repeated ID is an identical deviation; two equal-sized independent caps
-- are not an identity proof. The following exact witnesses distinguish them.
theorem repeated_id_cancel :
    cap (normalize [(7,0),(-7,0)]) (fun _ : Nat => 9) = 0 := by decide
theorem independent_ids_no_cancel :
    cap (normalize [(7,0),(-7,1)]) (fun _ : Nat => 9) = 126 := by decide
theorem false_merge_can_erase_real_error :
    dot [(7,0),(-7,1)] (fun i : Nat => if i=0 then 9 else -9) = 126 := by decide

#print axioms dot_compose
#print axioms normalize_exact
#print axioms normalize_cap_not_larger
#print axioms traceRows_sound
#print axioms observationRow_exact
#print axioms observationRow_cap
#print axioms repeated_id_cancel
#print axioms independent_ids_no_cancel
#print axioms false_merge_can_erase_real_error
end WSGCorrelatedObservation
