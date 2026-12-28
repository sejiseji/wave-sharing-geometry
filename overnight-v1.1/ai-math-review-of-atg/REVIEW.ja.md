# 公開AI数学の有限実用計算への射程（独立点検）

対象5本の原文PDFと本文を保存した。すべてOpenAI著の2026年公開プレプリントで、公開日（リポジトリの版名）と本文日付は区別した。Arithmetic tensor geometryは版名December 11だが取得PDF表紙はDecember 9と表記。12/14のSimultaneous adelic comparisonは公式履歴ではfamily **385**（382の発展）であり、382とは別。原著の査読完了や独立数学的検証は未確認。公式Lean scopeも選択された定理の範囲を述べるのみで、本点検で原典のLeanを再実行したわけではない。

## 結論

直接的に引用可能な関係は、**本当に共通basis labelを共有するテンソルの配置コスト**と**有限体・複素数など正確な体上での漸近算術回路計算量**である。有限グラフ波の自己同型・相反性・時変因果支持・動的補正・浮動小数点精度をこれらの論文が証明したわけではない。既存の実装は既に別の証明・検証によって成立する。公開新理論の主張をそのまま採用するのではなく、以下の限定的な仮説に絞る。

## 原著の条件と使える範囲

| 原典及び該当箇所 | 原著の実質 | WSGでの判定 |
|---|---|---|
| [Euclidean geometry in the asymptotic spectrum of tensors](https://github.com/openai/math/tree/main/preprints/Euclidean-geometry-in-the-asymptotic-spectrum-of-tensors-November-24-2026), Theorem 1.1, Proposition 5.2, Theorem 5.3 (euclidean.txt:43,1064,1149) | 任意体・実Hilbert配置。有限サイトの共通q値対角ラベルに正規化mean width×log₂q。独立なテンソル積で加算。各位置の局所線形mapで増えない。同じ基底ラベルを本当に持つTの複製には幅増分の上界。 | **直接**：共有ラベルの宣言幾何コストの意味を与える。半周長（2D）/mean width（任意有限次元）を比較し、同一ラベルの凸包内追加が幾何価格を増やさない。**非帰結**：cache係数・RAM・Gflops・伝播時間削減、任意の応答行の等価性。独立イベントを同一ラベルと偽装不可。 |
| [Paths, trees and grids separate Valiant’s hierarchy](https://github.com/openai/math/tree/main/preprints/Paths-trees-and-grids-separate-Valiants-hierarchy-November-24-2026), Eq.(1.1), Theorems 1.1, 7.1 (paths.txt:39,53–62,716) | 各頂点で独立変数表、各辺にq状態、全割当を総和する普遍グラフstate-sumの算術回路下界・分類。treewidth/cutwidth/最大次数の条件が異なる計算モデルに対応。 | **着想**：一般テンソル網への拡張では分割・縮約順・境界幅を計画費用へ。**非帰結**：数値固定・低次線形FDTDは独立変数のstate-sumでない。gridだから超多項式とは言えない。既存疎行列計算を遅くする理由ではない。 |
| [The logarithmic exponent of finite Fourier transforms](https://github.com/openai/math/tree/main/preprints/The-logarithmic-exponent-of-finite-Fourier-transforms-November-24-2026), Theorems 1.1,1.2,7.1,8.1, Corollary 8.2 (fourier.txt:29–46,61–77,1414,1729,1822) | 有限可換群、N可逆、群指数の原始根を含む体。任意係数・二入力線形ゲートモデルでJN√logNの下界とOε(JN(1+logN)^(1/2+ε))の上界。形式多項式畳み込みは任意体、独立積バッチも記述。 | **研究候補（条件付き）**：長時間波形のK*hや固定周期格子のDFT。**非帰結**：Float64安定、実測時間、定数、メモリ、全場非周期グラフや任意障害物に同様のDFTが使えるとは言えない。まず通常FFT/NTTの有限サイズ実装を対照にする。 |
| [Arithmetic tensor geometry](https://github.com/openai/math/tree/main/preprints/Arithmetic-tensor-geometry-December-11-2026), Thm1.1/Cor1.2/Thm8.1 (atg.txt:93–130,1309) | 共有対角テンソルの積Y、Zがdyadic、合同誤差Gの係数が2^q倍、相対Frobenius誤差L。有限誤差上界とY^⊗n、b_n/q_n→0、相対誤差→0、和の項数2^o(n)の条件による重み付きwire長の下界。 | **制約**：特定の対角label近似に対する下界であって任意の波Kを圧縮する方法ではない。WSGでこの形のYを実際に構成し各条件を証明した場合だけ参照。 |
| [Simultaneous adelic comparison and arithmetic tensor geometry](https://github.com/openai/math/tree/main/preprints/Simultaneous-adelic-comparison-and-arithmetic-tensor-geometry-December-14-2026), Def1.2/Thm1.3 (simultaneous.txt:82–118) | 平面に配置した非零代数整数テンソル、幾何評価H、各素数の局所評価に同時に使える確率法則。任意正スケールλで局所値≤H、素数にわたる期待損失の和≤λ h∞。 | **着想のみ**：複数の整数環・法で差を照合する検査の観点。ただし存在定理の局所評価を実際のmod pハッシュと同一視不可。Float64近似不等式をこの定理だけで保証不可。 |

## 実際に試すなら

**A. 直接帰結、低コスト**：共有ラベル宣言 → サイト集合の幅を計算 → 共有を分けた場合と比較。例えば同じ1bitが(0,0),(2,0),(1,0)に載るなら価格2、(1,0)の追加負担0。別の2bitが独立に同じ箇所に載る場合は、その情報を同一視しない。3Dや(x,y,z,αt)の4Dでmean widthを使う場合もユーザーが単位系・αを選んだ診断量であって、物理上の光円錐・因果順序・グラフ距離に置き換えない。グラフがEuclidに等距離埋込みできる仮定も置かない。

Prop5.2の交差を持つ部分集合に対するsubmodularityから、**既に全点で真に同じラベルを持つ場合**の宣言価格は局所的組合せ評価を試せる。一方、代表化や支持削減の正当性は現行の独立した等価性認証に依拠させる。価格は同一テンソルに対する情報幾何指標であり、ソフトのメモリ最小化目標ではない。

**B. 最優先の性能候補、既存有限アルゴリズムを対照**：長い時系列h*Kについて線形畳み込み長n+m−1以上のゼロパディング、普通FFTと直接有理数検算・Float64検算。既知のNTT/CRTによる整数畳み込みも可能、原始根/可逆長条件と再構成値の上界をチェック。新しい漸近回路の実装は論文Section7/8（構成の定数、有限精度、実装量を確認）後に別途。Kが固定の線形畳み込みは両入力可変の一般積の下界とは異なる。すでにテンプレートの反復利用では前計算が効くので、件数とパルス長ごとの損益分岐で判定する。

**C. 独立有限検査**：整数化したdyadic/有理数の2つのcache係数行に対して、既知のmod p同値確認を複数素数で行う。差の絶対上界Bが証明済みなら互いに素の法積M>Bで完全一致を判定（符号付き数値を一意再構成するならM>2B）。上界なし/近似一致/法衝突なら保証しない。これは既知の中国剰余定理と整数上界であり、ATGの数論的存在定理の直接適用ではない。分数の共通分母や再帰係数成長が巨大なら採用しない。

**D. 低優先**：源×受信点×時間Kのexact separability検査（rank-1/部分積・小規模Hankel rank）を新たな圧縮候補にする。任意のKに対しrank-1を仮定しない。有理数で等式、同じ時刻範囲で復元、失敗時は原形式。これは従来線形代数・最小実現の着想であり、379/382で保証はされない。

## 公式Lean scopeと留保

- [379](https://github.com/openai/math/blob/main/lean/docs/379.md) は有限次元Euclidean価格と有限可換群のDFT上/下界を形式化範囲とする。無限次元Hilbert拡張、gridの明示数量下界は未形式化。形式多項式積の上界は範囲内だが独立積の下界は単発も未形式化。
- [382](https://github.com/openai/math/blob/main/lean/docs/382.md) は一般テンソルboundをComparator対象外と明記。
- [385](https://github.com/openai/math/blob/main/lean/docs/385.md) はBeal以外の三論文の主結果を形式化対象外と明記（simultaneous含む）。
- [history](https://github.com/openai/math/blob/main/history.md) のDec12/Dec14に分類を確認。本文・スコープ・公開時点の確認までで、査読進捗や証明完全性・数学界の合意・外部再現は未確認。
- 今回の目的は既存公開原典の有限応用への条件比較。5本原文と補助スコープを保存し、原典内の参照/定理を各1周確認した段階で停止。検索役は他の並行研究で枠が満員だったため本担当が公開リポジトリ一覧/論文別検索を実行。原典PDF抽出はnative PDFKitを用いた。抽出数式の文字順が崩れる箇所はPDF本文・公式scopeと照合。未公開WSG情報は検索語に出していない。
