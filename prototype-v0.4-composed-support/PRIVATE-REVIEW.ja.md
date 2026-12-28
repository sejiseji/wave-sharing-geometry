# 波共有幾何：発表・知的財産の検討メモ（未公開）
2026-12-29 JST。外部公開、出願、ライセンス付与は未実施。以下は技術的・制度的検討用であり法律意見ではない。

## 発表原稿案
題名：**Wave-Sharing Geometry: Composing Certified Response Equivalence and Causal Support for Sparse Wave Observation**
和題：**波共有幾何：応答同値性と因果支持の合成による疎な波動観測の効率化**

要旨：固定された線形離散波動モデルにおいて、有限波源・受信点間の応答を、検査済みの鏡映・相反性による代表化と、グラフ距離から得た因果支持の制限によって再利用する構成を試作した。共有と支持制限の交換条件を明示し、時間遅延を含む復号の等価性をLeanの整数モデルで検証した。同一の104×80格子、32波源8受信点、180ステップのRust実測において、前計算中央値78.16→9.94ms、波形368.64→112.128KB、観測誤差は浮動小数点丸め水準にとどまった。前処理・論理キャッシュ量・照会回数を用いて候補を選択する試作を実装し、全場出力や非対称・非一様係数を含む反例で適用範囲を評価した。本研究は既存の応答圧縮、相反性、離散因果性に基づく工学的な統合の検証であって、一般波動の新たな物理法則や未発見の数学定理を主張しない。

## 何を権利候補として調べるか
一般の波動計算、相反性、応答キャッシュ、鏡映、グラフ距離による到達可能範囲は個別に既知。候補は次の具体的な処理の組合せに絞る。
1. 数値ステンシル・境界・励起読出し・点集合の条件から、許容する応答同値関係を決定する。
2. 同じグラフと時間幅から厳密な下界を算出し、同値類で支持制限が一致することを確認する。
3. 代表化された応答のうち有効な時間範囲だけ保存し、全不達の代表を計算対象から除く。
4. 使用条件・論理保存予算に応じ、直接法／密／支持制限／代表化／合成の選択を切り替え、失効する条件の変更時に計算契約を拒否する。
5. 同一離散モデルでの数値等価性、代表数、容量、計算時間、選択の追加費用を確認する。

この組合せが当業者に容易か、より近い先行特許・論文があるか、特許請求の範囲に足る発明として具体化できるかは未調査部分がある。単純な最適化の寄せ集めと判断される可能性が高い。現状は出願推奨の断定ではなく、相談時に比較すべき技術仮説。

## 先行資料（一次資料・既知技術）
- Jeschke & Wojtan (2015), Water Wave Animation via Wavefront Parameter Interpolation: https://visualcomputing.ist.ac.at/publications/2015/WWAvWPI/ — 波面の到達時刻と共有した時間状態による再構成。
- Jeschke et al. (2018), Water Surface Wavelets: https://visualcomputing.ist.ac.at/publications/2018/WSW/ — 波に関する既存の効率的表現。
- Raghuvanshi & Snyder (2014), Parametric Wave Field Coding for Precomputed Sound Propagation: https://www.microsoft.com/en-us/research/publication/parametric-wave-field-coding-precomputed-sound-propagation/ — 音響応答の前計算・圧縮。
- US9510125B2: https://patents.google.com/patent/US9510125B2/en — 伝送・受信位置の応答のパラメータ化、復号、相反性による処理削減。
- US11412340B2: https://patents.google.com/patent/US11412340B2/en — 双方向音響応答、相反性による前計算削減。音響方向性の符号化を含む。上記二件は技術開示の近さであり、本件の侵害・非侵害の判断ではない。特許ファミリー・日本での権利状態・請求項の精査は未実施。
- Reciprocal Latent Fields for Precomputed Sound Propagation (2026 preprint): https://arxiv.org/abs/2602.06937 — 音響相反性を維持する学習ベースの圧縮。今回の離散波形の厳密ゼロ除去とは異なるが、応答圧縮として重なる。

## AIの関与と発明者
日本特許庁 https://www.jpo.go.jp/system/process/shutugan/hatsumei.html は発明者表示を自然人に限定。米国特許庁の2025年改訂指針 https://www.uspto.gov/subscription-center/2025/revised-inventorship-guidance-ai-assisted-inventions もAIを使った発明を一律排除するのではなく、人間の発明者要件を適用する。
Sageによる2026-12-28の問題提起、物理波を共有の結果として捉える方向、ATG的演算を素地にした設計、RustとLeanの検証、反射・障害物・分散・回折の比較、12-29の具体的な合成と方式選択の方向への承認などを経緯として保存する。AIが起案・実装・評価した箇所も区別する。個々の請求項に対する自然人の実質的な発明への寄与は弁理士に相談する。AIが考えたものを人の発明として偽らない。
日本特許庁の審査基準 https://www.jpo.go.jp/system/laws/rule/guideline/patent/cs_shinsa.html ならびに新規性・進歩性 https://www.jpo.go.jp/system/laws/rule/guideline/patent/tukujitu_kijun/ht/03_0200.html を参照。

## 公開の選択
- 特許可能性を残す：公開前に弁理士へ相談。新規性喪失の例外 https://www.jpo.go.jp/system/laws/rule/guideline/patent/hatumei_reigai.html は条件・手続が必要で海外でも一律に使えるわけではない。
- ソース・論文を誰でも利用可能にする：標準的なOSI準拠ライセンスを選び、再現用のコード・ログと限界を公開する。
- 特定企業を排除する：ソース公開（source-available）であり、通常のOSSではない。 https://opensource.org/osd は人物・集団・利用分野の差別を認めない。権利保有・正当なライセンスの許諾範囲、再配布の扱い、独立実装や技術アイデアの利用を著作権だけで止められないことも検討する。MIT等に個別禁止条項を継ぎ足してOSSと称さない。
- 著作物性自体も実質的な人間の創作的寄与が関係する。文化庁 https://www.bunka.go.jp/seisaku/chosakuken/kaizoku/faq.html 参照。
- 無料相談の入口：INPIT岡山県知財総合支援窓口 https://chizai-portal.inpit.go.jp/madoguchi/okayama/ 。電話086-286-9711。窓口フォームへ未公開の機密詳細を直接載せない。相談・出願は本人の判断後に実施する。

## 応用候補・限界
ゲーム聴覚（障壁・反響・受信地点）、VR・建築音響、固定観測地点の水波、地震・津波のシナリオ比較研究は候補。ただし現状は2D線形スカラー試作で、観測実データとの照合、海底地形、非線形、動的障害物、3D弾性波、吸収境界、精度・物理保存則の検証は未実施。災害予測・警報・避難判断には利用できない。実用判断には当分野の専門家による検証が必須。

公開するなら、この版は「原理の試作および再現可能な条件付き性能比較」として公表する。正式ライセンス、発表者名、投稿先、先行技術の追加確認は決定前に公開しない。
