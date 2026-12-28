import Std

namespace WaveAudit

structure Header where
  n : Nat
  startT : Int
  endT : Int
  deriving Repr, BEq
structure Factor where
  id : Nat
  onset : Int
  q : Nat
  selected : Nat
  history : List Int
  deriving Repr, BEq
structure Branch where
  id : Nat
  site : Nat
  factor : Nat
  delay : Nat
  gain : Int
  deriving Repr, BEq
structure Observation where
  site : Nat
  t : Int
  value : Int
  deriving Repr, BEq

inductive Row where
  | n (header : Header)
  | f (factor : Factor)
  | b (branch : Branch)
  | o (obs : Observation)
  deriving Repr, BEq

def require (ok : Bool) (msg : String) : Except String Unit :=
  if ok then .ok () else .error msg

def natural (z : Int) : Except String Nat := do
  require (z ≥ 0) "negative natural"
  pure z.toNat

def number (s : String) : Except String Int :=
  match s.toInt? with
  | some z => .ok z
  | none => .error s!"invalid integer: {s}"

def parseLine (s : String) : Except String Row := do
  let fields := s.splitOn " "
  match fields with
  | [] => throw "no tag"
  | tag :: rest =>
    let z ← rest.mapM number
    match tag, z with
    | "N", [n, first, last] =>
      pure (.n ⟨← natural n,first,last⟩)
    | "F", id :: onset :: q :: selected :: len :: hist => do
      require (onset ≥ 0 && q > 0 && selected ≥ 0 && selected < q &&
        len > 0 && len = (hist.length : Int)) "invalid factor metadata"
      pure (.f ⟨← natural id,onset,← natural q,← natural selected,hist⟩)
    | "B", [id, site, factor, delay, gain] => do
      require (gain != 0) "zero branch gain"
      pure (.b ⟨← natural id,← natural site,← natural factor,← natural delay,gain⟩)
    | "O", [site, t, value] =>
      pure (.o ⟨← natural site,t,value⟩)
    | _, _ => throw s!"unknown tag or row width: {tag}"

def parse (text : String) : Except String (List Row) := do
  let lines := text.splitOn "\n"
  let lines := if lines.getLast? == some "" then lines.dropLast else lines
  lines.mapM parseLine

def headers (rows : List Row) : List Header :=
  rows.filterMap fun r => match r with | .n h => some h | _ => none
def factors (rows : List Row) : List Factor :=
  rows.filterMap fun r => match r with | .f f => some f | _ => none
def branches (rows : List Row) : List Branch :=
  rows.filterMap fun r => match r with | .b b => some b | _ => none
def observations (rows : List Row) : List Observation :=
  rows.filterMap fun r => match r with | .o o => some o | _ => none

def selectOne (xs : List α) (what : String) : Except String α :=
  match xs with
  | [x] => .ok x
  | _ => .error s!"missing or duplicate {what}"

def factorAt (fs : List Factor) (id : Nat) : Except String Factor :=
  selectOne (fs.filter fun f => f.id == id) s!"factor {id}"

-- Independent arithmetic: Rust's path read and by-site table are never used.
def factorValue (f : Factor) (signedTime : Int) : Int :=
  let i := signedTime - f.onset
  if i < 0 then 0 else (f.history[i.toNat]?).getD 0

def predict (fs : List Factor) (bs : List Branch) (site : Nat) (t : Int) :
    Except String Int :=
  (bs.filter fun b => b.site == site).foldlM
    (fun sum b => do
      let f ← factorAt fs b.factor
      pure (sum + factorValue f (t - (b.delay : Int)) * b.gain)) 0

-- Independent direct pairwise max, not Rust's transformed max/min formula.
def distance (vRef : Nat) (a b : Branch) : Nat :=
  ((a.site : Int) - b.site).natAbs + vRef * ((a.delay : Int) - b.delay).natAbs

def bits (q : Nat) : Nat := if q ≤ 1 then 0 else Nat.log2 (q-1) + 1

def cost (fs : List Factor) (bs : List Branch) (vRef : Nat) : Nat :=
  fs.foldl (fun total f =>
    let support := bs.filter fun b => b.factor == f.id
    let d := support.foldl (fun mx a =>
      support.foldl (fun mx' b => max mx' (distance vRef a b)) mx) 0
    total + bits f.q * d) 0

structure Result where
  sites : Nat
  checked : Nat
  gx : Nat
  gxt : Nat
  deriving Repr, BEq

/-- Verify the actual Rust audit fixture emitted by main.rs. Since format N
    doesn't carry expected factor/branch counts, the *fixture contract* is
    explicit: 8 sites at x=site, 2 factors, 2 branches/site, times -4..18.
    Inputs F/B are used to reconstruct values; O never enters prediction. -/
def validate (rows : List Row) : Except String Result := do
  let h ← selectOne (headers rows) "header"
  require (h.n == 8 && h.startT == -4 && h.endT == 18) "unexpected audit fixture bounds"
  let fs := factors rows
  let bs := branches rows
  let os := observations rows
  require (fs.length == 2) "factor count"
  for id in List.range 2 do
    let f ← factorAt fs id
    require (f.onset ≥ 0 && f.q > 0 && f.selected < f.q && !f.history.isEmpty)
      "factor metadata"
  require (bs.length == h.n * 2) "branch count"
  for id in List.range (h.n * 2) do
    let b ← selectOne (bs.filter fun b => b.id == id) s!"branch {id}"
    require (b.site == id / 2 && b.factor == id % 2 && b.gain != 0)
      "branch fixture identity or gain"
  let timeCount := (h.endT - h.startT + 1).toNat
  let expected := h.n * timeCount
  require (os.length == expected) "observation count"
  for site in List.range h.n do
    for i in List.range timeCount do
      let t := h.startT + (i : Int)
      let o ← selectOne (os.filter fun o => o.site == site && o.t == t) s!"observation {site}/{t}"
      let p ← predict fs bs site t
      require (p == o.value) s!"observation mismatch at {site}/{t}: got {o.value}, recomputed {p}"
  pure ⟨h.n,expected,cost fs bs 0,cost fs bs 1⟩

def checkText (text : String) : Except String Result := do
  validate (← parse text)

def expectFail (name : String) (r : Except String Result) : IO Unit := do
  match r with
  | .error msg => IO.println s!"REJECT {name}: {msg}"
  | .ok r => throw (IO.userError s!"negative case unexpectedly accepted: {name}: {repr r}")

def liftResult (r : Except String α) : IO α :=
  match r with
  | .ok x => pure x
  | .error e => throw (IO.userError e)

def run (path : String) : IO Unit := do
  let text ← IO.FS.readFile path
  let rows ← liftResult (parse text)
  let result ← liftResult (validate rows)
  unless result == ⟨8,184,7,14⟩ do
    throw (IO.userError s!"unexpected baseline: {repr result}")
  IO.println s!"PASS parsed_rows={rows.length} checked={result.checked} Gx={result.gx} Gxt={result.gxt}"
  let os := observations rows
  let first ← liftResult (selectOne (os.filter fun o => o.site == 0 && o.t == -4) "first obs")
  let other ← liftResult (selectOne (os.filter fun o => o.site == 7 && o.t == 18) "last obs")
  let hk ← liftResult (selectOne (headers rows) "header")
  let f0 ← liftResult (factorAt (factors rows) 0)
  let b0 ← liftResult (selectOne ((branches rows).filter fun b => b.id == 0) "branch0")
  expectFail "unknown tag" (checkText (text ++ "X 2\n"))
  expectFail "duplicate header" (validate (.n hk :: rows))
  expectFail "missing factor" (validate (rows.filter (· != .f f0)))
  expectFail "duplicate factor" (validate (.f f0 :: rows))
  expectFail "missing branch" (validate (rows.filter (· != .b b0)))
  expectFail "duplicate branch" (validate (.b b0 :: rows))
  expectFail "missing observation" (validate (rows.filter (· != .o first)))
  expectFail "duplicate observation" (validate (.o first :: rows))
  expectFail "same-count duplicate instead of missing observation" (validate (.o first :: rows.filter (· != .o other)))
  let changedO := rows.map (fun r => if r == .o first then .o {first with value := first.value+1} else r)
  expectFail "changed observation" (validate changedO)
  let changedB := rows.map (fun r => if r == .b b0 then .b {b0 with gain := b0.gain+1} else r)
  expectFail "changed branch" (validate changedB)
  let changedF := rows.map (fun r => if r == .f f0 then .f {f0 with history := f0.history.map (· + 1)} else r)
  expectFail "changed selected history" (validate changedF)
  IO.println "PASS all 12 negative cases rejected"

end WaveAudit

def main (args : List String) : IO Unit :=
  WaveAudit.run (args.headD "results/audit.tsv")
