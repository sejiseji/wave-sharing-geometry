import Lean
namespace StreamingObservation
structure Event where
  source : Nat
  onset : Nat
  gain : Int

def term (resp : Nat → Nat → Int) (e : Event) (t : Nat) : Int :=
  if e.onset ≤ t then e.gain * resp e.source (t-e.onset) else 0

def observation (resp : Nat → Nat → Int) (events : List Event) (t : Nat) : Int :=
  match events with
  | [] => 0
  | e::rest => term resp e t + observation resp rest t

theorem future_event_zero (resp : Nat → Nat → Int) (e : Event) (t : Nat)
    (h : t < e.onset) : term resp e t=0 := by
  have hh : ¬ e.onset ≤ t := by omega
  simp [term,hh]

/-- Future events are unnecessary for any current observation. -/
theorem arrived_only (resp : Nat → Nat → Int) (events : List Event) (t : Nat) :
    observation resp events t =
      observation resp (events.filter fun e => decide (e.onset ≤ t)) t := by
  induction events with
  | nil => rfl
  | cons e rest ih =>
    by_cases h : e.onset ≤ t
    · simp [observation,List.filter,h,ih]
    · simp [observation,List.filter,h,term,ih]

/-- One arrival adds its own shifted, scaled response to the previously
    accumulated output; independent event amplitudes remain independent. -/
theorem append_arrival (resp : Nat → Nat → Int) (arrived : List Event) (e : Event) (t : Nat) :
    observation resp (arrived ++ [e]) t =
      observation resp arrived t + term resp e t := by
  induction arrived with
  | nil => simp [observation]
  | cons x xs ih => simp [observation,ih,Int.add_assoc]

def erasePast (future : Nat → Int) (q t : Nat) : Int :=
  if t≤q then 0 else future t

def addFuture (resp : Nat → Nat → Int) (e : Event) (H : Nat) (future : Nat → Int) (t : Nat) : Int :=
  if t<H then future t + term resp e t else 0

/-- Inside the declared horizon and strictly after the consumed tick,
    clearing old slots cannot change this future observation. -/
theorem erase_and_add_future (resp : Nat → Nat → Int) (arrived : List Event)
    (e : Event) (H q t : Nat) (hq : q<t) (hh : t<H) :
    addFuture resp e H (erasePast (observation resp arrived) q) t =
      observation resp (arrived++[e]) t := by
  have hnot : ¬ t≤q := by omega
  simp [addFuture,erasePast,hh,hnot,append_arrival]

#print axioms future_event_zero
#print axioms arrived_only
#print axioms append_arrival
#print axioms erase_and_add_future
end StreamingObservation
