# Wave-Sharing Geometry (WSG)

A research framework for reusing and reconstructing specified observations of finite linear wave models, exactly or within certified error. It does not replace physical laws.

**[View illustrations and videos (GitHub Pages)](https://sejiseji.github.io/wave-sharing-geometry/index.en.html)** · [日本語](README.ja.md)

<a href="https://sejiseji.github.io/wave-sharing-geometry/index.en.html#video-ripple-direct-vs-shared"><img src="docs/videos/ripple-loop.gif" alt="Four-second actual GPU loop preview: direct calculation left, shared calculation right" width="640"></a>

**[▶ Watch the ripple comparison (GitHub Pages)](https://sejiseji.github.io/wave-sharing-geometry/index.en.html#video-ripple-direct-vs-shared)**

Four-second looping GIF sampled at 8fps from the published Metal ripple video. Left: direct; right: shared. 128×128 periodic grid; silent. Click for the original MP4 player.

<!-- research-presentation-summary -->

## Research at a glance

**Share and reconstruct required observations of a fixed finite linear model.**

| Evidence and scope | Details |
|---|---|
| Evidence and conditions | A synthetic fixed symmetric grid reduced calculation counts from 32 to 4. V2.0 independently checked 1,960 rational values (756 inexact, all within bounds). [Fixed evidence](https://github.com/sejiseji/wave-sharing-geometry/tree/v2.0-research/research-v2.0/final-verification) |
| Scope | Direct calculation can win for whole-field or one-off tasks. No new physical law, disaster forecast or real-time guarantee. |

[![Shared computation concept diagram](docs/presentation/overview-en.svg)](https://sejiseji.github.io/wave-sharing-geometry/index.en.html#research-model)

*Concept diagram: specify sharing conditions and approximation guarantees; reconstruct only required observations.*

[Explore the figures and results](https://sejiseji.github.io/wave-sharing-geometry/index.en.html#videos) · [Evidence and limitations](https://sejiseji.github.io/wave-sharing-geometry/index.en.html#evidence) · [Definitions and structure](https://sejiseji.github.io/wave-sharing-geometry/index.en.html#guide)

[Presentation design reference](docs/PRESENTATION-DESIGN.md)


<!-- /research-presentation-summary -->

## January 3, 2027 formal and finite research supplements

[Reproduce the entire selected Lean proof set, hashes and axiom checks](formal/verification-20270103/README.md).

**Exact quotient closure supplement:** [12 Lean theorem declarations for signed class-sum signatures and explicit failure conditions](formal/quotient-closure-20270103/README.md).

**Formal reinforcement (2027-01-03):** [signed pullback of identified error sources, 20 Lean theorems and counterexamples](formal/correlated-observation-20270103/README.md). Conditional finite known time-varying linear observation bound; performance unverified.

## Implementation feedback: conditional finite-pattern sharing

The author's private coastal-game experiment suggests separate application contracts: finite phase banks, spatial/temporal basis factorization, safe dormant-state skipping, bounded lookup, and shared rain fields with independent visual/audio events. These are not a revision of CQWS or a new physical wave equation.

| Result | Limit |
|---|---|
| Residual foam: 7,200 state-check frames matched; local CPU p50 about 11–18% lower | Exact phase-bank and foam candidates retained corresponding native PNGs at eight measured times, but GPU acceleration is unconfirmed |
| C front kernel: 40.69→2.60 µs/tick; bounded atlas 0.667 mm | Kernel timing is not game FPS; unguarded contact decisions and actual pixels can differ |
| Finite rain field: 441,276 float64 height checks | Field equivalence does not imply individual event, sound, or moving-window equivalence |

[Application definition and evidence](applications/finite-pattern-sharing/README.md) · [Moving-window boundary counterexample](reproduction/moving-window-contract/README.md) · [Standalone synthetic reproducer](applications/finite-pattern-sharing/reproduce.py)

## Experiment videos

Five previously published synthetic experiment clips, four seconds each and silent. Each link opens the inline player directly. The H.264 clips are comparison material, not a general-purpose codec or a demonstrated game integration.

| Video | Watch | MP4 |
| --- | --- | --- |
| Ripple (direct/shared) | [Pages](https://sejiseji.github.io/wave-sharing-geometry/index.en.html#video-ripple-direct-vs-shared) | [MP4](docs/videos/ripple-direct-vs-shared.mp4) |
| Ripple only: 64kbps | [Pages](https://sejiseji.github.io/wave-sharing-geometry/index.en.html#video-reference-h264-64000) | [MP4](docs/videos/reference-h264-64000.mp4) |
| Ripple only: 256kbps | [Pages](https://sejiseji.github.io/wave-sharing-geometry/index.en.html#video-reference-h264-256000) | [MP4](docs/videos/reference-h264-256000.mp4) |
| Out-of-model overlay: 64kbps | [Pages](https://sejiseji.github.io/wave-sharing-geometry/index.en.html#video-overlay-h264-64000) | [MP4](docs/videos/overlay-h264-64000.mp4) |
| Out-of-model overlay: 256kbps | [Pages](https://sejiseji.github.io/wave-sharing-geometry/index.en.html#video-overlay-h264-256000) | [MP4](docs/videos/overlay-h264-256000.mp4) |

[Video provenance, hashes and format](docs/videos/PROVENANCE.md)

## Illustrated guide and published editions

<img src="docs/media/05-applications-en.png" alt="Research examples: finite-grid diffraction, actual GPU ripples, and synthetic hearing classification. Not empirical physics or real-game validation." width="720">

Research examples: finite-grid diffraction, actual GPU ripples, and synthetic hearing classification. Not empirical physics or real-game validation.

![WSG research roadmap](docs/media/01-roadmap-en.png)

[Research roadmap](docs/media/01-roadmap-en.png) · [Finite wave and response reuse](docs/media/02-finite-en.png) · [Observation contracts, approximation, recovery](docs/media/03-contract-en.png) · [Evidence and limits](docs/media/04-evidence-en.png) · [Applications and reproducible scope](docs/media/05-applications-en.png) · [Sources](docs/media/README.md)

| Edition | Scope and details |
|---|---|
| v1.0 RC1 | [Fixed linear causal quotient](release-v1.0-candidate/README.md) |
| v1.1 | [Separate response-sharing research](https://github.com/sejiseji/wave-sharing-geometry/blob/research/overnight-v1.1/overnight-v1.1/README.en.md) |
| v1.2 | [Separate difference, dynamic support and error research](https://github.com/sejiseji/wave-sharing-geometry/blob/research/morning-v1.2/morning-v1.2/README.md) |
| v2.0 research | [Separate observation contract, retention, recovery and selection](https://github.com/sejiseji/wave-sharing-geometry/blob/research/v2.0/research-v2.0/README.md) |

Additive research; v1 core unchanged. Fixed tags [v1.0-rc1](https://github.com/sejiseji/wave-sharing-geometry/tree/v1.0-rc1) / [v2.0-research](https://github.com/sejiseji/wave-sharing-geometry/tree/v2.0-research).

## Definitions, verification and reproduction

- [Finite-pattern application contract (separate from CQWS)](applications/finite-pattern-sharing/README.md)
- [v1.0 formal definition (JA)](release-v1.0-candidate/docs/FORMAL-DEFINITION.ja.md)
- [v1.0 method catalog](release-v1.0-candidate/docs/METHOD-CATALOG.md)
- [v1.1 method candidates (JA)](https://github.com/sejiseji/wave-sharing-geometry/blob/research/overnight-v1.1/overnight-v1.1/METHOD-CANDIDATES.ja.md)
- [v2 semantic contracts (JA)](https://github.com/sejiseji/wave-sharing-geometry/blob/research/v2.0/research-v2.0/docs/SEMANTIC-CONTRACTS.ja.md)
- [v2 final verification](https://github.com/sejiseji/wave-sharing-geometry/tree/v2.0-research/research-v2.0/final-verification)
- [v2 reproduction](https://github.com/sejiseji/wave-sharing-geometry/blob/v2.0-research/research-v2.0/verify-v2.sh)

v1.0 RC1: 55 Rust tests, 78 Lean theorem declarations and 3 finite examples. v2.0 final verification: 201 Rust tests each debug/release, 322 Lean theorem declarations, and 1,960 independent scalar checks. These finite-model results do not guarantee disaster forecasting, real acoustics, real-time operation, or universal speedups. Independent checks are AI-assisted, not external expert reviews or institutional endorsement.

[MIT](LICENSE) · [Scope of rights](NOTICE.md) · [Provenance and AI contribution](ORIGIN.ja.md)

<details>
<summary>Original base-edition technical detail and verification records (expand)</summary>

## 1. Purpose
WSG is a research framework for repeated observations of finite, fixed, linear discrete wave models. CQWS combines known principles: impulse-response equivalence under verified symmetries and reciprocity, and removal of provably zero time samples based on causal support. We investigate whether fewer forward solves and fewer stored coefficients can retain the same discrete-model output. This is not a new physical law, a claim of mathematical novelty, universal acceleration, patentability, or operational disaster forecasting.

The originating concept and project direction are credited to Sage (sejiseji). AI-assisted formulation, implementation and verification are documented in [ORIGIN.ja.md](ORIGIN.ja.md). We respect and cite prior research.

## 2. Common foundations and observation contract
Let G=(V,E,w) be a finite undirected graph with nonnegative symmetric edge weights w(x,y)=w(y,x), zero on absent edges. Define the weighted graph Laplacian Lf(x)=Σ_y w(x,y)(f(y)−f(x)). Let β≥0, B=−L+βL², Q=2I−B. The fully discrete recurrence is u[t+1]=Qu[t]−u[t−1]+f[t+1]. A unit impulse is injected at t=0 with zero earlier states. Set R₀=I, R₁=Q, Rₜ₊₂=QRₜ₊₁−Rₜ and K(s,r,t)=⟨e_r,Rₜe_s⟩ for t≥0 (zero for t<0). Sources, receivers, horizon H>0, operator, boundary, excitation and readout are fixed.

A weighted graph automorphism M preserves edges and weights, so Q commutes with M and K(Ms,Mr,t)=K(s,r,t). Reciprocity K(s,r,t)=K(r,s,t) holds under self-adjointness and matching excitation/readout; it is not assumed for arbitrary discretizations. Use only equivalences whose prerequisites are verified.

Let d_G(s,r) be the shortest hop distance over positive-weight edges (∞ if disconnected), the stencil-radius upper bound ρ=1 for β=0 and ρ=2 for β>0, and a_H(s,r)=min(H,ceil(d_G(s,r)/ρ)); set a_H=H for disconnected pairs. Locality guarantees K(s,r,t)=0 for 0≤t<a_H. This is a lower bound on discrete support, **not** physical arrival time or an amplitude threshold.

Let q(p) represent pair p=(s,r) under verified symmetries/reciprocity. These preserve response and distance. Store each representative's a_H and coefficients for a_H≤t<H; decode missing samples as zero. Quotient and support restriction commute in the ideal mathematical model. For independent events with source s_e, nonnegative integer delay d_e and gain g_e, Y(r,t)=Σ_e g_e K(s_e,r,t−d_e). Shared responses do not synchronize independent physical sources. Floating-point calculations may differ by rounding.

With Λ=2 max_x Σ_y w(x,y), Λ+βΛ²<4 is a sufficient spectral condition for oscillatory nonzero homogeneous modes. It does not guarantee bounded amplitudes for arbitrary excitation or indefinite duration. A nonuniform diagonal multiplier of an unweighted Laplacian is a different model; reciprocity must be verified.

## 3. Common operation system
At the mathematical-contract level (not all operations are implemented):
- Restrict fixed contracts to subsets of observation pairs or a shorter horizon.
- Refine (split) response classes; merge only under valid equivalence and support conditions.
- Remove strict initial zeros; skip disconnected or horizon-inactive representatives; decode delayed, scaled responses by linear superposition.

## 4. Method catalog
[CQWS-001](METHOD-CATALOG.md) is the first registered method. Other operations or algorithms can be appended as separate records without changing the common contract; no additional method is claimed as verified.

- Estimate total time P+Nq×Qtime (precomputation plus expected query count times query cost) to select direct simulation, dense cache, support restriction, quotient, or their composition under a logical cache-byte budget. This is heuristic, not an optimality guarantee.

Logical bytes count stored coefficients and indices, not peak RAM, shared medium, allocator, scratch arrays or output. A cache contract is process-local and invalidated by changes to model, points or horizon. Nonfinite observations are invalid; the v0.5 policy prototype rejects them (v0.4 does not). Extreme finite input can produce different success/error outcomes between floating-point algorithms because intermediate arithmetic differs; equivalence claims are limited to the tested normal ranges. Persistent caches and arbitrary time-varying media are not implemented.

## 5. Verified scope and evidence
Separate research experiments, not one production solver. v0.4: 104×80 grid, 32 sources × 8 receivers, H=180; two processes × five measurements. Symmetric case: 32→4 forward solves, median precomputation 78.16→9.94 ms, stored waveform 368.640→112.128 kB plus indices. H=60: 122.880→1.832 kB plus 6.176 kB indices. All-disconnected cases require no solve. Full-field output favored direct calculation. Maximum observed absolute error across these cases was below 1.70×10⁻¹⁵.

v0.5 independent reviews:
- Lean 4: 44 general theorem declarations, 14 finite-example declarations and 3 decided examples, no sorryAx. Exact integer/algebraic conditions, not formal verification of Rust or IEEE-754.
- Weighted 76×48 graph, 8 sources × 4 receivers, 180 steps. Symmetric heterogeneous case: 8→2 solves, 46,080→15,552 waveform bytes; asymmetric: 8→4 solves with reciprocity only. Maximum observation error ≤1.39×10⁻¹⁶ in tested cases. Reflection, transmission, off-axis diffraction and discrete dispersion were tested in the model, not against real-world data.
- Independent dense rational-matrix reference: 2,688 Rust values, 770 strict zero prefixes/disconnected samples, maximum absolute error ≈1.15×10⁻¹⁵.
- Policy review: 10 Rust tests; 8 conditions × 5 repetitions × 2 processes. In run 2 (median of five repetitions), for 20 queries at H=60, end-to-end time 5.671→5.009 ms. A single direct query slowed (2.411→2.548 ms). Run 1 was 5.610→5.274 ms and 2.433→2.505 ms, respectively. Logical cache 8,008 B corresponded to 12,176 B of owned reserved storage, excluding allocator, scratch, shared model and outputs.

- Additional 1D homogeneous wave convergence test (β=0 only): at fixed physical time, Neumann boundary L2 error 9.225×10⁻⁴→1.423×10⁻⁵ and periodic boundary 2.268×10⁻³→2.826×10⁻⁵ from N=32→256, with near-second-order convergence on fine grids. This is not validation of heterogeneous/dispersive/hazard models.

- Further independent rational audit: 8-vertex weighted graph, 3 automorphisms, 64 distance/component certificates, 1,536 coefficients and 192 event observations matched exactly; 758 provable zero prefix entries. Randomized/boundary stress: 15 Rust tests, fixed-seed 40 cases, 184 valid comparisons, 536 gate/contract rejections, maximum absolute error 2.22×10⁻¹⁵. Extreme finite gains can cause method-dependent rejection; no universal IEEE-754 equivalence is claimed.

Measurements on Apple M4 Pro; no universal speedup or hardware RAM bound.

## 6. Research applications and limits
See [research directions](APPLICATIONS.ja.md) (Japanese).

A separate finite game application candidate and measured limits are documented in [WSG-APP-FP-001](applications/finite-pattern-sharing/README.md); this does not validate any safety-critical or physical model.
Public-benefit research, especially disaster risk reduction, is a priority. These are research questions, not authorizations for safety-critical use.
- **Seismic waves:** repeated source scenarios or inversion at fixed stations. Compare with established Green-function databases; validate vector/elastic models, heterogeneous media, boundaries and real observations.
- **Tsunamis and water waves:** repeated far-field linear scenarios at fixed offshore/tide-gauge points. Compare with existing tsunami response databases. Nonlinear inundation, breaking waves, bottom friction, moving shorelines and real bathymetry need separate validation. **Not for earthquake prediction, tsunami warning, evacuation or emergency decisions.**
- **Acoustics/VR:** fixed room impulse responses and sparse listener observations. Compare existing reciprocal acoustic propagation; validate 3D, absorption, directionality, dynamic geometry and psychoacoustics.
- **Optics:** fixed optical systems, diffraction, repeated complex-amplitude responses and microscopy. Green-dyadic and transmission-matrix reuse already exists. Vector Maxwell equations, polarization, boundaries and dispersion require distinct validation. Superpose complex fields before obtaining intensity. Steady frequency-domain Green functions have no direct time-prefix removal without a time-domain model.

## 7. Related work
Examples of primary research, not an exhaustive novelty/patent search:
- [Hammond et al. (2011)](https://arxiv.org/abs/0912.3848): locality of powers of graph Laplacians.
- [Raghuvanshi et al. (2010)](https://doi.org/10.1145/1778765.1778805) and [Raghuvanshi & Snyder (2014)](https://www.microsoft.com/en-us/research/publication/parametric-wave-field-coding-precomputed-sound-propagation/): acoustic precomputation, reciprocity and compression.
- [Source location (2016)](https://doi.org/10.1002/2016JB012814), [OpenSWPC (2017)](https://doi.org/10.1186/s40623-017-0687-2), [Instaseis (2015)](https://doi.org/10.5194/se-6-701-2015), [Pyrocko GF (2019)](https://doi.org/10.5194/se-10-1921-2019): reciprocal/reusable seismic wave responses.
- NOAA [Propagation Database](https://nctr.pmel.noaa.gov/propagation-database.html), [Shimozono (2021)](https://doi.org/10.5194/nhess-21-2093-2021), [Androsov et al. (2024)](https://doi.org/10.5194/nhess-24-1635-2024): tsunami response methods, nonlinear limitations.
- [pyGDM (2018)](https://arxiv.org/abs/1802.04071), [Popoff et al. (2010)](https://arxiv.org/abs/0910.5436): optical propagator and transmission-matrix reuse.

The contribution under investigation is the engineering composition of checked equivalences, causal support and conditional resource selection, with reproducible counterexamples and benchmarks. Prior techniques themselves are not claimed as inventions of WSG.

## 8. Reproduce
Rust 1.101.0, Lean 4.19.0, Python 3, standard library only. Run within each subdirectory:
- prototype-v0.4-composed-support: cargo test --offline; cargo run --release --offline; cargo run --release --offline -- --policy.
- review-v0.5-math: lean -o GraphFoundations.olean GraphFoundations.lean; LEAN_PATH=. lean FiniteExample.lean.
- review-v0.5-physics: cargo run --release --offline.
- review-v0.5-policy: cargo test --offline; cargo run --release --offline.
- review-v0.5-oracle: cargo run --release --offline > results/rust.tsv; python3 oracle.py.

- review-v0.5-convergence: cargo run --release --offline.
- review-v0.5-definition-audit: python3 audit_weighted.py.
- review-v0.5-policy-stress: cargo test --offline.

See [full definition](review-v0.5-definition/DEFINITION.ja.md), [physics review](review-v0.5-physics/README.ja.md), [mathematics review](review-v0.5-math/README.ja.md), [policy audit](review-v0.5-policy/AUDIT.ja.md).

## 9. Release status
Public research record; original software and associated documentation are available under the MIT License. No disaster-management authorization, endorsement, validation on real hazard data, or patentability claim. Language selection is informed by international research cooperation, not by any partnership or endorsement of WSG by the cited institutions.

</details>
