# Wave Sharing Geometry — morning research supplement (29 December 2026)

[日本語版 / Japanese README](README.ja.md)

This supplement documents research candidates developed separately from the published [WSG v1.0 RC1](https://github.com/sejiseji/wave-sharing-geometry/tree/v1.0-rc1), whose implementation remains unchanged. It contains synthetic finite-model experiments, independent AI-assisted implementations and counterexamples, and reproducibility records. These are research prototypes, not a new stable API, a human peer-reviewed paper, or a validated physical prediction system.

The main lesson is that an opportunity for reuse, a valid error certificate, and a reduction in total computational cost are different questions. Several experiments favor direct computation, particularly with unknown futures, short workloads, or substantial changes.

## Candidate operations

| ID | Research candidate | Scope and evidence |
|---|---|---|
| ECWS-011 | Error-Certified Wave Sharing | Reuse a surrogate response only within a specified error budget; otherwise use direct computation or explicitly report unresolved results. Exact dyadic tests and outward-rounded intervals for a finite nonlocal Padé-type model. |
| DCWS-012 | Difference-Causal Wave Sharing | Certify unchanged response entries between fixed models using causal support of their difference. 780 benchmark rows and 72,613 independently checked coefficients or responses. |
| TDCWS-013 | Time-Varying Difference-Causal Wave Sharing | Preserve launch time, observation time, and transition order; invalidate potentially changed entries. Independent checks of 3,840 schedule pairs and 92,160 coefficients. |
| TAWS-014 | Time-Varying Adjoint Wave Sharing | Use reverse-ordered transposed transitions and sparse pair coverage. Independent checks of 57,636 coefficients and 945 graph-cover cases. |
| TECWS-015 | Time-Varying Error-Certified Wave Sharing | Conditional finite-time error bounds under strict spectral margins and controlled operator changes. Thirteen rational model cases and seven checked Lean theorems. |

BRR, CCR, sparse overlays, weighted prefix min-cut selection, constant-mode splitting, and adaptive dispatch are supporting variants. These studies draw on established discrete Duhamel formulas, adjoints, graph coverage, incremental computation, and energy estimates. No claim of mathematical novelty or patentability is made.

## Representative results and negative findings

All timings are local Mac prototype measurements on specified synthetic inputs. See each experiment's Japanese README, CSVs, and audit records for preparation, query, memory, and accuracy definitions. Timings are not portable guarantees.

- **Fixed DCWS:** in the case with 648 nonzero observed coefficients, a fresh exact-A cache required 72.25 μs, cold DCWS 95.9 μs, and DCWS with an existing B cache 50.9 μs (median over six measurements). Cold DCWS did not beat the strongest baseline across the 13 conditions.
- **Artificial reflecting boundary:** with H=32 and 16 queries across eight model variants, direct computation took 10.036 ms, a true-A bank 6.487 ms, and DCWS 4.028 ms. Single-use and longer observation conditions can reverse the advantage.
- **Nonlocal Padé-type response:** for the far-observation fixture with 16 queries across four model variants, uncertified direct, certified direct, true-A bank, and ECWS took 9.593, 105.656, 27.925, and 2.527 ms respectively. With mixed observation locations, ECWS took 108.344 ms and lost. Independent exact rational checks enclosed 768 additional output values and 768 interval operations. Zero tolerance can remain unresolved even after direct fallback.
- **TDCWS and sparse overlays:** for local changes and 64 requested observations, warm updating took 67.6 μs, rolling direct 157.1 μs, and a fresh cache 161.4 μs. In a related overlay fixture, updates reduced 76.8 μs to 29.4 μs and incremental allocation peaks from about 2.27 MB to 24 KB; the retained parent cache means total live memory need not decrease. Wide edits, small workloads, cold preparation, and deep overlay lookups can be unfavorable.
- **TAWS:** a mixed 128-request example took 29.1 μs for plan plus execution, against 84.3 μs for the fastest one-direction baseline in the second run. In weighted planning, the declared proxy cost was minimized exactly, but all seven one-shot cases lost to their strongest wall-time baselines. Identical-request repetition has not been compared against result memoization.
- **Adaptive selection:** an exact fixed-model holdout selected the fastest measured candidate in 11 of 13 conditions, with one structural-zero case showing an approximately 14-fold slowdown. A separate 36-workload grid study (1,800 timing rows) included support-aware direct computation and observed both warm advantages and cold losses.
- **Artificial game observation:** an exact oracle reproduced 11,136 observations. Reusing a stale schedule produced 164 false threshold decisions relative to the correct synthetic model. Across three variants and 32 queries each, rolling direct took 4.897 ms, warm updating with new-schedule compilation 6.174 ms, and cold updating 8.502 ms. Rolling direct is the recommendation for one-off gameplay with unknown futures; precomputed banks are candidates for repeated editing and known schedules. Real audio, hearing, game FPS, and gameplay integration were not evaluated.
- **TECWS constant-mode splitting:** in 12 synthetic models (2,718 observations), separating the common constant component increased certified observations from 1,338 to 1,766; 952 required exact fallback. Disconnected graphs and unsupported spectral endpoints are rejected. The projected residual may become dense; ordinary causal masks cannot be reused unchanged. Performance has not been established.
- **Typed research API:** keeps exact dyadic values, certified intervals, and finite or empirically compared f64 values separate. Independent tests checked 576 intervals, seven runtime test cases, and four compile-time rejections. It is a trusted in-process interface, not a standalone proof certificate or cryptographic verification system.

## Boundaries

1. Static reciprocity does not imply reciprocity for time-varying systems. Preserve both source and observation times.
2. Small but nonzero nonlocal couplings are not structural zeros. Any omission requires a separate error bound.
3. Individually stable transitions can form an unstable time-varying product. Changing metrics, variable time steps, unsupported endpoint modes, and nonlinearities require distinct analysis.
4. Exact agreement for a finite discrete model, finite-precision error certification, convergence to a continuum model, and validation against physical measurements are separate goals.
5. Reduced arithmetic, memory, or warm-query time alone does not establish an end-to-end improvement. Include preparation, retained data, adversarial inputs, and fallback.

## Reading and reproduction

- Theory: [TDCWS](tdcws-theory-v0.1/README.ja.md), [TECWS](tecws-theory-v0.1/README.ja.md).
- Numerical studies: the experiment directories, their README files, and results; independent audits are in the corresponding peer-review directories.
- Minimal typed API example: [wsg-adaptive-api-v0.1](wsg-adaptive-api-v0.1/README.ja.md).
- Reproduction and verification: [morning-bundle-tools-v0.1](morning-bundle-tools-v0.1/README.ja.md).

The original software, associated documentation, and synthetic examples in this supplement are provided under the [MIT License](LICENSE). The original public-dependency [license](PUBLIC-DEPENDENCIES-LICENSE) and [notice](PUBLIC-DEPENDENCIES-NOTICE.md) are preserved unchanged; relative links in the copied notice refer to the original repository. The public-copy [integrity notes](PUBLICATION-NOTES.md) describe log path redaction and historical manifests. Older private-status statements in original research records refer to the time they were written. The package does not redistribute third-party papers, proprietary recordings, measured acoustic/tank datasets, or toolchain binaries. Reproduction of referenced third-party material must follow the original provider's terms. This is not a basis for disaster prediction, safety decisions, or physical/acoustic validation.
