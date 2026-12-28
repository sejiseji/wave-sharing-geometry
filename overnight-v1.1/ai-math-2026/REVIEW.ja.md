# 2026年AI数学発表からのWSG実用打開点（非公開研究）

## 結論と優先順位
1. **最優先：因果支持により生きた代表クラスを絞った後の最小アンカー被覆**。実際の凍結coreに最小反例が存在する。一定条件では既存の二部グラフ最小頂点被覆で前計算solve数を減らせる。整数性、証明書、時間幅変更を必ず扱う。新しいAI数学の定理実装ではなく、既知の最適化への帰着・WSGへの適用である。
2. **次点：時系列復号の密イベントと多数波源だけでFFT/疎行列バッチを比較**。OpenAI family379 の回路計数結果は将来候補だが、今は既存FFTとSpMMを基準に実測する。新定理で直ちに実装速度が向上するとは言わない。
3. **距離下界の保守認証による支持計画の加速**を長期候補。family089は計算量・メモリが不明で、まず既存の座標距離・ランドマーク距離と厳密BFSを比較。
4. family079 のEuclidean波の時間平均推定は滑らかな連続場の数学理解には重要だが、現行の有限グラフ/点励起の厳密な共有・キャッシュ省略には直接使えず、現段階不採用。

ここでは公開された2026年の一次原稿の定理文（6本）と作者公開の形式化範囲（4 family）を確認した。発表者README自身が未形式化結果の問題可能性、研究データとしての公開を明記している。定理を専門家として独立に証明した、公開Leanを実行した、査読通過を確認した、実用実装を入手した、という意味ではない。原典はsources/のみ、配布・Gitには公開元リンクだけ。凍結v1.0と実災害モデルは変更しない。

## A. family380 強多項式LP：採用は整数計画の緩和・証明書に限定
**原典** OpenAI, *Strongly polynomial linear programming*, 2026-11-24, Theorem 1, [PDF](https://github.com/openai/math/blob/main/preprints/Strongly-polynomial-linear-programming-November-24-2026/paper.pdf), [作者のLean範囲](https://github.com/openai/math/blob/main/lean/docs/380.md)。

定理の入力は明示した行列A、b、c、実数（順序体）で、max cᵀx subject to Ax≤b の有限最適解、改善方向による非有界証明、又はFarkas型非実行可能証明を返す。ステップ数は変数数・制約数の多項式、exact scalar算術と比較・制御を計数。有理データでは中間数ビット幅も入力長の多項式とする主張。作者のLean説明は有理RAMプログラムでの実行可能性・最適化に限定。Float64の条件数・丸め・実装時定数・実行時間を保証したものではない。

### 現行coreの代表源アンカー選択に実適用する設計
- 証明済みの置換群で頂点軌道を求め、各軌道の代表アンカーを一つ固定。相反性が成立する契約では応答ペアの同値類は元の両端軌道、どちらかを波源に採用できる。
- 時刻幅内に活性（cutoff<H）な応答クラスqだけを辺として取り、端の軌道a,bに制約 y_a+y_b≥1。y_v∈{0,1}、目的 min Σ_v y_v。両端が一軌道のloopは明示的に y_v=1 とする（2y_v≥1だけでは緩和時に不正な1/2を許す）。固定H・固定モデルの必要前処理solve数が選択アンカー数で数えられる範囲の整数頂点被覆であり、波形の係数値・支持範囲・同値性を変えない。
- 固定数の1クラス1行・同じcutoff・同じ索引構造なら波形係数数はアンカー向き選択では原則変わらない。論理容量を減らすのは支持ゼロの行/索引の表現改善・別ブロックなどで、代表選択の前処理削減とは別指標。今回の反例はゼロ横断ブロックを明示証明して省略する。
- 現coreはS側とR側の軌道数を比較して、一方の代表アンカー集合しか採用しない。全ペア活性・二部完全グラフなら妥当。支持制限後ライブ辺が疎なら、一方全面採用は最適とは限らない。
- 強多項式LPは 0≤y_v≤1 の**緩和最適値（下界）**を返せても、一般の整数頂点被覆を直接解かない。三角グラフでは LP 解 y=(1/2,1/2,1/2), 目的1.5に対して整数最適2。waveの元グラフが二部でも、相反性・同じ軌道が両側にある場合の**アンカーの制約グラフ**が二部とは限らない。loop強制後実際の制約グラフを二部判定してから既存最大マッチング→Kőnigの最小被覆を用いる。被覆とマッチングのサイズ一致を証明書にする。
- 一般の場合は整数被覆（小規模列挙/branch-and-bound、必要ならLP下界）、もしくは従来の実行可能解を返す。LPの存在をset cover全般や整数予算制約の強多項式最適化と誤認しない。複数方式・時間重み・容量・機種依存費用を混合するとより一般の0-1最適化となり、最適性は別。
- 方式選択の目標は単なるsolve数ではなく前処理時間、再構成、論理容量、予約容量、費用推定の誤差。最小被覆が速度全体を最小化するという保証はしない。

### 独立実例（実行済み）
`anchor-cover/` はSPWS（任意疎ペア要求の別試作）とは異なり、**元は直積の要求が因果支持後に疎になる**場合を凍結coreで独立検査する。S={0,1,2,3},R={4,5,6,7}、辺{04,05,06,17,27,37}を無向重み0.125で接続する。β=0, H=8。16要求のうち6活性・10非連結。左全面選択4solveに対し、2スター中心{0,7}の混合被覆が最適2solve（8候補の256通り全列挙で検証）。凍結coreの2サブ契約（0→4,5,6と1,2,3→7）の結果を受信順に結合。全省略ペアは独立BFSでH内厳密ゼロと証明してから実行する。

|例|H|活性ペア|core準備solve|混合準備solve|論理B|保持B|max差（8照会×32値）|
|---|---:|---:|---:|---:|---|---|---:|
|非連結2スター|8|6|4|2|976→576|1360→1216|0|
|長橋で連結した2スター|8|6|4|2|976→576|1360→1216|0|
|長橋で連結|20|16|4|旧混合は拒否|―|―|―|

橋は0→8→…→15→7で9ホップ。物理的に非連結でなくてもH8の因果制限後に同じ最適被覆が得られる。H20では活性が全16となり最小被覆4、旧混合のゼロ横断証明が失効することを確認。2サブ契約の実行は直接法と厳密一致（各256観測値、合計512）。論理Bが減ったのはゼロ横断の明示省略をしたため、アンカー変更だけの効果と区別する。小さい試験なので実行時間の高速化・ピークRAMは未測定。`cd anchor-cover; cargo run --release --offline --locked`。

## B. family379 密行列積・有限Fourier：理論候補、今は既存手法を基準に
**原典** 2026-11-24 [Finite Fourier transforms](https://github.com/openai/math/blob/main/preprints/The-logarithmic-exponent-of-finite-Fourier-transforms-November-24-2026/paper.pdf) Thm1.1、[Matrix multiplication exponent](https://github.com/openai/math/blob/main/preprints/The-matrix-multiplication-exponent-is-nine-fourths-November-24-2026/paper.pdf) Thm1.1、[作者のLean範囲](https://github.com/openai/math/blob/main/lean/docs/379.md)。

- Fourierは有限可換群、群位数が体で可逆かつ必要な原始根が存在することが条件。任意係数の二入力線形ゲート数の上下界として Oε(N(log N)^(1/2+ε)) と Ω(N√logN)を主張する。batchedでも1変換あたり同様。標準FFTに対する算術回路計数の結果で、記憶アクセス・係数生成・Float64安定性・小規模定数の高速化を直接保証しない。作者のLean説明ではFourierの上下界・batchは形式化、formal polynomial multiplicationのコスト下界は一部未形式化。この原稿の形式化は独自実行していない。
- WSGが直接使える構造は (i) 固定グラフが周期均一格子なら空間フーリエで演算子を対角化、(ii) 各固定ペア応答とsource時系列の時間畳み込み。任意重み・障害物・開口を含むグラフは有限可換群畳み込みに一般にはならない。既存のFFTと直接シフト和（イベントが疎なら後者が有利）をまず比較し、時間幅2H−1以上へのゼロ埋め、因果前置ゼロの証明、複素演算丸め許容値、ピーク記憶、疎イベント密度を測る。短い・少数イベントならFFTを採用しない。
- 密正方行列積の指数ω=9/4を全体に主張するが、11月24日原稿は既往上界に対応する下界を強化しており、新しい実用カーネルの納品ではない。作者のLean説明には正方/長方形指数の形式化がある一方で有限n毎の明示⌈n^(9/4)/2⌉非スカラー演算下界は未形式化。実数・複素・有理の厳密体演算とFloat64実装を混同しない。
- 現行の疎6近傍等の固定グラフでは行列を密に物質化するとN²の保持が必要。基準は反復疎matvec O(E)または多数RHSのSpMM、SIMD/バッチ化、現応答cache。密積の理論指数が疎演算を下回るとは言えない。多数照会で実測した前計算・照会・メモリを比較し、密化は条件に限る。

## C. 追加原典3件の直接関係と適用限界

### family079：Euclidean wave equationのlocal smoothing
**原典** 2026-10-25 [Local smoothing for the Euclidean wave equation](https://github.com/openai/math/blob/main/preprints/Local-smoothing-for-the-Euclidean-wave-equation-October-25-2026/paper.pdf) Thm1.1, [作者のLean説明](https://github.com/openai/math/blob/main/lean/docs/079.md)。n≥2、2≤p<∞、初期データSchwartz、自由Euclidean half-wave U(t)=exp(−it|D|)、t∈[1,2] の時空L^pノルムをSobolevノルムで制御する。有限グラフの欠落辺、任意重み、障害物、点源、時刻別厳密ゼロ、振幅の数値近似誤差とは異なる仮定。時間平均平滑化を点wise誤差保証、係数の厳密ゼロ削除、情報源を消してよいという結論には使えない。**不採用**。将来連続自由場・帯域制限源・離散から連続への一様評価を別に証明できれば、その解析比較の候補。現行coreには拡張しない。

### family089：平面グラフのL1定数歪み埋め込み
**原典** 2026-09-23 [Planar Graph Metrics Embed into L1 with Constant Distortion](https://github.com/openai/math/blob/main/preprints/Planar-Graph-Metrics-Embed-into-L1-with-Constant-Distortion-September-23-2026/paper.pdf) Thm1.1, [作者のLean説明](https://github.com/openai/math/blob/main/lean/docs/089.md)。有限連結平面無向グラフの正辺長最短路距離dに対し、d≤D=||f(u)−f(v)||₁≤Cd。Cは普遍定数。一般3D格子/任意グラフの平面性や小メモリ・構成時間は保証しない。

WSGの因果支持に必要なのは重み値そのものを距離としたものではなく、正辺の**単位ホップ距離**。dが既知の厳密値でなくても、認証済み下界 ℓ≤d を得れば cutoff=min(H,ceil(ℓ/ρ)) は安全な先頭ゼロ省略幅。ρはβ=0で1、β>0で2となる現モデルの到達半径上界。定理のDをそのまま距離下界にすると過大となり、非零を誤削除する危険。D/Cの下界化にはCの実数値と誤差管理が必須。より堅い実装は辺ごとに||f(u)−f(v)||₁≤1を正確に検査して下界性を証明すること。これは既存のランドマーク距離下界・Manhattan距離と同様に保守的。埋め込みからキャッシュの応答同値や距離の完全一致を推論しない。構築・保持・問い合わせ費用を含め、まずBFS、座標下界、少数ランドマークの基準を比較。形状変更で失効。**低優先度候補、実装・測定未確認**。

### family120：一般グラフ最大matchingほぼ線形時間
**原典** 2026-09-24 [Almost-Linear-Time Maximum-Cardinality Matching in General Graphs](https://github.com/openai/math/blob/main/preprints/Almost-Linear-Time-Maximum-Cardinality-Matching-in-Sparse-General-Graphs-September-24-2026/main.pdf) Thm1.1, Cor10.1。単純無向グラフ、対数word RAM、各経路の時間上界(n+m)^(1+o(1))、最大matchingの明示辺リストを成功確率≥2/3で返すという主張。f-factorに同様の還元。ただし一般の最小頂点被覆は最大matchingと同じ問題ではない。二部グラフだけ最小被覆と最大matchingの大きさが一致（既知のKőnig定理）。重み付き費用、容量制約、loop、非二部の場合へ直接適用しない。成功確率は検証済み最適解を必ず返す保証ではないため、実装では被覆と同サイズのmatching（または厳密dual）を検証してから採用。今回のアンカー被覆反例では既存列挙・二部matching/最小cutのほうが実用的で、同原稿のアルゴリズムを実装していない。作者repoの対応`lean/docs/120.md`は取得時404、catalogにこの原稿・対応matching宣言は見当たらず、形式化状況は未確認。**既存被覆方法の向きが正しいと確認しただけ、AI新matchingは保留**。

## 来歴
公式 [README](https://github.com/openai/math/blob/main/README.md)、[overview](https://github.com/openai/math/blob/main/overview.tex)、[history](https://github.com/openai/math/blob/main/history.md)、[CONTENTS](https://github.com/openai/math/blob/main/CONTENTS.md)、[形式化catalog](https://github.com/openai/math/blob/main/lean/formalization.yaml) を取得した2026-12-29 JST時点の記録。READMEの当該取得版は764原稿/382 family、約42%のtop-line形式化という作者記載。取得した各原典のSHAをlocal-sources.sha256に保存。作者の形式化報告と分野専門家の独立検証/査読/実機実装の存否は別問題。原稿はローカルから出さない。原典主張の派生判断と独立測定を混同しない。
