import Std

namespace TemporalWSG

/-- A pulse list is an exact finite sequence of independent impulses.
    Offsets can repeat; normalized dense coefficient identity is a
    sufficient cache key, not an assertion of physical source identity. -/
structure Pulse where
  offset : Nat
  gain : Int
  deriving DecidableEq, Repr

def shift (d : Nat) (f : Nat → Int) (t : Nat) : Int :=
  if t<d then 0 else f (t-d)

def scale (g : Int) (f : Nat → Int) (t : Nat) : Int := g*f t

def conv (ps : List Pulse) (k : Nat → Int) (t : Nat) : Int :=
  match ps with
  | [] => 0
  | p::qs => p.gain * shift p.offset k t + conv qs k t

def zeroBefore (b : Nat) (f : Nat → Int) : Prop := ∀ t, t<b → f t=0

def pulseSupport (b : Nat) (ps : List Pulse) : Prop :=
  ∀ p, p ∈ ps → p.offset<b → p.gain=0

theorem shift_add (a b : Nat) (f : Nat → Int) (t : Nat) :
    shift a (shift b f) t = shift (a+b) f t := by
  by_cases ha : t<a
  · simp [shift,ha,show t<a+b by omega]
  · by_cases hb : t-a<b
    · simp [shift,ha,hb,show t<a+b by omega]
    · simp [shift,ha,hb,show ¬ t<a+b by omega,show t-a-b=t-(a+b) by omega]

theorem shift_scale (d : Nat) (g : Int) (f : Nat → Int) (t : Nat) :
    shift d (scale g f) t = g*shift d f t := by
  by_cases h : t<d <;> simp [shift,scale,h]

theorem shift_sum (d : Nat) (f g : Nat → Int) (t : Nat) :
    shift d (fun n => f n+g n) t = shift d f t + shift d g t := by
  by_cases h : t<d <;> simp [shift,h]

theorem shift_support (a d : Nat) (f : Nat → Int) (h : zeroBefore a f) :
    zeroBefore (d+a) (shift d f) := by
  intro t ht
  by_cases hd : t<d
  · simp [shift,hd]
  · simp [shift,hd,h (t-d) (by omega)]

theorem conv_support (a b : Nat) (ps : List Pulse) (k : Nat → Int)
    (hp : pulseSupport a ps) (hk : zeroBefore b k) :
    zeroBefore (a+b) (conv ps k) := by
  induction ps with
  | nil => intro t ht; rfl
  | cons p qs ih =>
    intro t ht
    have hz := ih (fun q hq => hp q (by simp [hq])) t ht
    by_cases ha : p.offset<a
    · simp [conv,hp p (by simp) ha,hz]
    · have hs := shift_support b p.offset k hk t (by omega)
      simp [conv,hs,hz]

theorem conv_append (ps qs : List Pulse) (k : Nat → Int) (t : Nat) :
    conv (ps++qs) k t = conv ps k t + conv qs k t := by
  induction ps with
  | nil => simp [conv]
  | cons p es ih => simp [conv,ih,Int.add_assoc]

theorem conv_congr_prefix (H t : Nat) (ps : List Pulse) (k l : Nat → Int)
    (ht : t<H) (he : ∀ n, n<H → k n=l n) :
    conv ps k t = conv ps l t := by
  induction ps with
  | nil => rfl
  | cons p qs ih =>
    have hs : shift p.offset k t=shift p.offset l t := by
      by_cases h : t<p.offset
      · simp [shift,h]
      · simp [shift,h,he (t-p.offset) (by omega)]
    simp [conv,hs,ih]

/-- A pulse at offset >= H has no contribution to any observation t<H. -/
theorem conv_filter_horizon (H t : Nat) (ps : List Pulse) (k : Nat → Int)
    (ht : t<H) :
    conv (ps.filter (fun p => p.offset<H)) k t = conv ps k t := by
  induction ps with
  | nil => rfl
  | cons p qs ih =>
    by_cases h : p.offset<H
    · simp [List.filter, h, conv, ih]
    · have h' : t<p.offset := by omega
      simp [List.filter, h, conv, ih, shift, h']

def expanded (d : Nat) (g : Int) (ps : List Pulse) : List Pulse :=
  ps.map (fun p => ⟨d+p.offset,g*p.gain⟩)

theorem expanded_exact (d : Nat) (g : Int) (ps : List Pulse)
    (k : Nat → Int) (t : Nat) :
    conv (expanded d g ps) k t = g*shift d (conv ps k) t := by
  induction ps with
  | nil => by_cases h : t<d <;> simp [expanded,conv,shift,h]
  | cons p qs ih =>
    simp only [expanded,List.map_cons,conv]
    change g*p.gain*shift (d+p.offset) k t + conv (expanded d g qs) k t =
      g*shift d (fun n => p.gain*shift p.offset k n + conv qs k n) t
    rw [ih,shift_sum,← shift_add]
    have hs := shift_scale d p.gain (shift p.offset k) t
    rw [show (fun n => p.gain*shift p.offset k n) = scale p.gain (shift p.offset k) by rfl,hs]
    rw [Int.mul_add,Int.mul_assoc]

structure Event where
  start : Nat
  gain : Int
  pulses : List Pulse

def direct (es : List Event) (k : Nat → Int) (t : Nat) : Int :=
  conv (es.flatMap fun e => expanded e.start e.gain e.pulses) k t

def cached (es : List Event) (k : Nat → Int) (t : Nat) : Int :=
  match es with
  | [] => 0
  | e::rest => e.gain*shift e.start (conv e.pulses k) t + cached rest k t

theorem cached_exact (es : List Event) (k : Nat → Int) (t : Nat) :
    direct es k t = cached es k t := by
  induction es with
  | nil => rfl
  | cons e rest ih =>
    simp only [direct,List.flatMap_cons,conv_append,cached]
    rw [expanded_exact]
    exact congrArg (fun x => _+x) ih

/-- Cached observation wrapper: outside H is absent, not certified zero. -/
def observe (H : Nat) (es : List Event) (k : Nat → Int) (t : Nat) : Option Int :=
  if t<H then some (cached es k t) else none

theorem observe_inside (H t : Nat) (es : List Event) (k : Nat → Int) (ht : t<H) :
    observe H es k t = some (direct es k t) := by simp [observe,ht,cached_exact]

theorem observe_outside (H t : Nat) (es : List Event) (k : Nat → Int) (ht : H≤t) :
    observe H es k t = none := by simp [observe,show ¬ t<H by omega]

theorem shifted_template_support (d a b : Nat) (g : Int) (ps : List Pulse)
    (k : Nat → Int) (hp : pulseSupport a ps) (hk : zeroBefore b k) :
    zeroBefore (d+a+b) (scale g (shift d (conv ps k))) := by
  intro t ht
  have hz := shift_support (a+b) d (conv ps k) (conv_support a b ps k hp hk) t (by omega)
  simp [scale,hz]

/-- A template has the same output for two kernels if the certified
    representative equality holds on the finite requested horizon. -/
theorem representative_template (H t : Nat) (ps : List Pulse) (k l : Nat → Int)
    (ht : t<H) (he : ∀ n, n<H → k n=l n) :
    conv ps k t = conv (ps.filter fun p => p.offset<H) l t := by
  rw [conv_filter_horizon H t ps l ht]
  exact conv_congr_prefix H t ps k l ht he

#print axioms conv_support
#print axioms cached_exact
#print axioms representative_template

end TemporalWSG
