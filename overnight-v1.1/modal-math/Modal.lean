import Std
namespace ModalFactorWave

abbrev Field (V : Type) := V → Int
abbrev Op (V : Type) := Field V → Field V

def mul (c : Int) (v : Field V) : Field V := fun x => c*v x
def sub (u v : Field V) : Field V := fun x => u x-v x
def Homogeneous (Q : Op V) : Prop := ∀ c v, Q (mul c v)=mul c (Q v)

/-- Discrete time Green response after t=0 impulse injection. -/
def poly (q : Int) : Nat → Int
  | 0 => 1
  | 1 => q
  | t+2 => q*poly q (t+1)-poly q t

def state (Q : Op V) (v : Field V) : Nat → Field V
  | 0 => v
  | 1 => Q v
  | t+2 => sub (Q (state Q v (t+1))) (state Q v t)

theorem eigen_impulse (Q : Op V) (hQ : Homogeneous Q) (v : Field V)
    (q : Int) (he : Q v=mul q v) (t : Nat) :
    state Q v t=mul (poly q t) v := by
  induction t using Nat.strongRecOn with
  | ind t ih =>
    cases t with
    | zero => funext x; simp [state,mul,poly]
    | succ t =>
      cases t with
      | zero => simpa [state,poly] using he
      | succ t =>
        have h1 := ih (t+1) (by omega)
        have h0 := ih t (by omega)
        change sub (Q (state Q v (t+1))) (state Q v t)=mul (poly q (t+2)) v
        rw [h1,h0,hQ,he]
        funext x
        simp only [sub,mul,poly,Int.sub_mul,Int.mul_assoc]
        ac_rfl

/-- Positive endpoint q=2 (lambda=0), with the repeated root +1. -/
theorem poly_two (t : Nat) : poly 2 t=(t : Int)+1 := by
  induction t using Nat.strongRecOn with
  | ind t ih =>
    cases t with
    | zero => rfl
    | succ t =>
      cases t with
      | zero => rfl
      | succ t =>
        change 2*poly 2 (t+1)-poly 2 t=(↑(t+2):Int)+1
        rw [ih (t+1) (by omega),ih t (by omega)]
        omega

/-- Negating q alternates every odd-index Green coefficient. -/
def sign (t : Nat) : Int := if t%2=0 then 1 else -1

theorem sign_succ (t : Nat) : sign (t+1) = -sign t := by
  unfold sign
  by_cases h : t%2=0
  · simp [h,show (t+1)%2≠0 by omega]
  · simp [h,show (t+1)%2=0 by omega]

theorem sign_succ_succ (t : Nat) : sign (t+2)=sign t := by
  rw [show t+2=t+1+1 by omega,sign_succ,sign_succ,Int.neg_neg]

theorem poly_neg (q : Int) (t : Nat) : poly (-q) t=sign t*poly q t := by
  induction t using Nat.strongRecOn with
  | ind t ih =>
    cases t with
    | zero => simp [poly,sign]
    | succ t =>
      cases t with
      | zero => simp [poly,sign]
      | succ t =>
        change (-q)*poly (-q) (t+1)-poly (-q) t=sign (t+2)*(q*poly q (t+1)-poly q t)
        rw [ih (t+1) (by omega),ih t (by omega),sign_succ,sign_succ_succ]
        simp [Int.mul_sub,Int.mul_assoc,Int.neg_mul,Int.mul_neg]
        ac_rfl

theorem poly_neg_two (t : Nat) : poly (-2) t=sign t*((t : Int)+1) := by
  rw [poly_neg,poly_two]

/-- Uniform scalar recurrence with general forcing. The latest forcing
    sample occupies index zero of newest-first history. -/
def sumKernel (q : Int) : Nat → List Int → Int
  | _,[] => 0
  | n,a::rest => a*poly q n + sumKernel q (n+1) rest

theorem kernel_recurrence (q : Int) (n : Nat) (fs : List Int) :
    sumKernel q (n+2) fs=q*sumKernel q (n+1) fs-sumKernel q n fs := by
  induction fs generalizing n with
  | nil => simp [sumKernel]
  | cons a rest ih =>
    simp only [sumKernel,poly]
    rw [ih (n+1)]
    simp [Int.mul_sub,Int.mul_add,Int.mul_assoc,Int.mul_comm,Int.mul_left_comm]
    omega

def forced (q : Int) : List Int → Int × Int
  | [] => (0,0)
  | f::fs =>
    let s := forced q fs
    (q*s.1-s.2+f,s.1)

theorem kernel_first (q : Int) (fs : List Int) :
    sumKernel q 1 fs=q*sumKernel q 0 fs-sumKernel q 0 fs.tail := by
  cases fs with
  | nil => simp [sumKernel]
  | cons f rest =>
    simp only [sumKernel,poly,List.tail_cons,Int.mul_one]
    rw [kernel_recurrence q 0 rest]
    rw [Int.mul_add,Int.mul_comm q f]
    omega

theorem forced_convolution (q : Int) (fs : List Int) :
    forced q fs=(sumKernel q 0 fs,sumKernel q 0 fs.tail) := by
  induction fs with
  | nil => rfl
  | cons f rest ih =>
    simp only [forced,ih,sumKernel,poly,List.tail_cons,Int.mul_one,Prod.mk.injEq,and_true]
    rw [kernel_first]
    omega

#print axioms eigen_impulse
#print axioms poly_neg_two
end ModalFactorWave
