import Std
namespace EdgeBounds

def valid (p : Int × Int) : Prop := p.1.natAbs ≤ 2048 ∧ p.2.natAbs ≤ 32768

theorem product_bound (p : Int × Int) (h : valid p) :
    (p.1*p.2).natAbs ≤ 67108864 := by
  rw [Int.natAbs_mul]
  exact Nat.mul_le_mul h.1 h.2

def macSum : List (Int × Int) → Int
  | [] => 0
  | p::rest => p.1*p.2+macSum rest

theorem sum_bound (ps : List (Int × Int))
    (h : ∀ p, p ∈ ps → valid p) :
    (macSum ps).natAbs ≤ ps.length*67108864 := by
  induction ps with
  | nil => decide
  | cons p rest ih =>
    have hp := product_bound p (h p (by simp))
    have hr := ih (fun p hp => h p (by simp [hp]))
    change (p.1*p.2+macSum rest).natAbs≤(rest.length+1)*67108864
    have ha := Int.natAbs_add_le (p.1*p.2) (macSum rest)
    omega

theorem i32_safe (ps : List (Int × Int)) (n : ps.length≤16)
    (h : ∀ p, p ∈ ps → valid p) :
    (macSum ps).natAbs ≤ 1073741824 := by
  have hs := sum_bound ps h
  omega

theorem visits_bound (n R : Nat) (hn : n≤16) (hr : R≤256) : n*R≤4096 :=
  Nat.mul_le_mul hn hr

theorem window_bound (n R ticks : Nat) (hn : n≤16) (hr : R≤256) (ht : ticks≤64) :
    n*R*ticks≤262144 := Nat.mul_le_mul (visits_bound n R hn hr) ht

def rowSamples : List Nat → Nat
  | [] => 0
  | a::rest => (64-a)+rowSamples rest

theorem samples_bound (rows : List Nat) : rowSamples rows≤rows.length*64 := by
  induction rows with
  | nil => decide
  | cons a rest ih => simp [rowSamples]; omega

theorem packet_size_bound (R : Nat) (rows : List Nat) (hr : R≤256) (hn : rows.length≤64) :
    18+8*R+3*rows.length+2*rowSamples rows≤10450 := by
  have hx := samples_bound rows
  omega

-- This is the codec's theoretical shape-only maximum; the host's unique
-- displacement rows have cutoffs 0…63, so have much smaller payload.
example : (macSum (List.replicate 16 (-2048,-32768))).natAbs=1073741824 := by decide
example : (macSum (List.replicate 16 (2048,-32768)))= -1073741824 := by decide

#print axioms i32_safe
#print axioms packet_size_bound
end EdgeBounds
