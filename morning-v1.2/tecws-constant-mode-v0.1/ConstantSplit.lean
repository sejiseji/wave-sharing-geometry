import Std
namespace ConstantSplit

/-- Integer-scaled projection: n*x_i − total. Actual mean-free vector
requires division by n (not implemented in this integer statement). -/
def scaled (n total : Int) (xs : List Int) : List Int :=
  xs.map (fun x => n*x-total)

theorem scaled_sum (n total : Int) (xs : List Int) :
    (scaled n total xs).sum = n*xs.sum - (xs.length : Int)*total := by
  induction xs with
  | nil => simp [scaled]
  | cons x xs ih =>
    simp only [scaled,List.map_cons,List.sum_cons,List.length_cons,Int.ofNat_succ]
    change n*x-total + (scaled n total xs).sum = n*(x+xs.sum)-((xs.length : Int)+1)*total
    rw [ih,Int.mul_add,Int.add_mul]
    simp
    omega

theorem projection_zero_sum (xs : List Int) :
    (scaled (xs.length : Int) xs.sum xs).sum = 0 := by
  rw [scaled_sum]
  omega

theorem homogeneous_constant_mode (t a b : Int) :
    (t+2)*a-(t+1)*b = 2*((t+1)*a-t*b)-(t*a-(t-1)*b) := by
  simp only [Int.add_mul,Int.sub_mul,Int.mul_sub,Int.mul_add,Int.mul_assoc]
  omega

/-- Positive weighted 2-vertex Laplacian updates retain mean and divide
the difference mode exactly. Integer algebra with common scale. -/
theorem two_vertex_sum (d w a b : Int) :
    ((2*d-w)*a+w*b)+(w*a+(2*d-w)*b) = 2*d*(a+b) := by
  simp only [Int.sub_mul,Int.mul_add,Int.mul_assoc]
  omega

theorem two_vertex_difference (d w a b : Int) :
    ((2*d-w)*a+w*b)-(w*a+(2*d-w)*b) = (2*d-2*w)*(a-b) := by
  simp only [Int.sub_mul,Int.mul_sub,Int.mul_assoc]
  omega

example : scaled 4 1 [1,0,0,0] = [3,-1,-1,-1] := by decide
end ConstantSplit
#print axioms ConstantSplit.projection_zero_sum
#print axioms ConstantSplit.homogeneous_constant_mode
