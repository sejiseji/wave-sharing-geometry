import Lean
namespace TemporalFactor
/-- A causal integer-valued unit response, shifted by time and scaled. -/
def atom (resp : Nat → Int) (onset : Nat) (gain : Int) (t : Nat) : Int :=
  if onset ≤ t then gain * resp (t - onset) else 0

/-- Coefficients are explicitly indexed by time. Finite lists represent
    finite templates; coefficients not present contribute zero. -/
def convolve (resp : Nat → Int) (coeffs : List (Nat × Int)) (t : Nat) : Int :=
  match coeffs with
  | [] => 0
  | (i,x)::rest => atom resp i x t + convolve resp rest t

def expanded (resp : Nat → Int) (coeffs : List (Nat × Int))
    (d : Nat) (g : Int) (t : Nat) : Int :=
  match coeffs with
  | [] => 0
  | (i,x)::rest => atom resp (d+i) (g*x) t + expanded resp rest d g t

theorem shifted_atom (resp : Nat → Int) (d i t : Nat) (g x : Int) :
    atom resp (d+i) (g*x) t =
      if d ≤ t then g * atom resp i x (t-d) else 0 := by
  by_cases hd : d ≤ t
  · by_cases hi : i ≤ t-d
    · have hdi : d+i ≤ t := by omega
      have he : t-(d+i)=t-d-i := by omega
      simp [atom,hd,hi,hdi,he,Int.mul_assoc]
    · have hdi : ¬ d+i ≤ t := by omega
      simp [atom,hd,hi,hdi]
  · have hdi : ¬ d+i ≤ t := by omega
    simp [atom,hd,hdi]

/-- Associativity of finite summation with shift and gain: a template
    convolution can be reused with an arbitrary independent gain and onset. -/
theorem template_apply_exact (resp : Nat → Int) (coeffs : List (Nat × Int))
    (d : Nat) (g : Int) (t : Nat) :
    expanded resp coeffs d g t =
       if d ≤ t then g * convolve resp coeffs (t-d) else 0 := by
  induction coeffs with
  | nil => simp [expanded,convolve]
  | cons p rest ih =>
    rcases p with ⟨i,x⟩
    simp only [expanded,shifted_atom,ih]
    by_cases hd : d ≤ t
    · simp [hd,convolve,Int.mul_add]
    · simp [hd]

/-- A declared zero prefix of the template induces a zero prefix of the
    convolved response. This is exact causal support, not amplitude threshold. -/
theorem template_prefix_zero (resp : Nat → Int) (coeffs : List (Nat × Int))
    (a t : Nat) (ht : t < a)
    (h : ∀ p ∈ coeffs, a ≤ p.1 ∨ p.2=0) :
    convolve resp coeffs t = 0 := by
  induction coeffs with
  | nil => rfl
  | cons p rest ih =>
    rcases p with ⟨i,x⟩
    have hp := h (i,x) (by simp)
    have hr : ∀ p ∈ rest, a ≤ p.1 ∨ p.2=0 := by
      intro p hp
      exact h p (by simp [hp])
    have hz := ih hr
    rcases hp with hi | hx
    · have hnot : ¬ i ≤ t := by simp at hi; omega
      simp [convolve,atom,hnot,hz]
    · simp at hx
      simp [convolve,atom,hx,hz]

/-- Separate uses preserve independent response/gain/offset: if each
    transformed contribution is equal, their finite superposition is equal. -/
theorem sum_independent_uses {A : Type} (uses : List A) (f g : A → Int)
    (h : ∀ x, f x = g x) :
    uses.foldr (fun x s => f x+s) 0 =
      uses.foldr (fun x s => g x+s) 0 := by
  induction uses with
  | nil => rfl
  | cons x xs ih => simp [List.foldr,h,ih]

#print axioms shifted_atom
#print axioms template_apply_exact
#print axioms template_prefix_zero
#print axioms sum_independent_uses
end TemporalFactor
