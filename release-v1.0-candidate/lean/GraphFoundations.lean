import Std

namespace GraphWave

/-- All statements are parametric in V; choose V = Fin n for any finite graph.
    Edges are undirected when symmetry is required. The path length counts
    actual graph edges, not coordinate distances. -/
inductive Walk (E : V → V → Prop) : V → V → Nat → Prop where
  | nil (x : V) : Walk E x x 0
  | cons {x y z : V} {n : Nat} : E x y → Walk E y z n → Walk E x z (n+1)

theorem walk_append {E : V → V → Prop} {x y z : V} {m n : Nat}
    (p : Walk E x y m) (q : Walk E y z n) : Walk E x z (m+n) := by
  induction p with
  | nil => simpa using q
  | cons e p ih =>
    have h := Walk.cons e (ih q)
    simpa [Nat.add_right_comm] using h

theorem walk_reverse {E : V → V → Prop} (sym : ∀ x y, E x y → E y x)
    {x y : V} {n : Nat} (p : Walk E x y n) : Walk E y x n := by
  induction p with
  | nil x => exact .nil x
  | cons e p ih =>
    have revEdge := Walk.cons (sym _ _ e) (Walk.nil _)
    exact walk_append ih revEdge

def Reach (E : V → V → Prop) (b : Nat) (s r : V) : Prop :=
  ∃ n, n ≤ b ∧ Walk E s r n

theorem reach_refl (E : V → V → Prop) (b : Nat) (x : V) :
    Reach E b x x := ⟨0,Nat.zero_le _,Walk.nil _⟩

theorem reach_mono {E : V → V → Prop} {a b : Nat} {s r : V}
    (h : a ≤ b) (p : Reach E a s r) : Reach E b s r := by
  obtain ⟨n,hn,p⟩ := p
  exact ⟨n,Nat.le_trans hn h,p⟩

theorem reach_join {E : V → V → Prop} {a b : Nat} {s m r : V}
    (p : Reach E a s m) (q : Reach E b m r) : Reach E (a+b) s r := by
  obtain ⟨n,hn,p⟩ := p
  obtain ⟨k,hk,q⟩ := q
  exact ⟨n+k, Nat.add_le_add hn hk,walk_append p q⟩

theorem reach_swap {E : V → V → Prop} (sym : ∀ x y, E x y → E y x)
    (b : Nat) (s r : V) : Reach E b s r ↔ Reach E b r s := by
  constructor <;> intro p <;> obtain ⟨n,hn,p⟩ := p <;>
    exact ⟨n,hn,walk_reverse sym p⟩

structure Auto (E : V → V → Prop) where
  f : V → V
  inv : V → V
  left : ∀ x, inv (f x) = x
  right : ∀ x, f (inv x) = x
  edge : ∀ x y, E (f x) (f y) ↔ E x y

theorem Auto.injective {E : V → V → Prop} (a : Auto E) (x y : V) :
    a.f x = a.f y ↔ x=y := by
  constructor
  · intro h
    have h' := congrArg a.inv h
    simpa only [a.left] using h'
  · intro h
    rw [h]

def Auto.inverse {E : V → V → Prop} (a : Auto E) : Auto E where
  f := a.inv
  inv := a.f
  left := a.right
  right := a.left
  edge := by
    intro x y
    have h := a.edge (a.inv x) (a.inv y)
    simpa only [a.right] using h.symm

def Auto.compose {E : V → V → Prop} (a b : Auto E) : Auto E where
  f := fun x => a.f (b.f x)
  inv := fun x => b.inv (a.inv x)
  left := by intro x; simp only [a.left,b.left]
  right := by intro x; simp only [b.right,a.right]
  edge := by intro x y; rw [a.edge,b.edge]

theorem walk_map {E : V → V → Prop} (a : Auto E) {x y : V} {n : Nat}
    (p : Walk E x y n) : Walk E (a.f x) (a.f y) n := by
  induction p with
  | nil x => exact .nil _
  | cons e p ih => exact .cons ((a.edge _ _).2 e) ih

theorem walk_auto_iff {E : V → V → Prop} (a : Auto E) (x y : V) (n : Nat) :
    Walk E (a.f x) (a.f y) n ↔ Walk E x y n := by
  constructor
  · intro h
    have h' := walk_map a.inverse h
    simpa only [Auto.inverse,a.left] using h'
  · exact walk_map a

theorem reach_auto_iff {E : V → V → Prop} (a : Auto E) (b : Nat) (s r : V) :
    Reach E b (a.f s) (a.f r) ↔ Reach E b s r := by
  constructor <;> intro h <;> obtain ⟨n,hn,p⟩ := h
  · exact ⟨n,hn,(walk_auto_iff a s r n).1 p⟩
  · exact ⟨n,hn,(walk_auto_iff a s r n).2 p⟩

/-- A shortest-distance *certificate*. No classical choice of a shortest
    path and no unverified BFS is hidden in this definition. -/
def Shortest (E : V → V → Prop) (s r : V) (n : Nat) : Prop :=
  Walk E s r n ∧ ∀ m, Walk E s r m → n ≤ m

theorem shortest_exists {E : V → V → Prop} {s r : V} {n : Nat}
    (p : Walk E s r n) : ∃ d, Shortest E s r d := by
  classical
  induction n using Nat.strongRecOn with
  | ind n ih =>
    by_cases h : ∃ m, m<n ∧ Walk E s r m
    · obtain ⟨m,hm,w⟩ := h
      exact ih m hm w
    · refine ⟨n,p,?_⟩
      intro m w
      by_cases hm : n≤m
      · exact hm
      · exfalso
        exact h ⟨m,by omega,w⟩

/-- Practical certificate for a shortest path: actual path length n
    (upper bound), plus a 1-Lipschitz oriented label on every edge
    with label(s)=0 and label(r)=n (lower bound). In a finite undirected
    graph these checks are finite and can independently audit a BFS. -/
theorem walk_label_bound {E : V → V → Prop} (label : V → Nat)
    (edgeBound : ∀ x y, E x y → label y ≤ label x + 1)
    {s r : V} {n : Nat} (p : Walk E s r n) :
    label r ≤ label s+n := by
  induction p with
  | nil x => simp
  | cons e p ih =>
    have h := edgeBound _ _ e
    omega

theorem shortest_from_label {E : V → V → Prop} (label : V → Nat)
    (edgeBound : ∀ x y, E x y → label y ≤ label x+1)
    {s r : V} {d : Nat} (ls : label s=0) (lr : label r=d)
    (path : Walk E s r d) : Shortest E s r d := by
  refine ⟨path,?_⟩
  intro k w
  have h := walk_label_bound label edgeBound w
  omega

theorem closed_walk {E : V → V → Prop} (C : V → Prop)
    (closed : ∀ x y, C x → E x y → C y)
    {s r : V} {d : Nat} (w : Walk E s r d) (h : C s) : C r := by
  induction w with
  | nil => exact h
  | cons e w ih => exact ih (closed _ _ h e)

theorem disconnected_from_closed {E : V → V → Prop} (C : V → Prop)
    (closed : ∀ x y, C x → E x y → C y)
    {s r : V} (hs : C s) (hr : ¬ C r) : ∀ d, ¬ Walk E s r d := by
  intro d w
  exact hr (closed_walk C closed w hs)

theorem shortest_unique {E : V → V → Prop} {s r : V} {m n : Nat}
    (a : Shortest E s r m) (b : Shortest E s r n) : m=n :=
  Nat.le_antisymm (a.2 n b.1) (b.2 m a.1)

theorem shortest_auto_iff {E : V → V → Prop} (a : Auto E) (s r : V) (n : Nat) :
    Shortest E (a.f s) (a.f r) n ↔ Shortest E s r n := by
  constructor <;> intro h
  · exact ⟨(walk_auto_iff a s r n).1 h.1,
            fun m p => h.2 m ((walk_auto_iff a s r m).2 p)⟩
  · exact ⟨(walk_auto_iff a s r n).2 h.1,
            fun m p => h.2 m ((walk_auto_iff a s r m).1 p)⟩

theorem shortest_swap_iff {E : V → V → Prop} (sym : ∀ x y, E x y → E y x)
    (s r : V) (n : Nat) : Shortest E s r n ↔ Shortest E r s n := by
  constructor <;> intro h <;> exact ⟨walk_reverse sym h.1,fun m p => h.2 m (walk_reverse sym p)⟩

abbrev Field (V : Type) := V → Int
abbrev Op (V : Type) := Field V → Field V

def sub (u v : Field V) : Field V := fun x => u x - v x
def pull (p : V → V) (u : Field V) : Field V := fun x => u (p x)

/-- Zero input on the radius-b predecessors of v implies zero output at v. -/
def Local (E : V → V → Prop) (b : Nat) (Q : Op V) : Prop :=
  ∀ u v, (∀ w, Reach E b w v → u w=0) → Q u v=0

/-- Composition genuinely adds propagation radius. In particular a
    certified radius-one stencil applied twice is radius two. -/
theorem local_compose {E : V → V → Prop} {a b : Nat} {P Q : Op V}
    (hp : Local E a P) (hq : Local E b Q) :
    Local E (b+a) (fun u => P (Q u)) := by
  intro u v hz
  apply hp (Q u) v
  intro w hw
  apply hq u w
  intro z hz'
  exact hz z (reach_join hz' hw)

def rowRead (u : Field V) : List (V × Int) → Int
  | [] => 0
  | (w,a)::xs => a*u w + rowRead u xs

theorem rowRead_zero (u : Field V) (row : List (V × Int))
    (h : ∀ p, p ∈ row → p.2 ≠ 0 → u p.1=0) : rowRead u row=0 := by
  induction row with
  | nil => rfl
  | cons p ps ih =>
    rcases p with ⟨w,a⟩
    have ht : rowRead u ps=0 := ih (fun p hp => h p (by simp [hp]))
    have hv : a*u w=0 := by
      by_cases ha : a=0
      · simp [ha]
      · rw [h (w,a) (by simp) ha]; simp
    simp [rowRead,hv,ht]

def stencil (rows : V → List (V × Int)) : Op V :=
  fun u v => rowRead u (rows v)

theorem stencil_local {E : V → V → Prop} (b : Nat)
    (rows : V → List (V × Int))
    (h : ∀ v p, p ∈ rows v → p.2 ≠ 0 → Reach E b p.1 v) :
    Local E b (stencil rows) := by
  intro u v hz
  apply rowRead_zero
  intro p hp hn
  exact hz p.1 (h v p hp hn)

def spatialOp (L : Op V) (A B : Field V) : Op V :=
  fun u v => 2*u v + A v * L u v - B v * L (L u) v

theorem spatialOp_local1 {E : V → V → Prop} (L : Op V) (A : Field V)
    (h : Local E 1 L) :
    Local E 1 (spatialOp L A (fun _ => 0)) := by
  intro u v hz
  have a := hz v (reach_refl E 1 v)
  have b := h u v hz
  simp [spatialOp,a,b]

theorem spatialOp_local2 {E : V → V → Prop} (L : Op V) (A B : Field V)
    (h : Local E 1 L) :
    Local E 2 (spatialOp L A B) := by
  intro u v hz
  have a := hz v (reach_refl E 2 v)
  have b := h u v (fun w hw => hz w (reach_mono (by decide : 1≤2) hw))
  have c := local_compose h h u v hz
  simp [spatialOp,a,b,c]

def delta [DecidableEq V] (s : V) : Field V :=
  fun x => if x=s then 1 else 0

/-- u₀ = delta_s (the recorded first output after injection);
    u₁ = Q u₀, uₙ₊₂ = Q uₙ₊₁ − uₙ. -/
def impulse [DecidableEq V] (Q : Op V) (s : V) : Nat → Field V
  | 0 => delta s
  | 1 => Q (delta s)
  | n+2 => sub (Q (impulse Q s (n+1))) (impulse Q s n)

theorem impulse_zero_unreachable [DecidableEq V]
    {E : V → V → Prop} (rho : Nat) (Q : Op V) (hl : Local E rho Q)
    (s r : V) (t : Nat) (hr : ¬ Reach E (rho*t) s r) :
    impulse Q s t r=0 := by
  cases t with
  | zero =>
    have hne : r≠s := by
      intro he; subst r
      apply hr; exact reach_refl E _ s
    simp [impulse,delta,hne]
  | succ t =>
    cases t with
    | zero =>
      simp only [impulse]
      apply hl
      intro w hw
      by_cases he : w=s
      · subst w
        exfalso
        apply hr
        simpa using hw
      · simp [delta,he]
    | succ t =>
      have hprev : ¬ Reach E (rho*t) s r := by
        intro p
        apply hr
        exact reach_mono (Nat.mul_le_mul_left rho (by omega)) p
      have hz : Q (impulse Q s (t+1)) r=0 := by
        apply hl
        intro w hw
        apply impulse_zero_unreachable rho Q hl s w (t+1)
        intro p
        apply hr
        have h := reach_join p hw
        simpa [Nat.mul_succ] using h
      have hp := impulse_zero_unreachable rho Q hl s r t hprev
      simp [impulse,sub,hz,hp]
termination_by t

theorem disconnected_zero [DecidableEq V]
    {E : V → V → Prop} (rho : Nat) (Q : Op V) (hl : Local E rho Q)
    (s r : V) (hn : ∀ d, ¬ Walk E s r d) (t : Nat) :
    impulse Q s t r=0 := by
  apply impulse_zero_unreachable rho Q hl s r t
  intro h
  obtain ⟨n,_,p⟩ := h
  exact hn n p

theorem reach_from_shortest {E : V → V → Prop} {s r : V} {d bound : Nat}
    (h : Shortest E s r d) : Reach E bound s r ↔ d≤bound := by
  constructor
  · intro p
    obtain ⟨n,hn,p⟩ := p
    exact Nat.le_trans (h.2 n p) hn
  · intro hd
    exact ⟨d,hd,h.1⟩

/-- This pins v0.4's ceiling arithmetic for radius 1 and 2, with d as
    a certified shortest graph distance. Horizon truncation is exact. -/
def lower (rho d H : Nat) : Nat :=
  min H (if rho=1 then d else (d+1)/2)

theorem lower_bound_iff {E : V → V → Prop} {s r : V} {d H t rho : Nat}
    (h : Shortest E s r d) (rad : rho=1 ∨ rho=2) (ht : t<H) :
    t < lower rho d H ↔ ¬ Reach E (rho*t) s r := by
  rw [reach_from_shortest h]
  rcases rad with rfl|rfl
  · simp [lower]; omega
  · simp [lower]; omega

/-- An admissible graph automorphism alone is not sufficient. Certify also
    that the *actual* Q commutes with its action (weights, coefficients,
    boundary conditions or normalization can break this). -/
structure Certified (E : V → V → Prop) (Q : Op V) where
  auto : Auto E
  commute : ∀ u, Q (pull auto.f u) = pull auto.f (Q u)

/-- Permuting entries in a weighted row does not change its exact sum.
    This explicit certificate checks the weights, not just graph edges. -/
theorem rowRead_perm (u : Field V) {a b : List (V × Int)}
    (h : List.Perm a b) : rowRead u a = rowRead u b := by
  induction h with
  | nil => rfl
  | cons p h ih =>
    rcases p with ⟨w,k⟩
    simp [rowRead,ih]
  | swap p q xs =>
    rcases p with ⟨w,k⟩
    rcases q with ⟨v,j⟩
    simp only [rowRead]
    omega
  | trans h1 h2 ih1 ih2 => exact ih1.trans ih2

theorem rowRead_pull (p : V → V) (u : Field V) (row : List (V × Int)) :
    rowRead (pull p u) row = rowRead u (row.map fun x => (p x.1,x.2)) := by
  induction row with
  | nil => rfl
  | cons x xs ih =>
    rcases x with ⟨w,k⟩
    simp [rowRead,pull,ih]

def certify_rows {E : V → V → Prop} (a : Auto E) (rows : V → List (V × Int))
    (h : ∀ v, List.Perm ( (rows v).map fun x => (a.f x.1,x.2)) (rows (a.f v))) :
    Certified E (stencil rows) where
  auto := a
  commute := by
    intro u
    funext v
    exact (rowRead_pull a.f u (rows v)).trans (rowRead_perm u (h v))

def certify_spatialOp {E : V → V → Prop} {L : Op V} (a : Certified E L)
    (A B : Field V) (ha : ∀ x, A (a.auto.f x) = A x)
    (hb : ∀ x, B (a.auto.f x) = B x) : Certified E (spatialOp L A B) where
  auto := a.auto
  commute := by
    intro u
    funext v
    have h1 := congrArg (fun f : Field V => f v) (a.commute u)
    have h2 := congrArg (fun f : Field V => f v) (a.commute (L u))
    simp only [pull] at h1 h2
    simp only [spatialOp,pull,ha,hb]
    rw [h1]
    -- The L² commutation is a composition of the same certificate.
    rw [a.commute u]
    exact congrArg (fun z : Int => 2*u (a.auto.f v) + A v * L u (a.auto.f v) - B v * z) h2

theorem delta_pull [DecidableEq V] {E : V → V → Prop} (a : Auto E) (s : V) :
    pull a.f (delta (a.f s)) = delta s := by
  funext x
  simp [pull,delta,a.injective x s]

theorem impulse_pull [DecidableEq V] {E : V → V → Prop} {Q : Op V}
    (a : Certified E Q) (s : V) (t : Nat) :
    pull a.auto.f (impulse Q (a.auto.f s) t) = impulse Q s t := by
  cases t with
  | zero => exact delta_pull a.auto s
  | succ t =>
    cases t with
    | zero =>
      simp only [impulse,←a.commute,delta_pull]
    | succ t =>
      simp only [impulse]
      funext x
      change Q (impulse Q (a.auto.f s) (t+1)) (a.auto.f x) -
        impulse Q (a.auto.f s) t (a.auto.f x) =
        Q (impulse Q s (t+1)) x - impulse Q s t x
      have hq := congrArg (fun u : Field V => u x) (a.commute (impulse Q (a.auto.f s) (t+1)))
      simp only [pull] at hq
      rw [←hq]
      have h1 := impulse_pull a s (t+1)
      rw [h1]
      have h2 := congrArg (fun u : Field V => u x) (impulse_pull a s t)
      simp only [pull] at h2
      rw [h2]
termination_by t

abbrev Pair (V : Type) := V × V

def pairResponse [DecidableEq V] (Q : Op V) (p : Pair V) (t : Nat) : Int :=
  impulse Q p.1 t p.2

theorem response_auto [DecidableEq V] {E : V → V → Prop} {Q : Op V}
    (a : Certified E Q) (p : Pair V) (t : Nat) :
    pairResponse Q (a.auto.f p.1,a.auto.f p.2) t = pairResponse Q p t := by
  exact congrArg (fun f : Field V => f p.2) (impulse_pull a p.1 t)

/-- Reflexive, symmetric, transitive closure of an arbitrary list of
    certified transformations, optionally also swapping (s,r).
    This is an equivalence relation, not a heuristic similarity test. -/
inductive EquivPairs {V : Type} (E : V → V → Prop) (Q : Op V)
    (G : List (Certified E Q)) (useReciprocity : Bool) : Pair V → Pair V → Prop where
  | refl (p : Pair V) : EquivPairs E Q G useReciprocity p p
  | gen (a : Certified E Q) (_ : a ∈ G) (p : Pair V) :
      EquivPairs E Q G useReciprocity p (a.auto.f p.1,a.auto.f p.2)
  | swap (_ : useReciprocity=true) (p : Pair V) :
      EquivPairs E Q G useReciprocity p (p.2,p.1)
  | symm {p q} : EquivPairs E Q G useReciprocity p q → EquivPairs E Q G useReciprocity q p
  | trans {p q r} : EquivPairs E Q G useReciprocity p q → EquivPairs E Q G useReciprocity q r →
      EquivPairs E Q G useReciprocity p r

theorem equiv_reach {E : V → V → Prop} {Q : Op V} {G : List (Certified E Q)} {rec : Bool}
    (sym : ∀ x y, E x y → E y x)
    {p q : Pair V} (h : EquivPairs E Q G rec p q) (b : Nat) :
    Reach E b p.1 p.2 ↔ Reach E b q.1 q.2 := by
  induction h with
  | refl => rfl
  | gen a hm p => exact (reach_auto_iff a.auto b p.1 p.2).symm
  | swap h p => exact reach_swap sym b p.1 p.2
  | symm h ih => exact ih.symm
  | trans h1 h2 ih1 ih2 => exact ih1.trans ih2

theorem equiv_response [DecidableEq V] {E : V → V → Prop} {Q : Op V}
    {G : List (Certified E Q)} {rec : Bool}
    (recCert : rec=true → ∀ p : Pair V, ∀ t,
      pairResponse Q (p.2,p.1) t = pairResponse Q p t)
    {p q : Pair V} (h : EquivPairs E Q G rec p q) (t : Nat) :
    pairResponse Q q t = pairResponse Q p t := by
  induction h with
  | refl => rfl
  | gen a hm p => exact response_auto a p t
  | swap h p => exact recCert h p t
  | symm h ih => exact ih.symm
  | trans h1 h2 ih1 ih2 => exact ih2.trans ih1

/-- An exact finite-horizon zero-prefix certificate, derived from graph
    reachability rather than checking amplitude. Not a claim of earliest
    nonzero response; reaching a vertex permits but does not imply activity. -/
def Cutoff (E : V → V → Prop) (rho H : Nat) (p : Pair V) (a : Nat) : Prop :=
  a≤H ∧ ∀ t, t<H → (t<a ↔ ¬ Reach E (rho*t) p.1 p.2)

theorem cutoff_from_shortest {E : V → V → Prop} {p : Pair V}
    {rho H d : Nat} (h : Shortest E p.1 p.2 d) (rad : rho=1 ∨ rho=2) :
    Cutoff E rho H p (lower rho d H) := by
  refine ⟨Nat.min_le_left _ _, ?_⟩
  intro t ht
  exact lower_bound_iff h rad ht

theorem cutoff_disconnected {E : V → V → Prop} {rho H : Nat} {p : Pair V}
    (hn : ∀ d, ¬ Walk E p.1 p.2 d) : Cutoff E rho H p H := by
  refine ⟨Nat.le_refl _,?_⟩
  intro t ht
  constructor
  · intro h p
    obtain ⟨n,_,w⟩ := p
    exact hn n w
  · intro h
    exact ht

theorem cutoff_exists {E : V → V → Prop} (p : Pair V)
    (rho H : Nat) (rad : rho=1 ∨ rho=2) :
    ∃ a, Cutoff E rho H p a := by
  classical
  by_cases he : ∃ d, Walk E p.1 p.2 d
  · obtain ⟨n,w⟩ := he
    obtain ⟨d,hd⟩ := shortest_exists w
    exact ⟨lower rho d H,cutoff_from_shortest hd rad⟩
  · exact ⟨H,cutoff_disconnected (fun d w => he ⟨d,w⟩)⟩

theorem cutoff_unique {E : V → V → Prop} {rho H : Nat} {p : Pair V} {a b : Nat}
    (ca : Cutoff E rho H p a) (cb : Cutoff E rho H p b) : a=b := by
  apply Nat.le_antisymm
  · by_cases h : a≤b
    · exact h
    · have hb : b<a := by omega
      have hmax := ca.1
      have hH : b<H := by omega
      have hz := (ca.2 b hH).1 hb
      have bad := (cb.2 b hH).2 hz
      omega
  · by_cases h : b≤a
    · exact h
    · have ha : a<b := by omega
      have hmax := cb.1
      have hH : a<H := by omega
      have hz := (cb.2 a hH).1 ha
      have bad := (ca.2 a hH).2 hz
      omega

theorem cutoff_transport {E : V → V → Prop} {Q : Op V} {G : List (Certified E Q)}
    {rec : Bool} {p q : Pair V} (sym : ∀ x y, E x y → E y x)
    (eq : EquivPairs E Q G rec p q) {rho H a : Nat}
    (h : Cutoff E rho H p a) : Cutoff E rho H q a := by
  refine ⟨h.1,?_⟩
  intro t ht
  rw [← equiv_reach sym eq (rho*t)]
  exact h.2 t ht

/-- This bridges the v0.4 conditional support/response assumptions.
    A certified equivalence class of an arbitrary finite graph has the same
    causality prefix; storing the representative suffix is exact. -/
theorem representative_suffix_exact [DecidableEq V]
    {E : V → V → Prop} {Q : Op V} {G : List (Certified E Q)} {rec : Bool}
    (sym : ∀ x y, E x y → E y x)
    (recCert : rec=true → ∀ p : Pair V, ∀ t,
      pairResponse Q (p.2,p.1) t = pairResponse Q p t)
    (rho H : Nat) (hl : Local E rho Q)
    {p q : Pair V} (eq : EquivPairs E Q G rec p q)
    {a : Nat} (cut : Cutoff E rho H q a) (t : Nat) (ht : t<H) :
    (if t<a then 0 else pairResponse Q q t) = pairResponse Q p t := by
  by_cases hz : t<a
  · have noQ := (cut.2 t ht).1 hz
    have noP : ¬ Reach E (rho*t) p.1 p.2 := fun w => noQ ((equiv_reach sym eq _).1 w)
    have h := impulse_zero_unreachable rho Q hl p.1 p.2 t noP
    simp [hz,pairResponse,h]
  · simp only [if_neg hz]
    exact equiv_response recCert eq t

theorem cutoff_orbit_equal {E : V → V → Prop} {Q : Op V}
    {G : List (Certified E Q)} {rec : Bool} {p q : Pair V}
    (sym : ∀ x y, E x y → E y x) (eq : EquivPairs E Q G rec p q)
    {rho H a b : Nat} (ca : Cutoff E rho H p a) (cb : Cutoff E rho H q b) :
    a=b := cutoff_unique (cutoff_transport sym eq ca) cb

theorem shifted_representative_exact [DecidableEq V]
    {E : V → V → Prop} {Q : Op V} {G : List (Certified E Q)} {rec : Bool}
    (sym : ∀ x y, E x y → E y x)
    (recCert : rec=true → ∀ p : Pair V, ∀ t,
      pairResponse Q (p.2,p.1) t = pairResponse Q p t)
    (rho H : Nat) (hl : Local E rho Q)
    {p q : Pair V} (eq : EquivPairs E Q G rec p q)
    {a : Nat} (cut : Cutoff E rho H q a) (delay t : Nat) (ht : t<H) :
    (if t<delay then 0 else if t-delay<a then 0 else pairResponse Q q (t-delay)) =
    (if t<delay then 0 else pairResponse Q p (t-delay)) := by
  by_cases h : t<delay
  · simp [h]
  · simp only [if_neg h]
    exact representative_suffix_exact sym recCert rho H hl eq cut (t-delay) (by omega)

structure Event (V : Type) where
  source : V
  delay : Nat
  gain : Int

def readEvent [DecidableEq V] (Q : Op V) (r : V) (t : Nat) (e : Event V) : Int :=
  if t < e.delay then 0 else e.gain * impulse Q e.source (t-e.delay) r

def sumEvents [DecidableEq V] (Q : Op V) (r : V) (t : Nat) : List (Event V) → Int
  | [] => 0
  | e::es => readEvent Q r t e + sumEvents Q r t es

/-- Whole-output zero does not require solving representatives if every
    permitted event source is unreachable within the current causal radius.
    Nonnegative delay can only reduce the accessible time. -/
theorem zero_events_noReach [DecidableEq V] {E : V → V → Prop}
    (rho : Nat) (Q : Op V) (hl : Local E rho Q) (r : V) (t : Nat)
    (es : List (Event V))
    (h : ∀ e, e ∈ es → ¬ Reach E (rho*t) e.source r) :
    sumEvents Q r t es = 0 := by
  induction es with
  | nil => rfl
  | cons e es ih =>
    have hrest := ih (fun e he => h e (by simp [he]))
    have hfirst : readEvent Q r t e=0 := by
      by_cases hd : t<e.delay
      · simp [readEvent,hd]
      · have notEarlier : ¬ Reach E (rho*(t-e.delay)) e.source r := by
          intro p
          apply h e (by simp)
          exact reach_mono (Nat.mul_le_mul_left rho (Nat.sub_le _ _)) p
        have hz := impulse_zero_unreachable rho Q hl e.source r (t-e.delay) notEarlier
        simp [readEvent,hd,hz]
    simp [sumEvents,hfirst,hrest]

theorem zero_events_disconnected [DecidableEq V] {E : V → V → Prop}
    (rho : Nat) (Q : Op V) (hl : Local E rho Q) (r : V) (t : Nat)
    (es : List (Event V))
    (h : ∀ e, e ∈ es → ∀ d, ¬ Walk E e.source r d) :
    sumEvents Q r t es = 0 := by
  apply zero_events_noReach rho Q hl r t es
  intro e he p
  obtain ⟨n,_,w⟩ := p
  exact h e he n w

end GraphWave

#print axioms GraphWave.walk_auto_iff
#print axioms GraphWave.shortest_auto_iff
#print axioms GraphWave.stencil_local
#print axioms GraphWave.spatialOp_local2
#print axioms GraphWave.impulse_zero_unreachable
#print axioms GraphWave.lower_bound_iff
#print axioms GraphWave.response_auto
#print axioms GraphWave.equiv_response
#print axioms GraphWave.cutoff_unique
#print axioms GraphWave.cutoff_transport
#print axioms GraphWave.representative_suffix_exact

#print axioms GraphWave.cutoff_orbit_equal
#print axioms GraphWave.shifted_representative_exact
#print axioms GraphWave.zero_events_disconnected

#print axioms GraphWave.rowRead_perm
#print axioms GraphWave.certify_rows
#print axioms GraphWave.certify_spatialOp

#print axioms GraphWave.shortest_exists
#print axioms GraphWave.cutoff_exists

#print axioms GraphWave.shortest_from_label
#print axioms GraphWave.disconnected_from_closed
