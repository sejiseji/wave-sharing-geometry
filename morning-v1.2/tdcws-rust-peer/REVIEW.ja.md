# TDCWS Rust独立査読（非公開）

対象 ../tdcws-rust-v0.1/src/lib.rs、src/bin/bench.rs、results/bench*.csv と元テスト。元コード・公開v1.0変更なし。

## 数理と契約

行列値は固定分母4（非零分子−16..16）を厳密整数として取り扱う。age=t−dで保存する数値は4^age倍した整数係数。二次再帰はscaled上の−16 old記憶項となる。任意Float64、実物理、無限時間、安定性を対象としない。

元Rustは旧スケジュールによる実値が格納済みのB軌跡全体を参照して、差分列の旧値が0でない場合にのみseedする。構造的B-prefix上界より狭い安全な集合。実軌跡を計算/保持せずに同じ判定を得られるとは主張できない。差分の伝播はAの有向outgoing、記憶二段、変更行recompute。符号変更・削除・追加は差分mergeに含まれる。B prefix/A suffixの順序は理論一致。dirty行は構造上可能な点で、値変化は必ずしも起きない。元cache値を丸ごとcloneし密配列を保持するため、支持の縮小と保持量の縮小は同義でない。

Scheduleはimmutable Arc、expected_oldの同一Arcを照合し、同値別インスタンスでも拒否。Cacheはoriginを所有し、更新後別Arcを保持、旧cacheは不変。キーは(s,d)×全r,t、age同一別dを混同しない。n/H変化は拒否。時刻外変更はその係数に影響しないが、全launch同時の更新はその変更が他キーの期間内なら影響し得る。Cache.get自体にexpected scheduleチェックはないので呼出し側がCacheと利用モデルの対応を外部で管理する必要がある。スケジュール版の永続化/分散/原子的なシステム更新は未実装。

## 独立テスト

- Python純整数・構造full B-prefixで2×2/H2の3,840スケジュール組の全92,160係数。安全81,376、dirty10,784（528は実値同一）。この数は構造prefixを使う理論検査であり、作者実B軌跡によるtighter判定の集計とは別。
- 外部Cargo path依存 crate、5テスト全PASS（release）。独立整数行列再帰から3,840組/92,160係数のold、update、freshを全照合、実B-prefixを使ったdirty/reuse/changed/bytes/delta統計も照合。observe直接観測は順序を反転して重複を1件追加した入力でも順序保持と値を照合。元実装のテストをimportしていない。
- 方向、分数、同age別d、−I記憶、source時刻0/終端、前後期間外の変更を独立fixtureで照合。不正n/H/辺値/重複/キー、Arc同一性、連続版更新とwrong origin、overflow時のimmutable旧cache保全を検査。
- 重要な実測反例：n3/H24、各分子≤16、最後の行列係数[3,−3,3]、大きい等値の現場3列。Direct sparse scatterは列順0,2,1で二つの正項和がi128上限を超えOverflow。Updateのrow-gatherは列順0,1,2で相殺してから加算するため正常値を返し、別の閉形式整数再帰と一致。各最終係数は数学的に表現可能でも途中のchecked積和で拒否し得る。両アルゴリズムの受理/拒否同値性は保証できない。両方正常に返せた場合のout exactnessと区別する（浮動小数点丸めの問題ではない）。

## 計測・再現性

作者のCPUベンチは(i)要求観測だけの持続直接observe（各s,dで最大tまで、3状態配列・実値active scatter、query順のgroup/sortを含む）、(ii)新scheduleで全応答cacheを再生成して同じqueryを読出し、(iii)既存cache更新・同じquery読出し。遅い各係数再走との比較ではなく、より強いfresh cacheを併記しているのは妥当。warm scheduleは既に構築、warm updateは旧応答保持。cold updateは旧/新schedule構築、旧応答生成、更新、queryまで。入力fixtureの生成・比較は外。反復7回median、2独立実行。計測順は方式ごとの固定群でローテーションなし、切替・allocation・負荷の影響は未統制。measuredの返却済み前回オブジェクトの破棄は計時外、実RSS/p95/max未測定。

独立Python verify_bench.pyで6ケースの全exact整数A/B軌跡からdirty/reused zero/nonzero/changed/delta entries/cache bytes/query数を独立算出し全CSV一致、別プロセスも非時間列一致。

- 疎・後半変更・全要求141,888：warm update1.010/1.002ms vs fresh1.321/1.187ms（約1.31/1.18倍）。observe1.976/1.708ms比較だけを掲げない。cold update1.749/1.672ms > fresh1.347/1.273ms。
- 疎・前半変更：warm update0.771/0.743ms vs fresh0.851/0.852ms。cold不利。
- 全要求・大変更：warm update1.076/1.036ms > fresh0.802/0.764ms。密な変更、長時間、全域では逆転。
- 64要求・32launch：warm update68.4/67.6µs vs observe156/157µs。ただしupdateは全141,888値を保持。4要求・2launch：warm update17.6/17.7µs vs observe11.4/11.6µs、変化候補0でもclone/scanにより不利。coldはいずれも不利。
- 密キャッシュ各2,270,208B（141,888×16、メタデータ等別）。旧・新が同時生存し最低4,540,416B、比較ベンチではfreshも生存し得る。スケジュール、差分索引、active sets、query/output Vec、allocator等は別。少数観測directは1launchごと3状態とquery groupingのみ。本番実RAM・ピークは未計測。支持率/再利用率はメモリ削減率ではない。

結論：既知時変線形再帰の厳密固定分母整数・全旧軌跡保持下での差分更新に限定すれば安全で再現性のある候補。計算費用と保持量には明瞭な負例あり。時間変動物理、任意float、強制イベントの一般合成、実災害/音響、無限時間、新規学術定理を主張しない。

再現: python3 exhaustive.py; python3 verify_bench.py; cargo test --release --offline。results/*.log。

最終README査読：sourceと対応して固定分母、Arc版、成功結果のみ厳密、checked受理差、実B軌跡前提、密cache・warm/coldと負例を明記済み。READMEと最終2ログの表は一致。README自体のSHAはresults/author-source.sha256参照。
