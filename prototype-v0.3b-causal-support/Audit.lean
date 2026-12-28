import Std
namespace SupportAudit
structure Cell where
  id : Nat
  open_ : Bool
  distance : Int
  neighbors : Array Nat
  deriving Repr, Inhabited
def req (p : Bool) (msg : String) : Except String Unit :=
  if p then .ok () else .error msg
def num (s : String) : Except String Int :=
  match s.toInt? with | some n => .ok n | none => .error "noninteger"
def nat (n : Int) : Except String Nat := do
  req (n >= 0) "negative index"
  pure n.toNat
def parseHeader (s : String) : Except String (Nat × Nat × Nat) := do
  match s.splitOn " " with
  | ["N",w,h,src] => pure (← nat (← num w), ← nat (← num h), ← nat (← num src))
  | _ => throw "header shape"
def parseCell (s : String) : Except String Cell := do
  match s.splitOn " " with
  | ["C",i,o,d,a,b,c,e] =>
    let o ← num o
    req (o==0 || o==1) "invalid openness"
    pure ⟨← nat (← num i),o==1,← num d,#[← nat (← num a),← nat (← num b),← nat (← num c),← nat (← num e)]⟩
  | _ => throw "cell shape"
def validate (lines : Array String) : Except String (Nat × Nat) := do
  let (w,h,src) ← parseHeader (lines[0]?.getD "")
  req (w==104 && h==80 && src < w*h) "fixture dimensions/source"
  req (lines.size == w*h+1) "missing/extra cells"
  let cells ← (lines.toList.drop 1).mapM parseCell
  let cells := cells.toArray
  req (cells[src]!.open_ && cells[src]!.distance == 0) "source certificate"
  let mut reachable := 0
  let mut unreachable := 0
  for i in [:cells.size] do
    let c := cells[i]!
    req (c.id == i) s!"missing/duplicate id {i}"
    req (c.distance >= -1) s!"invalid distance at {i}"
    if !c.open_ then req (c.distance == -1) s!"blocked is reachable at {i}"
    if c.distance == 0 then req (i==src) s!"extra source at {i}"
    let x := i % w
    let y := i / w
    let adjacent := #[y*w+(x-1), y*w+min (x+1) (w-1),(y-1)*w+x,min (y+1) (h-1)*w+x]
    let expected := adjacent.map fun j => if c.open_ && cells[j]!.open_ then j else i
    req (c.neighbors==expected) s!"topology mismatch at {i}"
    for j in c.neighbors do
      let d := cells[j]!.distance
      if c.distance == -1 then
        req (d == -1) s!"unreachable closure broken at {i}/{j}"
      else
        req (d>=0 && (c.distance-d).natAbs<=1) s!"edge potential invalid {i}/{j}"
    if c.distance > 0 then
      req (c.neighbors.any fun j => cells[j]!.distance == c.distance-1) s!"no predecessor at {i}"
    if c.distance >= 0 then reachable := reachable+1 else unreachable := unreachable+1
  pure (reachable,unreachable)

def mutate (lines : Array String) (row col : Nat) (value : String) : Array String :=
  let f := (lines[row]!.splitOn " ").toArray
  lines.set! row (String.intercalate " " (f.set! col value).toList)

def main (path : String) : IO UInt32 := do
  let text ← IO.FS.readFile path
  let l := text.splitOn "\n"
  let lines := (if l.getLast? == some "" then l.dropLast else l).toArray
  match validate lines with
  | .error msg => IO.println s!"REJECT original: {msg}"; return 1
  | .ok (a,b) =>
    IO.println s!"PASS exact graph certificate: reachable={a} unreachable={b}"
    let some header := (parseHeader lines[0]!).toOption | return 1
    let src := header.2.2
    let variants := [
       ("missing row",lines.pop),
       ("duplicate id",mutate lines 2 1 "0"),
       ("invalid source distance",mutate lines (src+1) 3 "1"),
       ("invalid distance",mutate lines 1 3 "90000"),
       ("wrong topology",mutate lines 1 4 "8320"),
       ("source marked blocked",mutate lines (src+1) 2 "0")]
    for (name,m) in variants do
      match validate m with
      | .error reason => IO.println s!"REJECT {name}: {reason}"
      | .ok _ => IO.println s!"FAIL accepted {name}"; return 1
    IO.println "PASS all negative certificates rejected"
    return 0
end SupportAudit
def main (args : List String) : IO UInt32 :=
  match args with
  | [path] => SupportAudit.main path
  | _ => do IO.println "usage: lean --run Audit.lean certificate.tsv"; return 1
