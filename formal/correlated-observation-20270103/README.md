# WSG-E-CO-01 — Signed observation transport with identified residual sources

**Conclusion:** In a known, finite linear transition sequence, propagating signed observation coefficients, and merging coefficients of the *same* identified residual source before taking their absolute values, can yield a tighter certificate than propagating a componentwise absolute envelope. This is an additional acceptance certificate, not a replacement physical law.

| Verification | Result |
|---|---|
| Lean 4.19 / Std | 20 theorem declarations including counterexamples checked (15 forward, 5 backward), no proof holes. Principal axiom dependencies: `propext` and `Quot.sound` |
| Independent rational replay | 640 cases, 3,445 source coefficients, 13,552 extra error vectors; attained box supremum checked in all 640 cases, no violations |
| Tighter bounds | Signed transport: 190 strict improvements over forward componentwise envelopes. Source-ID aggregation: 150 further strict improvements over occurrence-level bounds (sets may overlap). Combined: 263 strict improvements |
| Counterexamples | Lost sign cancellations inflate 0 to 20; merging distinct IDs can erase error 126; time-ordered products of individually zero-spectrum matrices can give error 4 |
| Existing proofs | Rechecked three core files on main b1d889a and all 16 designated files of fixed v2.0-research tag d76c1a3 |

## Semantics

Let `e_t=x_t−xhat_t`, known finite linear transitions `A_t`, and named bounded primitive residuals `d_i`. Require exact identities

`e_0 = R_0 d`, `e_(t+1) = A_t e_t + R_(t+1) d`, and certified `|d_i| <= c_i`.

Each residual must describe an actual difference, not merely have a number labelled as an error cap. Changed input is included explicitly as a residual if such a representation is certified. Unknown transitions are not admitted.

For terminal observation row o at T, pull back the signed row:

```text
w_T = o
Collect w_T R_T by primitive residual ID
w_(T−1) = w_T A_(T−1)
Collect w_(T−1) R_(T−1)
...
Collect w_0 R_0
Merge signed coefficients α_i for each identical residual ID
B = Σ_i |α_i| c_i
```

Since `o e_T = Σ_i α_i d_i`, the observation error has bound B. On the entire independent box of allowed primitive values, its exact supremum is attained at `d_i=c_i sign(α_i)`. Actual physical input may restrict these corners. Assigning the same ID to multiple terms requires establishing that they are literally the same uncertain variable, not merely similar coefficients or equal caps.

Lean proves concrete sparse row composition, merging coefficients with an equal ID, preservation of evaluation, non-increasing bound under merging, and exact observation semantics and the observation bound for a finite ordered transition sequence. This is exact integer arithmetic. The additional BackwardObservation.lean implements the signed pullback and proves equality of observation evaluation with forward symbolic composition and direct execution, and its error bound. It does not prove identical row representation or runtime cost. The independent Python oracle compares rational reverse propagation with direct forward replay and checks box-optimal corner values. General floating-point or real arithmetic implementation verification is outside the scope.

## Failure and scope

- Do not merge different coordinate, time, or body residuals based on equal measured values, material names, distance, or caps.
- Unknown model changes, nonlinear contact, feedback, floating roundoff, and discarding time order are not covered. If an operator or source identity is uncertain, use a certified existing envelope or direct fallback.
- A cache depends on the ordered transitions, observation row, horizon and source-ID map. Reuse only under a matching version.
- The algebra is standard (linear row composition, adjoint-like pullback, triangle inequality). No new mathematical theorem, physical wave law or disaster-prediction claim is made.

Reusing a precomputed coefficient row for many different cap vectors may avoid repeated propagation, but dense adjoints, many observations or a single query may be worse. Runtime, memory, Rust and GPU speedups have not been measured; measure against strong direct alternatives before choosing a practical implementation.

## Relation to earlier research and reproduction

This is an independent reinforcement candidate for the componentwise bounds in v2.0 `RuntimeSafety.lean` and `LightweightContracts.lean`, not a replacement of CQWS. The fixed-operator certification idea in the OpenAI/math R2 study ([source #325](https://github.com/openai/math/blob/a2bbc6fd79ca59f967fa6599169d1e688ca75185/lean/docs/325.md)) motivated examining a stronger observation-specific bound. The result here does not invoke or reprove the general Crouzeix inequality.

```sh
lean --version                      # Lean 4.19.0
lean -o CorrelatedObservation.olean CorrelatedObservation.lean
LEAN_PATH=. lean BackwardObservation.lean
python3 -B check_correlated.py      # writes correlated-results.json
```

[Forward formal source](CorrelatedObservation.lean) · [Backward formal source](BackwardObservation.lean) · [Independent replay](check_correlated.py) · [Results](correlated-results.json) · [日本語](README.ja.md)

Separate reviewer: 400 rational time-varying matrix cases and 2,892 exhaustive box endpoints matched forward replay and pullback; the bound was attained in all 400 cases. `python3 independent_pullback.py` · [Results](independent-pullback.json).
