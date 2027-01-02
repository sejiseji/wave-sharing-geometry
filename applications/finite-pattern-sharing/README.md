# WSG-APP-FP-001: Finite pattern, basis and activity-state sharing

[日本語](README.ja.md) · [WSG core](../../README.md) · [Measured evidence](measured-evidence.json) · [Synthetic reproduction](reproduce.py)

**Conclusion: even a moving wave can avoid repeated evaluation by selecting from finite signal patterns, separating spatial bases from temporal coefficients, and identifying dormant states. The required observations can be preserved under specified conditions; reduced evaluation counts do not imply whole-game acceleration.**

| Check | Result and decision |
|---|---|
| Wave-front basis factorization | 311,040 values; maximum difference 8.89×10⁻¹⁵ m. C kernel only, 40.69→2.60 µs/tick, not whole-game speed |
| Finite phase bank (exact variant) | Corresponding actual GPU-rendered PNGs were byte-identical across eight capture times × six runs (including the separate residual-foam comparison); finite signal lookup, GPU speed unconfirmed |
| Residual-foam dormancy/restart (exact variant) | State check over 7,200 frames and 4,597,200 candidate-ticks; 1,627,731 front reads skipped; local CPU p50 about 11–18% lower |
| Phase×position atlas (approximate variant) | Maximum numerical difference 0.531 mm, analytical bound 0.667 mm. Unguarded contact-decision and pixel differences observed; not adopted |
| Rain events, wave field, motion and sound | Fixed-grid linear finite check is equivalent; a moving local grid is a distinct contract. Equal fields do not imply equal event IDs or stereo observations |

This is not a replacement or generalization of the established **[fixed linear CQWS model](../../release-v1.0-candidate/README.md)**. It organizes the known sine addition identity, interpolation, state-transition conditions and linear superposition as separate application candidates under an observation contract. No new physics, machine-checked Lean claim, universal IEEE-754 equivalence, hydrodynamic, perceived sound-quality or real-time guarantee is made. Private game measurements and a shareable synthetic reproduction are distinguished.

## 1. What is shared and what is retained?

```text
Independent events / clock / geometry / boundary / parameters
             │ Observation contract and invalidation
             ├─ Finite phase key → common signal value
             ├─ Fixed spatial basis × per-train temporal coefficients → crest
             ├─ Dormant / waiting / restart → only required reads and updates
             ├─ Bounded table → continuous output / direct near thresholds
             └─ Shared linear grid → local observations / individual visual/audio events
                       │
                 Check observations first
                       │
              Local CPU/GPU, transfers, storage and whole frame cost
```

Let the application contract C fix state transitions, finite histories and clock, positions and boundary, independent event IDs, named observations, arithmetic, error and decision rules, and resource limits. Compare direct reference D_C and candidate R_C with the same inputs, clock and observation set.

- **Exact:** derive conditions for equality of specified observations and required next states in ideal arithmetic. Finiteness, rounding and measured discrepancies are separate numerical checks.
- **Approximate:** retain error bounds and domains for continuous observations, with a separate contract for discontinuous decisions and branches.
- **Distributional:** preserve only the specified conditional law. This is not permission to discard individual continuous event locations, visible particles, same-seed values or per-ear observations.
- Changes to geometry, clock, coefficients, readouts, gates or policies require reevaluation of keys, bases, caches and error allowances. Independent sources and trains must not be synchronized without justification.

## 2. Finite choice bank (exact formula reuse)

Suppose a signal depends on a location only through finite key k and time argument τ, and is evaluated as F(k,τ). With the same key, time, relevant coefficients and arithmetic rules, the ideal value is identical. Prepare B_τ[k]=F(k,τ) per time argument. Each observation keeps its own key and decodes by lookup. Keeping the original local weights and interpolation also preserves their operations. This does not replace different trains' time arguments by a common clock.

In one implementation, nonnegative integer label id and lane select slot=(17id+3 floor(id/4)+7lane) mod 4. With θ=slot×1.570796, F=.68 sin(τ+θ)+.32 sin(.53τ+1.4θ). There are seven time arguments: three for water, reflection and foam, plus four wave trains. Four values per argument were evaluated by the same formula in the vertex stage of a tiny water mesh and sent as flat varyings to the fragment stage. Original labels, phase choices, spatial interpolation and drawing branches remained.

Conditions: all vertices evaluate the bank with the same clock and uniform coefficients; fragments refer to the same keys and time arguments; independent observation dependencies are retained. Hardware-independent floating-point identity across shader stages is not proven.

## 3. Spatial basis and temporal coefficients (exact variant)

For spatial position x, continuous phase φ, and independent train r, suppose the relevant component has the form

```
F_r(x,t) = d_r(t) + Σ_i g_ri(t) sin(A_ri(x) + b_ri φ_r(t))
sin(A+bφ) = sin(A) cos(bφ) + cos(A) sin(bφ)
```

Then store sin(A), cos(A) per fixed location and compute g cos(bφ), g sin(bφ) per train/time; the ideal values agree. A(x) may contain nonlinear position-only terms. If A depends on moving geometry or another changing state, re-evaluate it or introduce a distinct key. Six terms give twelve basis functions per location. Keep the individual train offset, gain, phase, shore correction, foam and contact state independent. If any b is noninteger, blanket reduction of φ modulo 2π is not an equivalence.

This is the sine addition identity, not a new wave equation. The changed operation order can cause rounding differences. Selection depends on fixed-location reuse, time/train counts, accuracy and preparation storage.

**Measured:** a C-only wave-front kernel, excluding edge correction, rendering and contact: 4 trains × 432 locations × 180 ticks = 311,040 values. Basis 165,888 bytes, setup 0.205 ms, direct 40.69→shared 2.60 µs/tick, maximum difference 8.89×10⁻¹⁵ m. At 4,096 locations: 405.81→15.22 µs. These are local kernel measurements, not an implementation of the same C kernel in the full game.

## 4. Bounded interpolation and threshold counterexample (approximate variant)

For a C² scalar function f linearly interpolated at spacing h, within an interval including its endpoints,

```
|f - I_h f| ≤ (h²/8) sup |f''|
```

For two-axis bilinear interpolation, the bounds for x and φ add because each linear interpolation is a convex combination and does not increase the sup norm. Node quantization contributes at most the maximum vertex error by the same convexity. Include bounds on gains and gates in subsequent composition. This bounds real interpolation and the specified node quantization, not additional GPU coordinate, sampler and float32 rounding errors; those would need outward certification.

- The phase range [-0.8,7] sampled at 128 nodes gave error at most 0.139 mm (bound 0.143 mm); a 4,096-node strip over x∈[-47.5,20] m gave maximum 0.386 mm (bound 0.394 mm).
- An atlas of 4 trains × 128 phase nodes × 4,096 positions × RG16F (8 MiB) gave maximum error 0.531 mm over 808,000 values (composed bound 0.667 mm). Do not interpolate across train boundaries or extrapolate outside the domain (fall back to direct).
- **Counterexample:** 61,500 contact decisions deliberately sampled near a threshold using the position-strip approximation gave 379 unguarded mismatches. A margin of 0.866 mm, including the composed contact function's Lipschitz factor, routed 9,019 decisions to direct evaluation; no disagreements remained outside that margin. This is a threshold stress test, not an estimate of ordinary gameplay frequency.

In general, if direct decision function G and approximate Ĝ satisfy |G−Ĝ|≤ε_G, sign is preserved when |Ĝ|>ε_G. When |Ĝ|≤ε_G (including equality), evaluate the original formula or reject the decision as unresolved. A crest-position error bound alone cannot certify the entire contact decision. Small errors can change discontinuous branches, so a rendering approximation is not automatically usable for gameplay logic.

An isolated in-game comparison kept CPU contact on the original formula. Over 425 frames × A/B/B/A, trajectories and update counts agreed, and eight images matched within each method; between methods, 36,013 of 5,045,760 pixels (0.714%) changed, 617 by at least two levels, with a maximum difference of 93/255. Low-view wall-time p50 tended to improve from A 11.07/10.44 ms to B 8.86/8.39 ms. Direct GPU timing was unavailable; additional memory was 8 MiB and visible output was not identical. The approximate variant was not adopted; exact candidates were preferred.

## 5. Dormancy and restart of a state transition (exact variant)

Separate the transition U, which produces the next state and observations, from the pure wave-front read F. It is legal to omit F only if a predicate P(s,t) ensures that independently of the value of F, the following transition makes no required state change, observation, order change or side effect. All other states follow the direct computation. Apply restart and invalidation before evaluating dormancy. This preserves next state and observations at each tick, and hence finite history by induction from the same initial state. It does not prove perpetual dormancy, and is not CQWS's causal zero-prefix restriction for a fixed linear response.

The residual-foam example shares each train's cycle restart decision and common layout term. **After** restart handling, omit front evaluation only for a candidate that is locked, past its waiting interval (t>wait_until), and expired (t−born≥life). Pending births, visible residuals, and restarting trains retain the original path. Preserve threshold equalities and operation order.

Game comparison skipped 83,071 evaluations out of 297,925 candidate-ticks (27.9%). A separate headless state check of four layout/extra-foam conditions × 1,800 frames = 7,200 skipped 1,627,731 out of 4,597,200 (35.4%) with identical state and counters. Alternating local p50 pairs were 1.042→.874, .620→.554, .885→.726, .751→.632 ms. Headless MultiMesh buffers were empty, so this does not verify long-duration rendered image equality. Native-render evidence is separate below. The synthetic counterexample shows why skipping before restart is unsafe.

## 6. Shared rain events, finite wave field and boundary

On the same fixed grid, clock, boundary, fixed coefficients and zero initial state, a linear damped recurrence with rain input I[n],

```
H[n+1] = (2−γ) H[n] − (1−γ) H[n−1] + λ Δ_B H[n] + I[n]
```

gives equal summed independent responses and a single field driven by the summed inputs, by induction using linearity. For nonzero initial state, include its response only once. Do not arbitrarily round space or time. Bilinear spatial deposition uses weights summing to one, retaining (event ID, tick, continuous position, strength) in addition to grid inputs. Height, finite slope and time differences are linear observations; the same linear damped local response can also be composed. Normal normalization, saturation, collision, differing observation coefficients and nonlinear hydrodynamics have separate conditions.

An independent synthetic finite audit matched 480 rational values exactly; eight float64 cases checked 441,276 heights, maximum difference 3.054×10⁻¹⁶ and maximum observation error 2.221×10⁻¹⁶. Counterexamples cover different boundaries, coefficients, saturation, rounded position/time and different local-oscillator coefficients. Two drops can deposit the same bilinear input as one drop while visible counts differ; a synthetic two-output delay/gain observation differed by up to 0.275294 (dimensionless, not empirical acoustics). Retain the individual events needed by their sound observations.

For 80 drops × 31×37 grid × 96 ticks, the per-drop full-grid reference used 8,808,960 updates, versus 110,112 for both aggregated and ordinary sparse-injection single-field methods. **The ordinary single field already has the same O(TNM+E) structure; this is not evidence of a new faster wave solver.** Distribution sharing for stochastic background sound is a separate contract about independence, matching conditional basis, routing, etc., not a replacement for individually visible drops or equality of PCM.

The native implementation uses a 64×30 local grid at 60 Hz, shifts it by integer columns, carries overlapping cells forward, and rejects events outside the window. Equivalence to a fixed full-domain model is not claimed. **Overlap alone is not sufficient for equality.** A separate finite check uses shared history, boundary and inputs on the dependency cone as a sufficient condition and includes a counterexample: [moving-window contract](../../reproduction/moving-window-contract/README.md).

## 7. Separate implementation evidence and cost

A private authored Godot 4.8 coastal prototype on Apple M4 Pro, GL Compatibility, 1,168×540, fixed simulation ticks 60 Hz, VSync off. Each of six runs used 425 measured frames in A/R/S/S/R/A order (A=direct, R=residual state only, S=finite phase bank only). Movement coordinates, camera, draw calls, primitives and update counts matched at every recorded tick across runs. Eight corresponding PNGs were byte-identical across all six runs. This is a finite observation set.

| Method (two runs each) | Whole-frame interval p50 / p95 (ms) | Residual CPU p50 / p95 (ms) |
|---|---|---|
| A | 10.32/17.00, 8.81/18.08 | 1.21/2.92, 1.17/3.06 |
| R | 7.31/13.40, 8.75/16.36 | .98/2.40, 1.05/2.48 |
| S | 8.36/16.66, 8.63/16.98 | 1.20/2.63, 1.19/2.88 |

R reduced local CPU cost while retaining observed equivalence. S moved signal evaluation to finite choice, but whole-frame variation and unavailable direct GPU times prevent a confirmed speedup. Rendering clocks were synchronized for reproduction; PNG-save time was excluded from the following frame interval. These fixed-tick wall times do not guarantee real-time displayed FPS. In the low view, median draw calls were 640 and median primitives 2,500,820. In contrast, the sea surface had just eight triangles, and town assets comprised 97.1% of 1,902,622 nominal scene triangles (distinct from actual render-pass work). Other dominant costs must not be hidden.

Both exact variants were later integrated into the author's native game rain prototype. A 49.618-second real-input run included 1,865 ticks of continuous rain at a checkpoint, stopping, restarting and scene changes, with 1,489 captured images. At 172 rain-state samples, generated=landed+pending+rejected, and landed=individual sound onsets. CoreAudio 48 kHz internal bus capture recorded 2,264,576 rain frames and 2,348,544 master frames; capture-ring loss and individual onset rejection were zero. The local rain-update mean was about 0.601 ms. This is not a whole-game acceleration comparison. Exact wall-clock audiovisual synchronization, physical speaker continuity, other devices and full-domain hydrodynamics were not verified.

Cost selection follows validity. Estimate preparation P_m and per-tick basis/phase/reconstruction/state/exception/invalidation/transfer costs and logical storage for candidate m, retaining direct evaluation as a legal option. Accelerating a small formula or reducing triangle count does not imply an improvement in a frame involving CPU, GPU, transfers, memory, fragment work and other application logic. Alternate measurement order; record median, tails, maxima, images/output and counterexamples separately. Do not simply add overlapping or nested timings.

## 8. Evidence, falsification and reproduction

- [Anonymized numerical summary and fingerprints of source records](measured-evidence.json): no game assets, project name or personal paths. The private full-game experiment is not distributed, so independent reproduction of its complete benchmark is not provided.
- [Independent synthetic reproduction](reproduce.py) and [synthetic numerical results](synthetic-results.json). Python 3.8+, standard library only. Run `python3 reproduce.py` here. Artificial coefficients check 71,981 finite bank values, 12,928 basis values, 5,000 approximation values and 15,000 decisions, 19,440 dormant-state candidate-ticks, and 600 rational rain-field values plus 20 local observations. These are not the native game measurements.
- [Independent moving-window reproduction and boundary counterexample](../../reproduction/moving-window-contract/README.md).
- Prior work context: [references in WSG core](../../README.md). No novelty is claimed for sine addition, interpolation, linear superposition or finite-state optimization.

**Acceptance criterion:** state equality or a bounded error first, then test invalidation and counterexamples, then assess resources under the same observations. Do not extrapolate equal images, equal fields or fewer local evaluations unconditionally to physics, contact, sound or whole-application performance.
