# Illustrated guide / 図解資料

Five original bilingual PNG pairs, for the publicly released finite-model Wave-Sharing Geometry research. All diagrams are explanatory schematics and numerical summaries of published records; no external artwork, articles, raw measurements or recordings are reproduced. The labels identify research methods, not claims of novel physical laws or established mathematical novelty.

## Read the figures / 図の見方

1. **Research roadmap / 研究系統**: v1.0 RC1 is the fixed core; v1.1 and v1.2 are separate publicly accessible research branches (not integrated releases); v2.0 is an additive finite-model research package. Tags are fixed historical snapshots.
2. **Finite wave / 有限波**: a schematic one-hop local chain with proven zeros at t=0,1,2, when the source/receiver graph distance is three. Nonzero values are not promised from t=3. Verified weighted automorphisms preserve impulse responses; matching excitation/readout and self-adjointness supply reciprocity. Representatives and support limits permit linear decoding.
3. **Observation contracts / 観測契約**: R is the retained linear coordinate map, S is a new observation map, M is a rebinding map. For a finite linear system a universal exact rebinding S=MR exists iff ker R ⊆ ker S. With componentwise |x|≤b and |Rx−ẑ|≤e, the triangle inequality gives |Sx−Mẑ|≤|M|e+|S−MR|b. This is a mathematical upper bound, not a claim of general floating-point certification. The (1,0)/(0,1) example shows why a retained sum cannot recover either original component. Genuine full-state recovery requires authentic preserved state and committed input replay to succeed. Cost hints, guard checks and recovery may fail; predictions do not certify safety.
4. **Evidence / 実測と限界**: the v0.4 104×80 fixed-grid example, 32 sources × 8 receivers, H=180, 32→4 solves and 78.16→9.94ms median precompute; two processes, five repeats. This does not measure end-to-end speed or general workload performance. v2 final verification: 322 Lean theorem declarations, 201 Rust tests each debug/release, 1,960 independent Fraction scalar checks (756 non-exact, all enclosed), seven boundary-safe refusals. One local-observation frozen comparison shows ~1.69×; broader observations or recovery may favor direct. These are synthetic-model results, not empirical physics, real acoustics, disaster forecasting or a production real-time guarantee. Lean checks abstract conditional statements, not the whole runtime. Independent reviews are AI-assisted checks, not external expert peer review.

5. **Applications / 活用例**: cropped published synthetic examples. The diffraction panel is the narrow slit, B=0, t=80/125/179 of the original 104×80 reference grid; red/blue is signed amplitude and black is wall. The ripple panel is the actual Metal image at t=80, direct / shared / 16× absolute RGB difference. The original 128×128 periodic grid at 96 times reduces logical response-table storage by 42.34% with support compression, not peak memory; direct is faster in sequential playback. The game-hearing panel crops the three grid views of scenario 0 at t=0/7/14. The full synthetic demo compared 135 scalar observations across three scenarios to direct computation. The classification uses an arbitrary threshold, not real sound or human hearing, and initial full rank means no speed claim. The case-specific images are not a single simulation.

## Public source records / 公開済みの出典

- [v1.0 RC1, Japanese README](https://github.com/sejiseji/wave-sharing-geometry/blob/c3b4bb51596895156208d97b346581e0e7a82ddd/README.ja.md), sections 2 and 5, [method catalog](https://github.com/sejiseji/wave-sharing-geometry/blob/c3b4bb51596895156208d97b346581e0e7a82ddd/METHOD-CATALOG.ja.md).
- [v1.1 research method candidates](https://github.com/sejiseji/wave-sharing-geometry/blob/c29d1784e57461d1fa54f350f7a83c3f31bd1129/overnight-v1.1/METHOD-CANDIDATES.ja.md), [summary](https://github.com/sejiseji/wave-sharing-geometry/blob/c29d1784e57461d1fa54f350f7a83c3f31bd1129/overnight-v1.1/OVERNIGHT-SUMMARY.ja.md).
- [v1.2 morning research](https://github.com/sejiseji/wave-sharing-geometry/blob/192017d7bef0f7805d0757f126df8b67405f7a03/morning-v1.2/README.ja.md).
- [v2.0 README](https://github.com/sejiseji/wave-sharing-geometry/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/research-v2.0/README.ja.md), sections 2–6; [semantic contracts](https://github.com/sejiseji/wave-sharing-geometry/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/research-v2.0/docs/SEMANTIC-CONTRACTS.ja.md); [prior research references](https://github.com/sejiseji/wave-sharing-geometry/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/research-v2.0/docs/REFERENCES.md). The prior literature includes graph Laplacian locality, Green-function reuse, reciprocity, state-space equivalence/reduction, checkpointing, and online optimization; WSG connects established concepts through testable observation contracts.

## Original computation-image inputs / 元の実計算画像

The three byte-identical source PNGs are stored in [sources](sources/) so the guide reproduces offline. They are original synthetic-project images, not externally sourced illustrations or measured audio/data; see [project notice](../../NOTICE.md). Concept and direction: Sage (sejiseji); AI-assisted implementation. MIT covers original examples as specified in that notice. Attribution and versioned origins:

- [Diffraction PNG](https://github.com/sejiseji/wave-sharing-geometry/blob/c3b4bb51596895156208d97b346581e0e7a82ddd/prototype-v0.2-diffraction/results/diffraction.png) and [README](https://github.com/sejiseji/wave-sharing-geometry/blob/c3b4bb51596895156208d97b346581e0e7a82ddd/prototype-v0.2-diffraction/README.ja.md).
- [Ripple comparison PNG](https://github.com/sejiseji/wave-sharing-geometry/blob/c29d1784e57461d1fa54f350f7a83c3f31bd1129/overnight-v1.1/shader-wave/results/ripple-comparison.png) and [README](https://github.com/sejiseji/wave-sharing-geometry/blob/c29d1784e57461d1fa54f350f7a83c3f31bd1129/overnight-v1.1/shader-wave/README.ja.md).
- [Hearing demo PNG](https://github.com/sejiseji/wave-sharing-geometry/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/research-v2.0/demo/results/hearing-explained.ja.png) and [README](https://github.com/sejiseji/wave-sharing-geometry/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/research-v2.0/demo/README.ja.md).

The diagrams are cropped and resized only, with independent captions and no changes to the underlying computational data.

## Reproduce

From repository root, on macOS with Swift and AppKit:

    mkdir -p docs/media
    swift docs/media/MakeGuide.swift "$PWD/docs/media"

The explanatory figures do not modify model code, calibration, tests, published data, or the tag snapshots. Numbers are transcribed from the cited public records, not fresh benchmark measurements.
