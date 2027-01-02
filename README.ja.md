# 波共有幾何 (Wave-Sharing Geometry, WSG)

固定された有限・線形の波動モデルで、必要な観測だけを同じ結果または保証された誤差の範囲で共有・復元する研究枠組みです。従来の物理法則を置き換えるものではありません。

**[図解・動画を見る（GitHub Pages）](https://sejiseji.github.io/wave-sharing-geometry/)** · [English](README.md)

<a href="https://sejiseji.github.io/wave-sharing-geometry/#video-ripple-direct-vs-shared"><img src="docs/videos/ripple-loop.gif" alt="実GPU描画の4秒ループGIF：左が直接計算、右が共有計算" width="640"></a>

**[▶ 波紋の比較動画を再生（GitHub Pages）](https://sejiseji.github.io/wave-sharing-geometry/#video-ripple-direct-vs-shared)**

公開済みMetal波紋映像の4秒ループGIF（8fpsの短縮プレビュー）。左は直接、右は共有。128×128周期格子・無音。画像クリックで元MP4のプレイヤーへ。

<!-- research-presentation-summary -->

## 研究の要点

**固定された有限線形モデルで、必要な観測を共有して復元する。**

| 確認したこと・限界 | 内容 |
|---|---|
| 証左・条件 | 人工の固定対称格子で計算回数32→4の例。v2.0は独立有理数照合1,960値（非厳密756、全て保証内）。 [固定版の証左](https://github.com/sejiseji/wave-sharing-geometry/tree/v2.0-research/research-v2.0/final-verification) |
| 適用限界 | 全場・単発では直接法が有利な場合もある。新物理法則、災害予測、実時間性能の保証ではない。 |

[![共有計算の概念図](docs/presentation/overview-ja.svg)](https://sejiseji.github.io/wave-sharing-geometry/index.html#research-model)

*概念図：共有の成立条件と近似誤差の保証を明示し、必要な観測だけを復元する。*

[図と動画を読む](https://sejiseji.github.io/wave-sharing-geometry/index.html#videos) · [検証と限界](https://sejiseji.github.io/wave-sharing-geometry/index.html#evidence) · [定義と構成](https://sejiseji.github.io/wave-sharing-geometry/index.html#guide)

[資料設計の方針・参考資料](docs/PRESENTATION-DESIGN.md)


<!-- /research-presentation-summary -->

## 2027-01-03 形式・有限検証の研究補足

[選択済みLean資料の一括再現・ソースハッシュ・公理監査](formal/verification-20270103/README.ja.md)。

**商閉包の形式補足：** [Lean 12定理宣言・符号付きクラス和署名の必要十分条件と反例](formal/quotient-closure-20270103/README.ja.md)。

**形式検証の補強（2027-01-03）：** [同一誤差源の符号付き逆伝播、Lean20定理・反例](formal/correlated-observation-20270103/README.ja.md)。既知の有限・時変線形遷移の観測誤差上界を条件付きで検査。速度優位は未検証。

## 実装からのフィードバック：条件付き有限パターン共有

著者環境の非公開海岸ゲームで、有限位相bank、位置と時刻の基底分離、休止状態の安全な省略、有界参照、雨滴の共通波場と個別視覚・音という別の応用契約を検討しました。CQWSの改訂や新しい物理波動方程式ではありません。

| 結果 | 限界 |
|---|---|
| 残泡：7,200フレームの状態一致、局所CPU p50約11–18%減 | 有限位相bank・残泡は8比較時刻の実描画PNGも一致。GPU高速化は未確証 |
| C波頭：40.69→2.60µs/時刻、有界アトラス0.667mm | 局所計測でありゲームFPSではない。無保護の接触判定と実画素に差が出る |
| 雨の有限波場：Float64高さ441,276値を照合 | 場の同値は個別イベント・音・移動窓の同値ではない |

[応用定義と証左](applications/finite-pattern-sharing/README.ja.md) · [移動窓の境界反例](reproduction/moving-window-contract/README.ja.md) · [人工独立再現コード](applications/finite-pattern-sharing/reproduce.py)

## 実験動画

5本すべて公開済みの人工計算映像（無音、各4秒）。各リンク先で直接再生できます。H.264映像は比較素材であり、一般動画codecや実ゲーム実証ではありません。

| 動画 | 再生 | MP4 |
| --- | --- | --- |
| 波紋（直接／共有） | [Pages](https://sejiseji.github.io/wave-sharing-geometry/#video-ripple-direct-vs-shared) | [MP4](docs/videos/ripple-direct-vs-shared.mp4) |
| 波紋のみ：64kbps | [Pages](https://sejiseji.github.io/wave-sharing-geometry/#video-reference-h264-64000) | [MP4](docs/videos/reference-h264-64000.mp4) |
| 波紋のみ：256kbps | [Pages](https://sejiseji.github.io/wave-sharing-geometry/#video-reference-h264-256000) | [MP4](docs/videos/reference-h264-256000.mp4) |
| モデル外模様：64kbps | [Pages](https://sejiseji.github.io/wave-sharing-geometry/#video-overlay-h264-64000) | [MP4](docs/videos/overlay-h264-64000.mp4) |
| モデル外模様：256kbps | [Pages](https://sejiseji.github.io/wave-sharing-geometry/#video-overlay-h264-256000) | [MP4](docs/videos/overlay-h264-256000.mp4) |

[動画の出典・ハッシュ・形式](docs/videos/PROVENANCE.md)

## 図解と公開版

<img src="docs/media/05-applications-ja.png" alt="活用例：有限格子の回折・実GPU波紋・人工聴覚判定。実物理や実ゲームの検証ではありません。" width="720">

活用例：有限格子の回折・実GPU波紋・人工聴覚判定。実物理や実ゲームの検証ではありません。

![波共有幾何の研究系統](docs/media/01-roadmap-ja.png)

[研究系統](docs/media/01-roadmap-ja.png) · [有限波と応答共有](docs/media/02-finite-ja.png) · [観測契約・近似・復元](docs/media/03-contract-ja.png) · [実測結果と限界](docs/media/04-evidence-ja.png) · [活用例と再現できた範囲](docs/media/05-applications-ja.png) · [出典](docs/media/README.md)

| 版 | 内容・詳細 |
|---|---|
| v1.0 RC1 | [固定・線形・因果商共有](release-v1.0-candidate/README.ja.md) |
| v1.1 | [応答共有の追加研究（別枝）](https://github.com/sejiseji/wave-sharing-geometry/blob/research/overnight-v1.1/overnight-v1.1/README.ja.md) |
| v1.2 | [差分・時変支持・誤差保証（別枝）](https://github.com/sejiseji/wave-sharing-geometry/blob/research/morning-v1.2/morning-v1.2/README.ja.md) |
| v2.0 research | [観測契約・保持・復元・方式選択（別枝）](https://github.com/sejiseji/wave-sharing-geometry/blob/research/v2.0/research-v2.0/README.ja.md) |

v1.0コアを置き換えない追加研究です。固定タグ [v1.0-rc1](https://github.com/sejiseji/wave-sharing-geometry/tree/v1.0-rc1) / [v2.0-research](https://github.com/sejiseji/wave-sharing-geometry/tree/v2.0-research)。

## 定義・検証・再現

- [有限パターンの応用契約（CQWSとは別）](applications/finite-pattern-sharing/README.ja.md)
- [v1.0 形式定義](release-v1.0-candidate/docs/FORMAL-DEFINITION.ja.md)
- [v1.0 個別手法](release-v1.0-candidate/docs/METHOD-CATALOG.ja.md)
- [v1.1 演算候補](https://github.com/sejiseji/wave-sharing-geometry/blob/research/overnight-v1.1/overnight-v1.1/METHOD-CANDIDATES.ja.md)
- [v2 意味論的契約](https://github.com/sejiseji/wave-sharing-geometry/blob/research/v2.0/research-v2.0/docs/SEMANTIC-CONTRACTS.ja.md)
- [v2 最終検証](https://github.com/sejiseji/wave-sharing-geometry/tree/v2.0-research/research-v2.0/final-verification)
- [v2 再現実行](https://github.com/sejiseji/wave-sharing-geometry/blob/v2.0-research/research-v2.0/verify-v2.sh)

v1.0 RC1はRust55テスト・Lean78命題宣言＋有限例3。v2.0研究版の最終検証はRust debug/release各201テスト、Lean322命題宣言、独立照合1,960値。結果は有限モデルの研究条件に限定し、実災害予測・実音響・実時間・一般の高速化を保証しません。AIによる独立検査であり、専門家査読・機関保証ではありません。

[MIT](LICENSE) · [権利の範囲](NOTICE.md) · [発案・AI支援・由来](ORIGIN.ja.md)

<details>
<summary>基礎版の従来詳細・検証記録（展開）</summary>

## 1. 目的
波共有幾何は、有限・固定・線形の離散波動モデルを反復観測するための研究枠組みです。CQWSは、検査済みの対称性・相反性によるインパルス応答の同値化と、因果支持により厳密にゼロと分かる時間係数の除去を合成します。同じ離散模型の結果を維持しつつ、前方計算回数と保存係数数を減らせる条件を検証します。新しい物理法則、数学的新規性、普遍的な高速化、特許性、実災害の予測を主張しません。

Sage (sejiseji) による発案・方向付けとAIによる定式化・実装・検証の経緯は [ORIGIN.ja.md](ORIGIN.ja.md) に記録しています。先行研究を尊重し、引用します。

## 2. 共通定義と観測契約
G=(V,E,w) を有限無向グラフ、w(x,y)=w(y,x) を非負の対称辺重み（辺なしは0）とします。重み付きグラフラプラシアン Lf(x)=Σ_y w(x,y)(f(y)−f(x))、β≥0、B=−L+βL²、Q=2I−B。完全離散更新は u[t+1]=Qu[t]−u[t−1]+f[t+1]、時刻0は零初期値からの単位インパルス注入直後。R₀=I、R₁=Q、Rₜ₊₂=QRₜ₊₁−Rₜ、K(s,r,t)=⟨e_r,Rₜe_s⟩ (t≥0、t<0は0)。波源・受信点・時間幅H>0・演算子・境界・励起・読出しは固定します。

M が辺と重みを保つ自己同型ならQと可換で、K(Ms,Mr,t)=K(s,r,t)。自己随伴性と励起・読出しの対応が成立する場合に相反性 K(s,r,t)=K(r,s,t) が成立します。任意の離散化に相反性を仮定せず、成立条件を検査した変換だけを許します。

d_G(s,r) を正の重み辺による最短ホップ距離（非連結は∞）、到達半径の上界をβ=0でρ=1、β>0でρ=2、a_H(s,r)=min(H,ceil(d_G(s,r)/ρ))、非連結はa_H=Hとします。局所性により0≤t<a_Hで K(s,r,t)=0。これは離散因果支持の下界であり、**物理的な到達時刻や振幅閾値ではありません**。

p=(s,r) を検査済みの対称性・相反性で代表 q(p) に写します。応答と距離は保存されるため、代表ごとにa_Hとa_H≤t<Hの係数だけ記録し、省略項を0として復号します。理想数学モデルでは商と支持制限は可換。独立イベントの波源s_e、非負整数遅延d_e、利得g_eに対し Y(r,t)=Σ_e g_e K(s_e,r,t−d_e)。応答共有は独立した波源の同期を意味しません。浮動小数点では丸め誤差があり得ます。

Λ=2 max_x Σ_y w(x,y) としたΛ+βΛ²<4は、非零同次モードの振動性を保証する十分なスペクトル条件です。任意励起・長時間での振幅有界性を保証しません。非一様な対角係数を重みなしラプラシアンに掛ける方式は別モデルなので、相反性を別途検査します。

## 3. 共通演算体系
以下は数学的契約の演算で、すべてが実装済みではありません。
- 固定契約を観測ペアの部分集合または短い時間幅へ制限。
- 応答クラスを細分化。等価性・支持の条件を満たす場合のみ共有。
- 厳密な先頭ゼロを除去し、非連結/時間幅内到達不能の代表計算を省略。遅延・利得・線形和で復号。

## 4. 個別手法カタログ
[CQWS-001](METHOD-CATALOG.ja.md) が第一の登録手法です。共通定義を変更せず、別の演算概念・アルゴリズムを個別記録として追加できます。現時点で他の手法を検証済みとはしません。

- P+Nq×Qtime（前計算＋予定照会回数×照会費用）を推定し、論理キャッシュバイト予算内で直接法・密キャッシュ・支持制限・商・合成を選択。最適性の保証はなく、ヒューリスティックです。

論理バイトは保存係数・索引で、ピークRAM、共有媒質、アロケータ、作業・出力配列を含みません。キャッシュ契約は同一プロセス内で、モデル・点集合・時間幅変更時に失効します。非有限の観測結果は有効とせず、v0.5方式査読実装では拒否します（v0.4には未実装）。極端な有限入力では浮動小数点の中間演算順により方式間で成功/拒否が異なることがあり、数値同等性は検査した通常スケールに限定します。永続キャッシュや任意の時間変動媒質は未実装です。

## 5. 検証済み範囲と結果
複数の独立研究試作であり、単一の本番ソルバーではありません。v0.4：104×80格子、32波源×8受信点、H=180、2プロセス×5回。対称条件で波動計算32→4回、前計算中央値78.16→9.94ms、波形368.640→112.128kB（索引別）。H=60では122.880→1.832kB（索引6.176kB別）。完全非連結はsolve不要。全場では直接法が有利。対象条件の最大観測絶対誤差は1.70×10⁻¹⁵未満。

v0.5の独立査読：
- Lean 4：一般44定理、有限例14定理、decideによる3例の検査、sorryAxなし。整数・代数の条件付き命題でありRust・IEEE-754の形式検証ではない。
- 重み付き76×48格子、8波源×4受信点、180ステップ：対称不均一媒質8→2回、波形46,080→15,552B、非対称は相反のみ8→4回。対象条件最大観測誤差≤1.39×10⁻¹⁶。反射、透過、開口外軸の回折、離散分散を試験（実測との比較ではない）。
- 独立有理数行列参照：Rustの2,688値と770の厳密な先頭ゼロ/非連結係数を照合し、最大絶対誤差約1.15×10⁻¹⁵。
- 方式選択：Rust10テスト合格、8条件×5反復×2プロセス。2回目のプロセス（各5反復の中央値）でH=60、20照会の準備から照会終了まで5.671→5.009ms。一回の直接照会は2.411→2.548msと悪化。1回目はそれぞれ5.610→5.274ms、2.433→2.505ms。論理8,008Bに対し所有予約容量12,176B（アロケータ・作業領域・共有モデル・出力除外）。

- 追加の1D均一波動（β=0のみ）の格子収束：固定物理時刻でN=32→256、Neumann境界のL2誤差9.225×10⁻⁴→1.423×10⁻⁵、周期境界2.268×10⁻³→2.826×10⁻⁵。細格子では約2次収束。不均一・分散あり・実災害モデルの検証ではない。

- 追加の独立有理数監査：8頂点の重み付きグラフ・3自己同型、64距離/成分証明書を検査し1,536係数・192イベント観測が厳密一致、758先頭ゼロを検証。異常系はRust15テスト、固定seed40ケース・184有効比較・536ゲート/契約拒否、最大絶対誤差2.22×10⁻¹⁵。極端な有限gainでは方式ごとの拒否が異なり得るため普遍的なIEEE-754等価性は主張しない。

Apple M4 Proでの測定。普遍的な高速化・実RAM上限は保証しません。

## 6. 応用研究と限界
[発案者視点の研究候補](APPLICATIONS.ja.md)も参照。

別の有限ゲーム応用候補と実測限界は[WSG-APP-FP-001](applications/finite-pattern-sharing/README.ja.md)に記録しています。実物理や安全上重要な用途の実証ではありません。
公益、特に防災・減災に関心を置く研究仮説です。安全上重要な用途への承認ではありません。
- **地震波**：固定観測点での震源シナリオ反復・逆問題。既存のグリーン関数DBと比較し、弾性ベクトル波・非均質媒質・境界・実観測を検証する。
- **津波・水波**：沖合線形伝播と固定潮位/観測点の反復検討。既存伝播DBとの比較。非線形浸水・砕波・底摩擦・湿潤乾燥境界・実地形は別検証。**地震予知、津波警報、避難、緊急判断には使用不可。**
- **音響・VR**：固定室内応答と少数受信点。既存相反音響伝播との比較、3D・吸音・指向性・動的形状・聴覚評価を検証する。
- **光学**：固定光学系、回折、複素振幅の反復応答、顕微鏡。グリーンダイアディック法や伝達行列の応答再利用は既出。Maxwellベクトル場・偏光・境界・分散を別検証し、複素振幅を加算後に強度を求める。定常周波数領域だけでは時間先頭ゼロを除けない。

## 7. 先行研究
一次資料の例示であり、網羅的な新規性・特許調査ではありません。
- [Hammond et al. (2011)](https://arxiv.org/abs/0912.3848)：グラフラプラシアン冪の局所性。
- [Raghuvanshi et al. (2010)](https://doi.org/10.1145/1778765.1778805)、[Raghuvanshi & Snyder (2014)](https://www.microsoft.com/en-us/research/publication/parametric-wave-field-coding-precomputed-sound-propagation/)：音響応答の前計算・相反・圧縮。
- [震源位置推定 (2016)](https://doi.org/10.1002/2016JB012814)、[OpenSWPC (2017)](https://doi.org/10.1186/s40623-017-0687-2)、[Instaseis (2015)](https://doi.org/10.5194/se-6-701-2015)、[Pyrocko GF (2019)](https://doi.org/10.5194/se-10-1921-2019)：地震波の相反と応答再利用。
- NOAA [Propagation Database](https://nctr.pmel.noaa.gov/propagation-database.html)、[Shimozono (2021)](https://doi.org/10.5194/nhess-21-2093-2021)、[Androsov et al. (2024)](https://doi.org/10.5194/nhess-24-1635-2024)：津波応答と非線形条件。
- [pyGDM (2018)](https://arxiv.org/abs/1802.04071)、[Popoff et al. (2010)](https://arxiv.org/abs/0910.5436)：光伝搬行列・伝達行列の再利用。

検討する貢献は、条件付き同値性・因果支持・計算方式選択を組み合わせた工学的枠組みと再現可能な比較・反例です。先行要素自体をWSGの発明と主張しません。

## 8. 再現
Rust 1.101.0、Lean 4.19.0、Python 3、標準ライブラリのみ。対象ディレクトリで実行：
- prototype-v0.4-composed-support: cargo test --offline; cargo run --release --offline; cargo run --release --offline -- --policy.
- review-v0.5-math: lean -o GraphFoundations.olean GraphFoundations.lean; LEAN_PATH=. lean FiniteExample.lean.
- review-v0.5-physics: cargo run --release --offline.
- review-v0.5-policy: cargo test --offline; cargo run --release --offline.
- review-v0.5-oracle: cargo run --release --offline > results/rust.tsv; python3 oracle.py.

- review-v0.5-convergence: cargo run --release --offline.
- review-v0.5-definition-audit: python3 audit_weighted.py.
- review-v0.5-policy-stress: cargo test --offline.

[詳細定義](review-v0.5-definition/DEFINITION.ja.md)、[物理査読](review-v0.5-physics/README.ja.md)、[数学査読](review-v0.5-math/README.ja.md)、[方式査読](review-v0.5-policy/AUDIT.ja.md)を参照。

## 9. 公開状態
公開研究記録。独自のソフトウェアと関連文書をMITライセンスで公開します。防災機関による承認・実災害データによる検証・特許性は認められたものではありません。言語選定は国際的な研究協力を意識したもので、WSGとの提携や推薦を意味しません。

</details>
