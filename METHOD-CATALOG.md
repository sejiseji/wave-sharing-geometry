# WSG Method Catalog
See the [common definition](review-v0.5-definition/DEFINITION.ja.md), which separates the framework from individual methods.

## Common operations
| ID | Operation | Input/output | Domain |
|---|---|---|---|
| OP-01 | Restrict | Subset of a fixed observation contract or shorter horizon | Mathematical definition; no unchecked cache reuse |
| OP-02 | Refine | Split response classes | Identical decoded observations; no monotonic speed guarantee |
| OP-03 | Quotient | Verified response/support classes to representatives | Only under checked equivalence prerequisites |
| OP-04 | Causal restriction | Time trace to suffix with a lower bound | Only provable exact zeros |
| OP-05 | Compose | Independent delays/gains to observations | Fixed linear model; no nonlinear response superposition |

## Registered method: CQWS-001 (Causal-Quotient Wave Sharing)
Research-reviewed v0.5, separate experimental components; not approved for public release.
OP-03 + OP-04 + OP-05, with OP-01 and OP-02 at the mathematical-contract level. Requires a finite fixed linear discrete operator, response and distance invariance, fixed horizon/points, and valid excitation/readout. Lean conditions, Rust experiments, independent reference, negative tests and benchmarks are listed in [README](README.md). Cost estimates distinguish logical storage, physical memory and elapsed time; they do not guarantee optimal resource choice. Model, operator, boundary, horizon or point-set changes invalidate the cache. Direct simulation may outperform it for full-field and single queries. Graph-locality, Green functions, reciprocity and precomputation are foundations in prior research; novelty and patentability are undetermined. Seismic/water, acoustic and optical studies are candidate applications, not operational disaster forecasting.

## Template for an additional method
Add a separate record without changing verified prior methods, proofs or tests:
1. ID, name, version, status (idea / formalization / verified / rejected).
2. Input/output types, dependencies on the common contract, conserved observations and independently varying states.
3. Preconditions, invalidation, counterexamples, rejection or direct fallback.
4. Mathematical claims, exact Lean proofs, assumptions, unproved obligations.
5. Implementation, independent reference, error/bytes/time evaluation and raw logs.
6. Prior work, research distinction, applications and safety limitations.

Only CQWS-001 is currently registered as research-reviewed.


## Additional exploratory research (2026-12-29)

See [morning-v1.2/README.md](morning-v1.2/README.md) ([日本語](morning-v1.2/README.ja.md)) for candidate ECWS-011, DCWS-012, TDCWS-013, TAWS-014 and TECWS-015. These candidates are separately archived with conditional definitions, experiments, counterexamples and AI-assisted independent checks. They are not promoted to the frozen CQWS core; the historical v0.5 status above describes that earlier review.
