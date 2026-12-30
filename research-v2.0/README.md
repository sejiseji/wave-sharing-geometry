# Wave Sharing Geometry v2.0 — finite-model research edition

WSG studies when computations for specified observations of a fixed discrete linear model can be shared, retained, reconstructed, or approximated with certified error. It is not a new physical wave law. This research package includes Rust prototypes, Lean 4.19 abstract proofs, independent oracles, counterexamples, and reproducible limited synthetic benchmarks.

Read [Japanese specification](README.ja.md), [semantic contracts](docs/SEMANTIC-CONTRACTS.ja.md), individual crate READMEs, and independent review reports. Offline verification: run `./verify-v2.sh` with Rust/Cargo, Lean 4.19 and Python 3 in PATH. Published as an additive research edition on December 29, 2026; the v1 research candidate is preserved. Original code, documentation and synthetic examples are [MIT licensed](../LICENSE), subject to [the project notice](../NOTICE.md). Independent reviews are AI-assisted checks, not external expert peer review or institutional endorsement. This candidate does not establish real-time deadlines, peak memory caps, empirical physical fidelity, arbitrary future dynamics, or universal speedup.

**[Illustrations and all experiment videos (GitHub Pages)](https://sejiseji.github.io/wave-sharing-geometry/index.en.html)**.

<a href="https://sejiseji.github.io/wave-sharing-geometry/index.en.html#video-ripple-direct-vs-shared"><img src="https://raw.githubusercontent.com/sejiseji/wave-sharing-geometry/main/docs/videos/ripple-loop.gif" alt="Four-second actual GPU loop preview: direct calculation left, shared calculation right" width="640"></a>

**[▶ Watch the ripple comparison (GitHub Pages)](https://sejiseji.github.io/wave-sharing-geometry/index.en.html#video-ripple-direct-vs-shared)**

Four-second looping GIF sampled at 8fps from the published Metal ripple video. Left: direct; right: shared. 128×128 periodic grid; silent. Click for the original MP4 player.

Previously published synthetic clips (silent):
- [Ripple (direct/shared)](https://sejiseji.github.io/wave-sharing-geometry/index.en.html#video-ripple-direct-vs-shared) / [Published MP4](https://github.com/sejiseji/wave-sharing-geometry/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/overnight-v1.1/shader-wave/results/ripple-direct-vs-shared.mp4)
- [Ripple only: 64kbps](https://sejiseji.github.io/wave-sharing-geometry/index.en.html#video-reference-h264-64000) / [Published MP4](https://github.com/sejiseji/wave-sharing-geometry/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/overnight-v1.1/visual-encoding/results/reference-h264-64000.mp4)
- [Ripple only: 256kbps](https://sejiseji.github.io/wave-sharing-geometry/index.en.html#video-reference-h264-256000) / [Published MP4](https://github.com/sejiseji/wave-sharing-geometry/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/overnight-v1.1/visual-encoding/results/reference-h264-256000.mp4)
- [Out-of-model overlay: 64kbps](https://sejiseji.github.io/wave-sharing-geometry/index.en.html#video-overlay-h264-64000) / [Published MP4](https://github.com/sejiseji/wave-sharing-geometry/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/overnight-v1.1/visual-encoding/results/overlay-h264-64000.mp4)
- [Out-of-model overlay: 256kbps](https://sejiseji.github.io/wave-sharing-geometry/index.en.html#video-overlay-h264-256000) / [Published MP4](https://github.com/sejiseji/wave-sharing-geometry/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/overnight-v1.1/visual-encoding/results/overlay-h264-256000.mp4)

These are earlier independent research clips, not real-game validation of v2.0.

## Illustrated guide

<img src="../docs/media/05-applications-en.png" alt="Research examples: finite-grid diffraction, actual GPU ripples, and synthetic hearing classification. Not empirical physics or real-game validation." width="720">

Research examples: finite-grid diffraction, actual GPU ripples, and synthetic hearing classification. Not empirical physics or real-game validation.

![Wave-Sharing Geometry roadmap](../docs/media/01-roadmap-en.png)

- [Research roadmap](../docs/media/01-roadmap-en.png)
- [Finite wave and response reuse](../docs/media/02-finite-en.png)
- [Observation contracts, approximation, recovery](../docs/media/03-contract-en.png)
- [Evidence and limits](../docs/media/04-evidence-en.png)
- [Applications and reproducible scope](../docs/media/05-applications-en.png)
- [Sources and reproduction](../docs/media/README.md)
