# Moving-window sharing contract (conditional derivation and finite counterexample)

**Keeping spatially overlapping grid points is not enough to guarantee equality with a wide-domain wave field.** An integer-shifted local window can preserve observations whose entire dependency cone is retained and receives the same inputs. This is an additional sufficient condition, not an assertion that the game's visual window implements this guard or equals the full world.

## Definition and derivation

Use two state layers `(u_n,u_{n-1})` on a finite grid and a common accepted input ledger `J`:

`u_{n+1}(p) = 1.94 u_n(p) - 0.94 u_{n-1}(p) + 0.20 Δu_n(p) + J_{n+1}(p)`.

`Δ` reads the centre and four axial neighbours. A local window `W_n` has integer world-grid coordinates and zero horizontal boundary columns. When it moves, copy both state layers only at the intersection of the old and new *interiors*. New and excluded cells are set to zero by construction, not because the reference is known to be zero.

Let `S_n` and `T_n` denote points certified equal to the reference in the current and previous layers. At a shift, intersect both sets with the copied interior. Add the fixed vertical boundary rows only when those are specified as zero in both models. For the next local interior state, certify:

`p ∈ S_{n+1}` if `p ∈ T_n`, `N[p] ⊆ S_n`, and `J_local(p) = J_ref(p)`.

Here `N[p]` consists of the centre and four neighbours. The next previous-layer mask is the pre-update `S_n`. The same coefficients and operation order give the same output from equal inputs; induction from the certified initial layers proves this sufficient condition at each finite step. This is a mathematical dependency argument, not a Lean proof or a necessary condition. Other observations such as normalization, thresholds, and visibility require certification of their own readout dependencies.

## Counterexample

Start with columns 0–7 and inject one unit at interior `(6,2)` at the first step. Shift left to columns −1–6, so `(6,2)` becomes a zero boundary. Point `(5,2)` remains in both interiors, yet its next wide-domain value is 0.2 and local value is zero. Geometric overlap alone does not preserve a wave history.

## Independent finite test

Run `python3 check.py`; no original game assets or third-party libraries are needed. Twelve seeded, 72-step sequences use a 64×30 local window and the same accepted event inputs as the wide reference. This is not a simulation of every physical impact in the full world.

| Check | Finite result |
|---|---:|
| Window shifts | 176 |
| Certified interior values | 298,368; max absolute error 0 |
| Uncertified interior values | 1,201,536; 915,284 differ |
| Overlapping interior values (including unchanged-window steps) | 1,489,824; 907,033 differ |
| Maximum uncertified error | 0.4281489754 (dimensionless) |

The deliberately adversarial boundary exercise estimates neither gameplay frequency, image quality, nor execution speed. Detailed results: `results.json`.

## Transfer back to implementation

- If exact equality is required, retain the dependency cone, sufficient guard cells, or a separate exact route. Never reuse an uncertified local display value for collision just because it lies inside the window.
- Finite visual windows may explicitly choose edge attenuation and local discard. Re-entering a region need not reconstruct its full history.
- Keep generated, accepted, pending and rejected events distinct; fan out accepted ID, time and position to field and individual sound. Engine acceptance, consumed audio and physical output are separate checks.
- This leaves the existing fixed-domain, linear CQWS scope unchanged. A moving boundary is not an unconditional equivalence transformation.
