# WSG v0.7 独立査読

## 数理の範囲と反例

未来の実要求が既知の v0.5 と異なり、v0.7 は許容遷移族・要求分岐のみを利用できる。事前予測は安全の権限を与えず、現在の観測要求と実際に発生した入力だけを実行する。PMWS scalar cap は非負の時間依存上界モデル。候補 (g,d) の同一ペアを評価して最大を取り、各時刻の許容誤差上限に照らす。単調で全候補の任意切替を許し、整数上界の同時飽和が可能な抽象モデルでは包絡が必要十分。それ以外（相関・非到達・実物理）の必要性は主張不可。Leanの一般定理は固定tol・Nat gain/dの抽象モデルで、Rustの有理gain/時変tol/checked幅をそのまま形式検証してはいない。

回復中の近似出力は現在とL回更新後（回復直前）まで安全でなければならない。今すぐ復帰のL窓が安全でも、L+1窓が危険なら一回待つと手遅れなので今の復帰を要求する。L+1窓全体の安全なら、次の時刻のL窓は同じ上界族・一定Lまたは将来のL上界で成立。実入力履歴・真正なcheckpoint、実際にその時間内に再生完了、回復中も誤差保証が成立、exact後は別の正確な計算を使うことが前提。可変期限、容量不足、許容族未収録の現象では別検査が不可欠。現在L=1、翌時刻L=3、誤差e(t)=t、tol=3なら、現在L+1だけ見て待つと翌時刻の回復窓がe(4)=4となり破綻。観測不可識別の例: x0=2だけ保持した(2,3)/(2,5)に対してx1新要求が突然来ても両方正答不能。予測確率を付けることはその情報を復元する証拠にはならない。

独立Python全数検査 `peer_oracle.py`：8,288件で抽象scalar包絡と全到達誤差が一致。54,648初期復帰可能例でL+1先制規則0失敗、1step先読みreactive10,050失敗。これは人工の独立固定遷移、固定L、飽和可の全数試験であって、一般波動への失敗率ではない。

## 実装独立検査

Safety Rust: 500乱数シナリオ、26,420の可変tolerance・候補族・suffix・leadの組。各分岐の到達整数値を別実装で列挙して、Continue 4,431、StartRecovery 5,950、FailClosed 16,039の全判定・返却guardと完全一致。ペア相関、ゼロ除算・不正epoch・末端、L窓内計算overflow拒否、L+1だけoverflowでは先制復帰を検査。残る認証はRuntime側にありGuard単体では復帰成功保証ではない。

Cost Rust: 5,000の変動offerシナリオ×Buy/Rent予測=10,000試験。事後最適は全可能購入時点+買わない経路を明示列挙。予測正しければ early閾値ceil(K/m)で(1+1/m)整合、Rent的中は事後最適、外れてもm+1頑健。固定費K、非負差、各event前に単価既知、単一不可逆購入、比較同一費用・同じ実用可能な経路、正しい閾値を実行した条件下のみ成立。任意の失効・再入場・変動負の節約・予算超過・真の計算時間を含めた保証ではない。誤予測を無条件信頼して1eventで購入Kを払う方式はK→∞で費用比無上限。予算/負節約エラーはledger不変。

Rust独立試験は各2/2 release合格。シミュレーションと実Runtimeを区別。親fixtureのv0.6 bounded実経路3072観測・384回真正再生は、実際の通常Rust再生を「論理的にL更新後に行う」試験であって実時間の非同期回復を計測していない。真正な履歴のない場合はzero capへ戻せない。物理・災害予測の安全保証にはならない。

## 有限シナリオ木とベンチ

既知の有限候補分岐木に対し、行動を現在のnode観測後・未来child入力前に選ぶためmin_a max_child順が妥当。復帰費と締切、cp/logの同じprefixを検証。真の未来は知らないが分岐候補集合自体が既知との仮定がある。状態は2次元x'=x+u人工参照で汎用外部入力のshape検証を提供しない（zipによる短縮等を避けるなら専用検証が必要）。DPと全列挙の最小評価値は一致すべきだが、最大値を左右しない枝で異なるargmin方策が同評価になり得る。未来要求の全候補を含む場合だけ頑健なminimax。

Holdoutはscalar費用proxy試作。`cost_forecast`は単純なsaving×forecast>setup/exitヒューリスティック、mを使う正式なPMWS CostLedgerの実行ではない。reactive comparatorは当該event前に真のnext transitionを参照する一歩先読み、guardは許容族のみ。clairvoyant optimalは真の未来を知る同モデル内でのDP。本計測の時間は計算波の実描画速度ではなくpolicy loopのみ。未知長と許容族の仮定が崩れるfamily breachは保証外の反例として保存し、late recovery/拒否を成功性能に換算しない。

## 一次資料と新規性

- Purohit, Svitkina, Kumar (2018), Improving Online Algorithms via ML Predictions: https://proceedings.neurips.cc/paper_files/paper/2018/hash/73a427badebe0e32caa2e1fc7530b7f3-Abstract.html — ski rentalの予測の正確さ/誤りに応じた競合解析。既存の閾値法と同族。
- Wei and Zhang (2020), Optimal Robustness-Consistency Trade-offs for Learning-Augmented Online Algorithms: https://proceedings.neurips.cc/paper_files/paper/2020/hash/5bd844f11fa520d54fa5edec06ea2507-Abstract.html — robustness/consistency下限を含む。WSGでは独自最適比や下限の新規性を主張しない。
- Mayne, Seron, Raković (2005), Robust model predictive control of constrained linear systems with bounded disturbances: https://doi.org/10.1016/j.automatica.2004.08.019 — 許容外乱集合に対する頑健状態不変性、再計画の先例。PMWSは専用の換算誤差と回復時間に対象を絞る。
- Aubin et al. (2001), Viability and invariance kernels of impulse differential inclusions: https://people.eecs.berkeley.edu/~sastry/pubs/OldSastryALL/AubinViability.pdf — hybrid viability/invariance kernels。安全閾値の保持を考える背景であり、PMWSが一般viability kernelを計算する主張ではない。
- Hong (2006), The Online Specialization Problem: https://doi.org/10.46298/dmtcs.359 — 初回setup・処理単価による特化選択。v0.6から引き続き関連。

以上、個別の数学や予測閾値は既往研究と近い。WSGでの研究対象は、観測契約の情報保持・誤差・真正再生と予測による経路費用の分離、先制ガードの適用条件を結合し検査する点に限定する。
