import GraphFoundations

namespace WaveSharingRelease

open GraphWave

/-- A generated relation is an equivalence relation even if its certified
    generators are non-commuting. This is a relation theorem, not an orbit
    enumeration algorithm or a claim of completeness of the generator list. -/
theorem generated_equivalence {E : V → V → Prop} {Q : Op V}
    (G : List (Certified E Q)) (rec : Bool) :
    Equivalence (EquivPairs E Q G rec) where
  refl := EquivPairs.refl
  symm := EquivPairs.symm
  trans := EquivPairs.trans

/-- Keep model, horizon, arithmetic (Int here), and the accepted
    transformations fixed throughout the formal reconstruction. Finite V
    is the intended executable setting, e.g. Fin N, but these conditional
    algebraic theorems work for arbitrary V. -/
structure Contract (V : Type) [DecidableEq V] where
  E : V → V → Prop
  symmetric : ∀ u v, E u v → E v u
  Q : Op V
  radius : Nat
  radiusPositive : 0 < radius
  localQ : Local E radius Q
  horizon : Nat
  horizonPositive : 0 < horizon
  generators : List (Certified E Q)
  reciprocal : Bool
  reciprocalProof : reciprocal=true → ∀ p : Pair V, ∀ t,
    pairResponse Q (p.2,p.1) t = pairResponse Q p t

def sameClass [DecidableEq V] (c : Contract V) : Pair V → Pair V → Prop :=
  EquivPairs c.E c.Q c.generators c.reciprocal

theorem contract_equivalence [DecidableEq V] (c : Contract V) :
    Equivalence (sameClass c) :=
  generated_equivalence c.generators c.reciprocal

/-- A representative is in the same certified equivalence class.
    It may be outside the original query pairs (e.g. reciprocal excitation),
    but only where the separately certified model allows it. The second
    condition is only required when claiming a single representative per
    queried class; numerical reconstruction follows the first condition. -/
structure Plan (V : Type) [DecidableEq V] (c : Contract V) where
  allowed : List (Pair V)
  representative : Pair V → Pair V
  same : ∀ p, p ∈ allowed → sameClass c p (representative p)
  canonical : ∀ p q, p ∈ allowed → q ∈ allowed → sameClass c p q →
    representative p=representative q
  bound : Pair V → Nat
  validOriginal : ∀ p, p ∈ allowed → Cutoff c.E c.radius c.horizon p (bound p)
  validRepresentative : ∀ p, p ∈ allowed →
    Cutoff c.E c.radius c.horizon (representative p) (bound (representative p))

theorem representative_bounds_equal [DecidableEq V] (c : Contract V)
    (p : Plan V c) (q : Pair V) (hq : q ∈ p.allowed) :
    p.bound q=p.bound (p.representative q) :=
  cutoff_orbit_equal c.symmetric (p.same q hq)
    (p.validOriginal q hq) (p.validRepresentative q hq)

/-- A permitted representative cannot accidentally join two non-equivalent
    source/receiver pairs. Any successful equality of representatives gives
    a path through their certified common class. -/
theorem representative_equal_only_if_same [DecidableEq V] (c : Contract V)
    (p : Plan V c) (q r : Pair V) (hq : q ∈ p.allowed) (hr : r ∈ p.allowed)
    (he : p.representative q=p.representative r) : sameClass c q r := by
  have h1 := p.same q hq
  have h2 := p.same r hr
  rw [← he] at h2
  exact EquivPairs.trans h1 (EquivPairs.symm h2)

/-- This data really is the finite stored suffix, not merely an idealized
    masking function that could still consult a discarded coefficient. -/
def storedSuffix (H a : Nat) (f : Nat → Int) : List Int :=
  List.ofFn (fun i : Fin (H-a) => f (a+i.val))

theorem storedSuffix_length (H a : Nat) (f : Nat → Int) :
    (storedSuffix H a f).length=H-a := by simp [storedSuffix]

/-- A missing sample outside the time horizon is not equivalent to zero. -/
def readStored (H a : Nat) (data : List Int) (t : Nat) : Option Int :=
  if t<H then (if t<a then some 0 else data[t-a]?) else none

theorem readStored_outside (H a t : Nat) (data : List Int)
    (ht : H≤t) : readStored H a data t = none := by
  have hn : ¬ t<H := by omega
  simp [readStored,hn]

theorem readStored_suffix (H a t : Nat) (f : Nat → Int) (ht : t<H) :
    readStored H a (storedSuffix H a f) t =
      some (if t<a then 0 else f t) := by
  by_cases ha : t<a
  · simp [readStored,ht,ha]
  · have hi : t-a < H-a := by omega
    have he : a+(t-a)=t := by omega
    simp [readStored,storedSuffix,ht,ha,List.getElem?_ofFn,hi,he]

def encodeRepresentative [DecidableEq V] (c : Contract V) (p : Plan V c)
    (q : Pair V) : List Int :=
  storedSuffix c.horizon (p.bound (p.representative q))
    (pairResponse c.Q (p.representative q))

def decode [DecidableEq V] (c : Contract V) (p : Plan V c)
    (q : Pair V) (t : Nat) : Option Int :=
  if q ∈ p.allowed then
    readStored c.horizon (p.bound (p.representative q))
      (encodeRepresentative c p q) t
  else none

theorem decode_unallowed [DecidableEq V] (c : Contract V) (p : Plan V c)
    (q : Pair V) (t : Nat) (hq : q ∉ p.allowed) :
    decode c p q t=none := by simp [decode,hq]

theorem decode_exact [DecidableEq V] (c : Contract V) (p : Plan V c)
    (q : Pair V) (hq : q ∈ p.allowed) (t : Nat) (ht : t<c.horizon) :
    decode c p q t=some (pairResponse c.Q q t) := by
  simp only [decode,if_pos hq,encodeRepresentative]
  rw [readStored_suffix _ _ _ _ ht]
  have he := representative_suffix_exact c.symmetric c.reciprocalProof
    c.radius c.horizon c.localQ (p.same q hq)
    (p.validRepresentative q hq) t ht
  rw [he]

/-- Identity of the generated orbit is retained for each independent
    event. Multiple events never have their gains merged as a requirement. -/
def decodeEvent [DecidableEq V] (c : Contract V) (p : Plan V c)
    (r : V) (ev : Event V) (t : Nat) : Option Int :=
  if (ev.source,r) ∈ p.allowed ∧ t<c.horizon then
    if t<ev.delay then some 0
    else (decode c p (ev.source,r) (t-ev.delay)).map (ev.gain * ·)
  else none

theorem decodeEvent_exact [DecidableEq V] (c : Contract V) (p : Plan V c)
    (r : V) (ev : Event V) (mem : (ev.source,r) ∈ p.allowed)
    (t : Nat) (ht : t<c.horizon) :
    decodeEvent c p r ev t = some (GraphWave.readEvent c.Q r t ev) := by
  by_cases hd : t<ev.delay
  · simp [decodeEvent,GraphWave.readEvent,ht,hd,mem]
  · have ht' : t-ev.delay<c.horizon := by omega
    have he := decode_exact c p (ev.source,r) mem (t-ev.delay) ht'
    simp [decodeEvent,GraphWave.readEvent,ht,hd,mem,he,pairResponse]

def sumDecoded [DecidableEq V] (c : Contract V) (p : Plan V c)
    (r : V) (t : Nat) : List (Event V) → Option Int
  | [] => some 0
  | e::es => do
    let x ← decodeEvent c p r e t
    let y ← sumDecoded c p r t es
    pure (x+y)

theorem sumDecoded_exact [DecidableEq V] (c : Contract V) (p : Plan V c)
    (r : V) (t : Nat) (ht : t<c.horizon) (es : List (Event V))
    (mem : ∀ e, e ∈ es → (e.source,r) ∈ p.allowed) :
    sumDecoded c p r t es = some (sumEvents c.Q r t es) := by
  induction es with
  | nil => rfl
  | cons e es ih =>
    have h1 := decodeEvent_exact c p r e (mem e (by simp)) t ht
    have h2 := ih (fun e he => mem e (by simp [he]))
    simp [sumDecoded,sumEvents,h1,h2]

/-- Public contract wrapper: even an empty event list is not a legal
    query outside the declared horizon. This distinguishes zero from
    absence rather than silently extending a cache. -/
def decodeObservation [DecidableEq V] (c : Contract V) (p : Plan V c)
    (r : V) (t : Nat) (es : List (Event V)) : Option Int :=
  if t<c.horizon then sumDecoded c p r t es else none

theorem decodeObservation_outside [DecidableEq V] (c : Contract V) (p : Plan V c)
    (r : V) (t : Nat) (es : List (Event V)) (ht : c.horizon≤t) :
    decodeObservation c p r t es=none := by
  simp [decodeObservation,show ¬ t<c.horizon by omega]

theorem decodeObservation_exact [DecidableEq V] (c : Contract V) (p : Plan V c)
    (r : V) (t : Nat) (ht : t<c.horizon) (es : List (Event V))
    (mem : ∀ e, e ∈ es → (e.source,r) ∈ p.allowed) :
    decodeObservation c p r t es = some (sumEvents c.Q r t es) := by
  simp only [decodeObservation,if_pos ht]
  exact sumDecoded_exact c p r t ht es mem

/-- Ideal amount of stored coefficient samples, not RAM, index bytes,
    memory access frequency, allocator layout, or a time measurement.
    A representative with cutoff a>=H has no stored samples. -/
def sampleCount (H : Nat) : List Nat → Nat
  | [] => 0
  | a::xs => (H-a) + sampleCount H xs

theorem sampleCount_append (H : Nat) (xs ys : List Nat) :
    sampleCount H (xs++ys)=sampleCount H xs+sampleCount H ys := by
  induction xs with
  | nil => simp [sampleCount]
  | cons a xs ih => simp [sampleCount,ih,Nat.add_assoc]

theorem sampleCount_replicate (H a n : Nat) :
    sampleCount H (List.replicate n a)=n*(H-a) := by
  induction n with
  | zero => simp [sampleCount]
  | succ n ih =>
    simp only [List.replicate_succ,sampleCount,ih,Nat.succ_mul]
    omega

/-- Same model, horizon, and cutoff per original class. Each pair
    (a,k) replaces the class with k+1 distinct stored copies, all with
    the same cutoff. Different classes are not accidentally coalesced. -/
def refineCutoffs (blocks : List (Nat × Nat)) : List Nat :=
  blocks.flatMap (fun (a,k) => List.replicate (k+1) a)

theorem split_does_not_reduce_coefficients (H : Nat) (blocks : List (Nat × Nat)) :
    sampleCount H (blocks.map Prod.fst) ≤ sampleCount H (refineCutoffs blocks) := by
  induction blocks with
  | nil => simp [sampleCount,refineCutoffs]
  | cons p ps ih =>
    rcases p with ⟨a,k⟩
    simp only [List.map_cons,sampleCount,refineCutoffs,List.flatMap_cons,
      sampleCount_append,sampleCount_replicate,Nat.add_mul,Nat.one_mul] at *
    omega

theorem merge_does_not_increase_coefficients (H : Nat) (blocks : List (Nat × Nat)) :
    sampleCount H (blocks.map Prod.fst) ≤ sampleCount H (refineCutoffs blocks) :=
  split_does_not_reduce_coefficients H blocks

/-- Same origin and model, shorter prefix [0,H') means cutoff becomes
    min(H',a). This does not assert a runtime cache reuse policy. -/
theorem temporal_restriction_coefficients (H H' : Nat) (hH : H'≤H)
    (cuts : List Nat) :
    sampleCount H' (cuts.map (fun a => min H' a)) ≤ sampleCount H cuts := by
  induction cuts with
  | nil => simp [sampleCount]
  | cons a xs ih =>
    simp only [List.map_cons,sampleCount]
    omega

/-- Restriction by dropping whole classes, keeping the same model and
    horizon. Reordering/rechoosing representatives is not analyzed here. -/
theorem class_restriction_coefficients (H : Nat) {xs ys : List Nat}
    (h : xs.Sublist ys) : sampleCount H xs ≤ sampleCount H ys := by
  induction h with
  | slnil => exact Nat.le_refl _
  | cons a h ih =>
    simp only [sampleCount]
    omega
  | cons₂ a h ih =>
    simp only [sampleCount]
    omega

/-- Constant per-coefficient payload width preserves the same inequality,
    not total logical bytes (whose indexing overhead can change). -/
theorem coefficient_bytes_split (H bytes : Nat) (blocks : List (Nat × Nat)) :
    bytes*sampleCount H (blocks.map Prod.fst) ≤
      bytes*sampleCount H (refineCutoffs blocks) :=
  Nat.mul_le_mul_left bytes (split_does_not_reduce_coefficients H blocks)

end WaveSharingRelease

#print axioms WaveSharingRelease.generated_equivalence
#print axioms WaveSharingRelease.representative_bounds_equal
#print axioms WaveSharingRelease.representative_equal_only_if_same
#print axioms WaveSharingRelease.decode_exact
#print axioms WaveSharingRelease.decodeEvent_exact
#print axioms WaveSharingRelease.split_does_not_reduce_coefficients
#print axioms WaveSharingRelease.temporal_restriction_coefficients
#print axioms WaveSharingRelease.class_restriction_coefficients
#print axioms WaveSharingRelease.coefficient_bytes_split

#print axioms WaveSharingRelease.decode_unallowed
#print axioms WaveSharingRelease.sumDecoded_exact

#print axioms WaveSharingRelease.decodeObservation_outside
#print axioms WaveSharingRelease.decodeObservation_exact
