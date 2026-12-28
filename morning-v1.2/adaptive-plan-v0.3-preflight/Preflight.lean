import Std
namespace Preflight
theorem before_all_ticks (H t delay dMin d : Nat)
    (ht : t < H) (he : delay ≤ t) (hd : H-delay ≤ dMin)
    (hm : dMin ≤ d) : t-delay < d := by omega
theorem truncated_distance_safe (H t delay actual : Nat)
    (ht : t < H) (he : delay ≤ t) (hd : H ≤ actual) :
    t-delay < actual := by omega
theorem zero_if_cutoff (H t delay dMin d : Nat) (value : Int)
    (ht : t<H) (he : delay≤t) (hc : H-delay≤dMin) (hm : dMin≤d)
    (hs : t-delay<d → value=0) : value=0 :=
  hs (before_all_ticks H t delay dMin d ht he hc hm)
example : ¬ (8-7 ≤ (0:Nat)) := by decide
example : 8-7 ≤ (1:Nat) := by decide
end Preflight
#print axioms Preflight.zero_if_cutoff
