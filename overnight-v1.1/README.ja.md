# 夜間追加研究 v1.1 — 非公開探索枝
2026-12-29 JST、6時までの追加検証。v1.0-private-rc1を凍結し、独立の研究枝に保存する。実災害予測・警報・PA設定に使用しない。公開ライセンス未決定。

## 検証済み追加項目（02:52 JST）
- [人工2D可変水深の製造解](physical-convergence/README.ja.md)：周期境界、固定正水深、線形モデル。N16→128 L2誤差7.068e−5→1.055e−6 m、約2次収束。外力を省く負例は不収束、CFL違反を拒否。N16のcore比較4,352値、誤差6.95e−18 m以下。
- [公開解析式との照合](public-benchmark-review/REVIEW.ja.md)：磯部2024の水深段差反射・透過、人工パルス8条件。最大相対L2誤差9.636%→0.1480%、約2次。閉端反射を観測窓に混ぜた負例も保存。実測データではない。
- [人工2D室内音響](acoustic-room/README.ja.md)：剛壁・無損失。固有モード格子収束。13照会反復の比較は矩形9.851→2.746ms、対称障壁9.752→2.705ms、単発はむしろ不利。SPL・実会場・3D・PA判断は未検証。
- [人工スカラー開口・干渉](optics-scalar/README.ja.md)：独立有限差分と162比較、124,740サンプル、最大誤差4.55e−15。同相2倍、反相0、強度単純加算なら2倍と誤る反例。完全遮断0。光学精度やMaxwell方程式、偏光の検証ではない。
- [明示的反証5件](falsification/README.ja.md)：時変境界、非線形、分散項の誤った半径、支持下界と検出閾値、極端な浮動小数点打消し。条件を破ったときの具体的な失敗。
- [時間因子数学候補](temporal-math/README.ja.md)：Lean14定理と独立36グラフ2,096観測、20,806テンプレート係数、9,879厳密零prefix、完全有理数一致。既知の離散畳み込み再利用の構成であり、資源・実装検証は別途。
- [演算候補の名称と状態](METHOD-CANDIDATES.ja.md)。図解・Xに添付可能な誠実な性能図は public-communication/ に保存。外部投稿は未実施。

## 追加探索（03:10 JST）
- [時間因子](temporal-factor/README.ja.md)、[査読](temporal-peer/README.ja.md)：長い共通励起の繰返しで有利、短い単発・異質入力で逆転、作業量上限を追加。
- [局所補正](dynamic-correction/README.ja.md)、[数学](dynamic-math/README.ja.md)、[反証](dynamic-peer/REVIEW.ja.md)：β=0の線形時変少数辺。一辺8照会1.56→0.58ms。18辺・長時間・全場では逆転。時変相反性と個別CFLによる安定保証の反例。
- [時変因果支持](time-varying-support/README.ja.md)：48厳密例、3,556点中1,240零を安全に除外。静的unionより絞れるが、支持内で波が観測される保証はない。
- [逐次観測](streaming-observation/README.ja.md)：有限H。疎イベントの平均改善と、集中/密観測の最悪時増大の両方を記録。
- [複素応答](complex-response/README.ja.md)、[独立査読](complex-peer/REVIEW.ja.md)：実係数固定線形系、12比較最大誤差3.82e−15、非線形強度・複素係数交換の反例。
- [3Dスカラー](scalar-3d/README.ja.md)：1920頂点、全条件最大差3.33e−16、疎8照会2.47→0.915ms。全場キャッシュでは速度とメモリを交換。
- [軌道商状態](orbit-state/README.ja.md)：4032→504状態（3D一様クラス）、8照会全場復号込み10.49→3.32ms。非一様入力拒否。不均衡クラスは重み付き対称。
- [結合場](block-state/README.ja.md)：独立2配列36比較誤差9.99e−15、結合時・非結合の到達検査。一般ベクトル波ではなく未計時。
- [分散と非局所支持](dispersion-boundary/README.ja.md)：有限水深近似の物理誤差とグラフ支持は別。8周期格子距離4の非局所応答1ステップ50/25623。
- [実験データの適合性](public-benchmark-review/experimental-data-review/REVIEW.ja.md)：公開波浪データはkh≃1.8で浅水近似不適合、誤適用を避けた。実観測との一致は未検証。
- [線形基底実験](basis-factor/README.ja.md)、[独立数学](basis-math/README.ja.md)：非対称鎖H64で3355→882係数、環では427→434と逆転。厳密復元≠f64復元。近接基底の破綻反例。
- [2026 AI数学](ai-math-2026/REVIEW.ja.md)、[ATG原典点検](ai-math-review-of-atg/REVIEW.ja.md)、[局所平滑化](ai-wave-smoothing/REVIEW.ja.md)：理論適用範囲を分離し、既知の被覆への帰着を実験。論文の直接転用・計算速度保証の主張はしない。

映像・シェーダー、生成イベントの符号化、疎ペアの実装は研究中。公開・v1.0変更なし。原文参照はURL/DOI、外部原本は研究用ローカルのみに保管。物理実験への適用、専門家による査読は未実施。
