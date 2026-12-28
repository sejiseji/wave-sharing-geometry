# 適応選択 v0.2 独立試験（未公開）
v0.1の「正当性認証→有限候補の費用比較」を、実測表の独立ホールドアウトで試す。SCHEMA.md参照。計測器・solverを新規実装したわけではない。元データや公開Gitの変更なし。

## 独立試験
evaluate.py は訓練の同一family/harness/modeの近傍ワークロードから、準備費と照会1回あたり費用を予測し、宣言された予定照会数で比較する。真の未来の回数、holdoutの実測時間・誤差・fallback実績を予測に使わない。固定モデル内試験は明示オプションのみ。候補の数理契約が事前認証され、誤差上界と論理ピーク上界が指定予算内である場合に限り通常の認証ゲートを通す。認証なし/容量不明の費用実験は--cost-onlyで区別。タイミングが速くても正当な候補とは認定しない。

selftest.py は合成表でテスト時実測時間・実誤差・実回数を変えても予測不変、入力グループ照合、重複拒否、認証/誤差/ピーク不足の拒否、全候補なし、費用screenの別ラベルを確認。PASS。

## 物理ベンチの費用screenのみ（f64）
dcws-physics-v0.1/results/run1.csv、run2.csvから正規化。固定人工96×64セル、16源・12受信、12イベント/照会。実測f64誤差は離散演算の照合結果であり厳密上界ではない。actual_B/base_patch_Bは保持bank論理サイズでありピークではない。全候補の厳密認証・ピーク情報は未提供なので、certified=0、error_boundとlogical_peak_boundを空欄として費用screenのみ。モデルIDをまたいだ独立検証ではない。

初期の規則: q=1、16の全H/variant仕事を訓練（6仕事、各8回測定）。q=4の全H仕事をholdout（3仕事、各8回）。各候補の測定範囲は単独方式での準備＋全照会、皆同一のグラフ定義作成費を外す。多始点supportとdenseの準備/照会内訳はrawにないため総時間をqueryに計上。prep_unit_solvesは銀行前計算で実際使った単位応答solve回数、fallbackは0（DCWS suffixは真Aを事前計算しており近似拒否ではない）。直計算の照会solve数は実照会数と等しい。potential edges上限を特徴量とする。

|宣言したq/variant|実際q|H32|H64|H96|
|---|---:|---|---|---|
|4（バッチ数既知）|4|multi-support 2.783ms|multi-support 10.588ms|multi-support 22.698ms|
|1（回数過小）|4|同上|同上|同上|
|16（回数過大）|4|DCWS 3.578ms|DCWS 14.655ms|DCWS 52.704ms|

実測最安方式は3シナリオとも多始点support。初期予測を16と外した試験では最安比1.286/1.384/2.322倍遅く、事前準備が過剰となった。この反例は物理モデル一般の最適方式でもない。H/variantごとの3点だけ、同じ壁系譜、8回の測定は独立仕事数ではない。予測器を後から再調整していない。JSONに単純direct・A-bankの比較も収録。

同じ準備を複数問い合わせで使える場合の戦略変更には、先に払った準備費と実際の銀行保持時間、撤退/切替費のログが必要。現試験は初回一括方式選択、途中で動的に方式を切り替える実測ではない。

## 再現
```sh
python3 selftest.py
python3 normalize_physics.py physics-known.csv ../dcws-physics-v0.1/results/run1.csv ../dcws-physics-v0.1/results/run2.csv
python3 evaluate.py physics-known.csv --allow-fixed-model --cost-only
# --forecast 1 または16をnormalize側へ渡すと未知反復数の反例
```

## 正確dyadic実装の独立資源制約つき選択
dcws-rust-v0.1/results/benchmark-runs.csv のcoldのみ546行（13仕事×7方式×6測定、独立プロセス2回）を評価。warmはすでに銀行を保有する別契約なので混ぜず、公開coreのf64も混ぜない。13仕事は同系列リングの人工例。rawのlineageラベルに加え、同じサイズの基底リングが学習・testに跨らないよう N=32/64/96/128の4グループを一本ずつ完全holdout。他3グループのみ訓練、全foldを報告。familyが訓練にない場合だけ同じi128実装/計時境界の全familyにpool。差分非零数を特徴に追加（幾何から利用前に得る）。edges特徴はn+差分非零数という保守的上界で実辺数ではない。既知バッチサイズを予定回数とするため、将来の不明反復に対する評価ではない。4つの容量上限をすべて記録し、後からよく見える上限を選ばない。

認証条件: exact方式は離散算術内の上界0、近似方式は入力で宣言されたbudget以内（拒否値は厳密直接fallback）。raw max_actual_error/max_returned_bound を予測に使わず照合専用。raw全trueを要求し、失敗があれば評価全体を止める。資源は作者の構成・出力数に応じた保守的数値配列見積り logical_peak_estimate_B のみ。共通モデル/引数や実allocator/RSSを含まない。これは限定的な配列予算評価で一般運用の安全なRSS保証ではない。actual batchに必要な出力数を事前に固定。出力総数が未知の場合はピークを再認証する必要あり。

|論理配列予算|可行/13|拒否|heuristicが最安|最安比平均/中央値/最悪|
|---|---:|---:|---:|---|
|16 KiB|4|9|4/4|1.000 /1 /1|
|128 KiB|12|1|9/12|1.038 /1 /1.412|
|1 MiB|13|0|11/13|2.070 /1 /13.977|
|16 MiB|13|0|11/13|2.070 /1 /13.977|

全候補の認証に関する観測不一致0。直接fallbackの実解法回数はrawのfallback_solvesを用い、非fallback直接回数はdirect_solves−fallback_solves。前計算solve数と別。結果JSONに個々の観測/準備/収録容量を保持する。

単純baseline比較（各baselineが可行な共通仕事での実測時間総和比 heuristic/baseline）:
- 16KiB: direct 1.000（4仕事）、support .913（4仕事）、A-cacheなし。
- 128KiB: direct .822（12仕事）、support 1.0105（12仕事）、A-cache .164（1仕事のみ）。supportの方が総時間で1.05%速い。最安比平均はsupport1.120対heuristic1.038だが、それぞれの仕事を等しく重み付けした別指標。
- 1/16MiB: direct .346、support .422、A-cache .802（各13仕事）。しかし worst比13.977は構造ゼロのlong_zero_24にA-bankを選んだため。平均2.070はこの単一外れ値に強く支配されている。残り12仕事の平均比は約1.077。support単独の最悪比4.690より大きい。従ってこの学習ヒューリスティックの無条件採用は不可。安価な構造ゼロpreflightを必須にする案を別未見配置で検査する必要がある。現在のholdoutに後付け改善を入れない。

再現: python3 evaluate_exact.py ../dcws-rust-v0.1/results/benchmark-runs.csv --output exact-final.json; python3 summarize_exact.py 。exact-final.json、exact-summary.json、exact-final.log、exact-source-sha256.txtを参照。

## 非局所Padé型の数値認証付き費用screen（別測定）
N512、H64、8源4受信、4固定variant、9イベント/照会、far/mixedとtol1e-6/1e-3の固定同一系譜。非局所のため単純空間因果支持は使えない。外向丸めで全返値を認証したdirect/A-bank/ECWSのみを候補に含める（無認証plainを除外）。rawのmax_discrepancyは真値誤差でないのでactual_errorは空欄、max_bound≤tolとunresolved=0は全行検査。保持容量以外のピークが未知なので厳密資源ゲートは通さない。q=1,16の8仕事で費用予測、q=4の4仕事をholdout（各6測定）。予測器はfar/mixed×tol毎に訓練する。
- far（どちらのtolも）ECWSを選択、測定最安と一致。
- mixed（どちらのtolも）認証directを選択、測定最安と一致。
4/4。ただし固定系譜、独立新モデルなし。ECWS fallback solveと拒否値の実測を収録。相反等の証明や認証範囲は元研究を参照。このscreenは総ピーク未確認のためデプロイ判断には使わない。
再現: python3 normalize_nonlocal.py nonlocal.csv ../dcws-physics-v0.1/results/nonlocal-run1.csv ../dcws-physics-v0.1/results/nonlocal-run2.csv; python3 evaluate.py nonlocal.csv --allow-fixed-model --cost-only 。nonlocal.jsonとSHAを参照。
