# Wave Sharing Geometry (WSG) v2.0 — 有限モデル研究版

**波共有幾何**は、既存の波動や状態空間モデルを置き換える新しい物理法則ではない。必要な観測が同じになる条件を先に定義し、伝播計算の共有・保持・復号・誤差・費用を一つの観測契約として扱う研究枠組みである。ここでのv2.0は有限離散線形モデルの研究用再現パッケージであり、災害予報、実音響、実時間処理、普遍的な高速化を保証する製品版ではない。公開済みv1.0を置き換えず、追加の研究版として公開する。

**[図解・全実験動画（GitHub Pages）](https://sejiseji.github.io/wave-sharing-geometry/)**。

<a href="https://sejiseji.github.io/wave-sharing-geometry/#video-ripple-direct-vs-shared"><img src="https://raw.githubusercontent.com/sejiseji/wave-sharing-geometry/main/docs/videos/ripple-loop.gif" alt="実GPU描画の4秒ループGIF：左が直接計算、右が共有計算" width="640"></a>

**[▶ 波紋の比較動画を再生（GitHub Pages）](https://sejiseji.github.io/wave-sharing-geometry/#video-ripple-direct-vs-shared)**

公開済みMetal波紋映像の4秒ループGIF（8fpsの短縮プレビュー）。左は直接、右は共有。128×128周期格子・無音。画像クリックで元MP4のプレイヤーへ。

公開済み人工映像のみ（無音）：
- [波紋（直接／共有）](https://sejiseji.github.io/wave-sharing-geometry/#video-ripple-direct-vs-shared) / [元公開MP4](https://github.com/sejiseji/wave-sharing-geometry/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/overnight-v1.1/shader-wave/results/ripple-direct-vs-shared.mp4)
- [波紋のみ：64kbps](https://sejiseji.github.io/wave-sharing-geometry/#video-reference-h264-64000) / [元公開MP4](https://github.com/sejiseji/wave-sharing-geometry/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/overnight-v1.1/visual-encoding/results/reference-h264-64000.mp4)
- [波紋のみ：256kbps](https://sejiseji.github.io/wave-sharing-geometry/#video-reference-h264-256000) / [元公開MP4](https://github.com/sejiseji/wave-sharing-geometry/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/overnight-v1.1/visual-encoding/results/reference-h264-256000.mp4)
- [モデル外模様：64kbps](https://sejiseji.github.io/wave-sharing-geometry/#video-overlay-h264-64000) / [元公開MP4](https://github.com/sejiseji/wave-sharing-geometry/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/overnight-v1.1/visual-encoding/results/overlay-h264-64000.mp4)
- [モデル外模様：256kbps](https://sejiseji.github.io/wave-sharing-geometry/#video-overlay-h264-256000) / [元公開MP4](https://github.com/sejiseji/wave-sharing-geometry/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/overnight-v1.1/visual-encoding/results/overlay-h264-256000.mp4)

v1.1時点の独立試作映像であり、v2.0の実ゲーム検証ではありません。

## 図解資料

<img src="../docs/media/05-applications-ja.png" alt="活用例：有限格子の回折・実GPU波紋・人工聴覚判定。実物理や実ゲームの検証ではありません。" width="720">

活用例：有限格子の回折・実GPU波紋・人工聴覚判定。実物理や実ゲームの検証ではありません。

![波共有幾何の研究系統](../docs/media/01-roadmap-ja.png)

- [研究系統](../docs/media/01-roadmap-ja.png)
- [有限波と応答共有](../docs/media/02-finite-ja.png)
- [観測契約・近似・復元](../docs/media/03-contract-ja.png)
- [実測結果と限界](../docs/media/04-evidence-ja.png)
- [活用例と再現できた範囲](../docs/media/05-applications-ja.png)
- [出典・再現手順](../docs/media/README.md)

## 1. どんな場面で役立つか

ゲーム内で足音や物音の応答を多数のNPCに問い合わせる場合、観測の必要な部分だけを計算する余地がある。同じ地形・力学を使い、観測点や入力が変わる繰り返し計算に向く。全部の地点を毎回更新する場合、観測候補が広がる場合、頻繁な復帰を要する場合には通常の直接計算が勝つことがある。

v2では移動する観測点の実際の選択を時刻ごとに受け取り、許容候補族をあらかじめ宣言する。失った情報を取り戻すための保持条件、近似誤差の余裕、復帰の制約、計算方式選択を明示する。予測は費用を改善するためのヒントであり、正しさを認証しない。

## 2. 共通定義（演算の土台）
固定された有限期間 t=0,...,H、既知の不変なA_t,B_t、実際の共通入力u_t、真状態x_t、観測候補C_{t,j}。
```
x_(t+1) = A_t x_t + B_t u_t
y_(t,j) = C_(t,j) x_t
z_t = R_t x_t
E_t >= |z_t - zhat_t|
```
観測契約は対象時刻、候補族、入出力次元、同一Timeline/実行の識別、精度、保持・費用制約からなる。同じx/uを対象とする保証であり、近似に基づいて別の入力を選んだ閉ループ同士の一致は自動ではない。

厳密再束縛S=M Rの成立条件はker R⊆ker S。完全な全状態復号には任意状態に対して単射性が必要。真正な全状態と連続実入力履歴がある場合は再生という別の根拠が使える。観測候補の縦積みC*に対する正しい応答を持てば、選んだ行ブロックの観測を抽出できる。候補漏れは保証対象外。

近似の一例では |x|≤b と既存誤差e を使い、変換残差 S−M R と伝播因子から上界を合成する。符号付き厳密有理数の算術制約を超えれば拒否。誤差値0は全状態を持つことを意味しない。

## 3. 個別手法カタログ
各手法の名称は研究上の識別子であり、既存数学の新規発見を主張するものではない。共通定義と個別手法を分離するので追加できる。
- v1系: CQWS（因果商波共有）およびDCWS等の差分・支持・相反性等の既存研究版。[公開版](https://github.com/sejiseji/wave-sharing-geometry)に別収録。
- OSWS-016: 観測契約の状態空間縮約。
- DOWS-017: 動的観測契約、候補バンク。
- COWS-018: 限定された因果支持に基づく部分再生。
- AOWS-019: 誤差上限付き近似再束縛。
- RCWS-020: 保持条件付き波共有、真正復元。
- ACWS-021: 償却判定波共有、限定一回切替。
- PMWS-022: 予測余裕付き波共有。復帰リードに対して許容された非負affine誤差包絡をL+1先まで検査する安全枝と、学習補助型ski-rentalの限定費用枝を独立定義。
- v0.8–v0.9の実装統合: 候補族の観測開示、同期復帰の論理資源制約、厳密優先・余裕付き近似、実際のnative↔boundedブリッジ、費用提案の実行接続。新たな一般定理ではなく上記手法の検証・組合せ。

## 4. 実行API（Rust標準のみ）
- `runtime`: v0.6までの正確／有界／Adaptive計算、`rolling::RollingRuntime`、`bounded_rolling::BoundedRolling`。観測の時刻・候補IDを検査、一時刻一候補、未観測の接尾辞だけ置換。
- `guarded-rolling`: 宣言済み候補族と本物のCoordinatorを結合。直接・縮約・真正復帰を論理保持数、復帰step数、有理数呼出上界で制限。
- `bridge`: native directとbounded Runtime相互切替。private初期全状態と実コミット履歴を再生し、旧観測との整合性を確認してcommit。内部履歴複製のコストを計上する機能実証。nativeへの復帰で誤差0になるのは真の再計算成功時だけ。
- `predictive-exact`: PMWS費用提案と資源付き厳密候補族実行の接続。費用は宣言されたモデルの受理時の課金、実計算時間ではない。実行を拒否・回復した場合は限定競争比の適用外と記録。未試行代替経路の実行可能性を証明するフラグはない。
- `safety`, `prediction-cost`, `planner`: 条件付き包絡、固定一回切替費用、有限シナリオ木参照。
- `demo`: 人工格子波の聴覚閾値判定。詳細は demo/README.ja.md、結果CSVとSVG。

API の意味と根拠は [docs/SEMANTIC-CONTRACTS.ja.md](docs/SEMANTIC-CONTRACTS.ja.md) 。各クレートREADMEと形式定義・試験を参照。

## 5. 検査、計測、反例
`verify-v2.sh` でLean形式モデル、Rust workspace debug/release、独立列挙、同一入力の直接参照、記録済み計測集約、実デモの再現を検査する。Lean4.19、Rust標準ライブラリ（検査環境Rust 1.101）。ネット依存なし。最終クリーン検証はLean322定理宣言・Rust debug/release各201テストに合格。独立Python Fraction参照1,960スカラー（実際に非厳密756）全包含、極限7安全拒否。詳細は final-verification/ と査読報告。Leanは抽象定義と限定補題の機械検査で、Rust・有限幅算術・実物理の全体証明ではない。

2次元人工格子の凍結比較では882試行・742成功、11,270観測スカラー完全一致。140件のRowSpace分母制限拒否も分離記録。局所受信で約1.69倍高速だったが、候補点が広い場合や復帰を含めると直接法有利。p50/p95/最大、リファレンス比較、whole-harness RSSは comparison-v08/ に保存。一般的速度・実時間期限・一時メモリピーク・実ゲーム実測の保証はしない。

## 6. 先行研究と限界
線形系等価性・状態縮約（van der Schaft, Pola et al.）、checkpoint/recomputation（Revolve）、オンライン最適化（Karlin et al.; Mądry & Panigrahi; Purohit et al.）、viability/robust MPC等に敬意を払う。参考文献は docs/REFERENCES.md。WSGの狙いはそれらを観測契約に結び付け、条件を検査し不成立を記録する構成である。一般の未知力学、非線形、実測物理、動く地形、有限窓の無限延長、外部予測が外れたときの可用性、物理期限・OSメモリは対象外。実災害予測に用いるには既存モデルと観測の専門的な検証が必要である。

本パッケージは2026年12月29日に固定・公開した有限モデル研究版。独自のコード・関連文書・人工例はプロジェクトの[MITライセンス](../LICENSE)に従う。第三者資料の権利は[NOTICE](../NOTICE.md)を参照。独立査読はAIによる検査であり、外部の専門家による査読や機関の承認ではない。将来的な演算概念は共通定義を変更せずカタログに追加できる。
