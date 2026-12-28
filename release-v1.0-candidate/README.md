# Wave-Sharing Geometry (WSG), v1.0 research release candidate

[CQWS](docs/METHOD-CATALOG.md) · [日本語](README.ja.md) · [API](docs/API.en.md) · [Reproduce](#8-reproduce) · [Research applications](docs/APPLICATIONS.ja.md)

**Causal-Quotient Wave Sharing (CQWS-001), Rust 1.0.0-rc.1. Publicly released research candidate under [MIT](../LICENSE); not a validated physical forecasting system.**

## 1. Purpose
Wave-Sharing Geometry is a framework for repeated observation of finite, fixed, linear discrete wave models. CQWS combines verified response equivalences and exact causal support restriction to reduce forward solves and stored coefficients. The aim is a practical, reproducible calculation aid, grounded in existing wave theory and graph signal processing. It does not claim a new physical law, mathematical novelty, or patentability. Sage (sejiseji) originated the concept and directed the AI-assisted research; [provenance](docs/ORIGIN.ja.md) records the development and independent reviews.

## 2. Common foundations
For a finite undirected graph G=(V,E,w) with positive symmetric weights on edges, let Lf(x)=Σ_y w(x,y)(f(y)−f(x)), β≥0, B=−L+βL², Q=2I−B. The fully discrete recurrence is u[t+1]=Qu[t]−u[t−1]+f[t+1]. A unit impulse is injected at t=0 from zero prior states. Define R₀=I, R₁=Q, Rₜ₊₂=QRₜ₊₁−Rₜ and K(s,r,t)=⟨e_r,Rₜe_s⟩, zero for t<0.

A checked weighted automorphism M gives K(Ms,Mr,t)=K(s,r,t). Self-adjointness with matched point excitation and readout yields K(s,r,t)=K(r,s,t). If d is the shortest positive-edge hop distance, ρ=1 (β=0) or ρ=2 (β>0) is an upper bound on stencil radius. For horizon H>0, a=min(H,ceil(d/ρ)), with a=H if disconnected. K=0 for 0≤t<a. This is a lower bound on discrete support, not a physical arrival time or amplitude threshold.

Admissible equivalences preserve K and a. Store a and coefficients at a≤t<H per representative. Reconstruct missing entries as zero, with Y(r,t)=Σ_e g_e K(s_e,r,t−d_e) for independent delayed events. Output equivalence holds in the ideal algebraic model; floating-point arithmetic may differ. Λ=2 max_x Σ_y w(x,y) with Λ+βΛ²<4 is a sufficient spectral condition for nonzero homogeneous modes; it does not guarantee bounded amplitudes under arbitrary input. Details: [formal definition](docs/FORMAL-DEFINITION.ja.md), [Lean verification](lean/README.ja.md).

## 3. Common operations
The common contract permits subset/horizon restriction, refinement of response classes, verified quotient, causal prefix restriction, and linear reconstruction. These are mathematical concepts; not every algebraic operation is an independent library call. Sharing a response is not synchronization of independent sources.

## 4. Method catalog: CQWS-001
The first registered method is implemented as a common Rust library for weighted graphs. Direct, Zero, Dense, Support, Quotient, Composed, Auto strategies share one API. Auto uses a heuristic and a logical cache budget, not proof of fastest selection. Invalid automorphisms, stale models, unreasonable combined work, invalid inputs and nonfinite observations are checked. Logical cache bytes, owned reserved capacity and requested workspace arrays are separate measurements, not actual peak RSS or wall-clock bounds. See [API](docs/API.en.md) and [core details](wsg-core/README.md).

Additional future methods can be registered separately without changing the framework or prior evidence. See the [catalog](docs/METHOD-CATALOG.md).

## 5. Verified evidence
- Final independent fresh-copy check, empty Cargo home/offline/locked: 15 steps and **55 Rust tests** (core 10, blind QA 9, security 8, rational oracle 24, water reference 4), all pass. Lean 78 theorem declarations including 20 new release-contract theorems, plus 3 decided examples, pass with no sorryAx. This is not Rust/IEEE-754 formal verification.
- Independent rational oracle: 24 graph cases; 2,660 event observations and 6,360 requested unit-response coefficients checked in Rust. Another independent QA checked 7,680 seeded differential observations. Security tests include extreme finite gain, rejection/overflow/resource boundaries and stale identity. Extreme floating-point input may cause method-dependent success/error; universal IEEE-754 equivalence is not claimed.
- Artificial linear water study: 56×36 grid, 16 sources, 4 fixed receivers, H=180, 81 conditions × 6 repetitions, 486 rows. In an artificial bay, 32 queries including preparation: **21.9874 → 1.5618 ms** (about 14.1× on Apple M4 Pro); density cache 94,720 B → composed cache 38,464 B logical, owned reserved 39,136 B, 16→2 precompute solves. Maximum observation discrepancy against an independent implementation of the same discretization over all tested inputs: 4.8247×10⁻¹⁸ m. Not physical measurement accuracy.
- Asymmetric medium, reciprocity only: 22.8175→2.9736 ms for 32 queries. Disconnected graph: Auto Zero 0.1033 ms vs direct 22.3051 ms, exact zero in the model. Full-field 8 queries: direct 3.0464 ms vs composed 5.0230 ms; Auto selected direct, 2.9771 ms. Single-query caching can be slower.
- Prior independent 1D homogeneous continuum convergence (β=0, fixed physical time, N=32→256): approximately second-order at fine grids. New artificial linear shallow-water reference also matches three analytical **discrete** cosine modes. Neither demonstrates real-world tsunami accuracy.

[Water study and raw evidence](wsg-water-benchmark/README.ja.md) · [Independent reproduction](qa-repro/REPRODUCTION.ja.md) · [Security review](qa-security/REVIEW.ja.md). Timings vary by machine and workload. Different CPU/OS and the declared minimum Rust version remain untested.

## 6. Example and research applications
The quickstart uses direct/composed strategies on a synthetic ring. The fictional hide-and-seek example changes a door in a small graph, verifies exact zero for separated listener points and stale-cache rejection; its threshold is a game rule, not calibrated sound.

Potential directions include sparse-observer simulations for water waves, seismic scenario research, fixed-room or concert-hall acoustics, game interaction, diffraction and fixed optical systems. These are research hypotheses: actual elasticity, vector Maxwell fields, polarization, absorption, nonlinearity, moving media, real geometry and observations require independent validation. **Not for earthquake prediction, tsunami warning, evacuation, emergency decisions or operational sound safety.** No affiliation or endorsement by external organizations is claimed.

## 7. Related work
[Graph wavelets/locality](https://arxiv.org/abs/0912.3848), [acoustic precomputation](https://doi.org/10.1145/1778765.1778805), [parametric wave-field coding](https://www.microsoft.com/en-us/research/publication/parametric-wave-field-coding-precomputed-sound-propagation/), [Instaseis](https://doi.org/10.5194/se-6-701-2015), [Pyrocko GF](https://doi.org/10.5194/se-10-1921-2019), [OpenSWPC](https://doi.org/10.1186/s40623-017-0687-2), [NOAA Propagation Database](https://nctr.pmel.noaa.gov/propagation-database.html), [tsunami propagation kernel](https://doi.org/10.5194/nhess-21-2093-2021), [pyGDM](https://arxiv.org/abs/1802.04071), [optical transmission matrix](https://arxiv.org/abs/0910.5436). These are examples, not an exhaustive novelty or IP search. Prior techniques are not claimed as WSG inventions.

## 8. Reproduce
Install Rust and Lean tools from their official sources. Tested Rust 1.101.0 on macOS arm64, Lean 4.19.0, Python 3 standard library. Cargo dependencies are local/std-only. Ensure cargo, rustc and lean are on PATH, then from the release candidate directory run:

    python3 verify.py --output verification-output

The script copies sources to a fresh temporary directory and runs offline, locked tests; it does not overwrite the archived evidence. For exact tool versions, use the environment record in qa-repro/. See [API usage](docs/API.en.md) and [review gate](docs/RELEASE-GATE.en.md). The option --skip-lean is explicitly partial validation.

## 9. Release status
Public research candidate under [MIT](../LICENSE), with unchanged frozen core and historical validation evidence. No external announcement, patent filing, institutional endorsement or formal deployment approval is implied. Source is not a substitute for human domain-expert review. Prior v0.5 evidence and private-era tags are retained as historical records. External sources retain their own terms (see [NOTICE](../NOTICE.md)).
