# WSG v0.7 独立 rolling safety/cost simulation
人工スカラー離散包絡だけを検査。実波・HybridRuntimeのオンライン切替そのもの・実時間期限を検証しない。Horizon はオンラインに知らせず、各ステップの費用とモデル家族、固定許容値、回復リードだけを使う。10固定条件、4種seed、5方式、2独立プロセス=400行。生ログのpolicy traceと費用・安全カウンタは同一。seedは交互の遷移位相を選び、固定家族では重複するため40独立物理モデルという意味ではない。

## 比較の定義
- 現在状態はdirect (D), compact (Q(error)), recovery (R(error,remaining))。compact誤差は ceil(g*error)+increment に飽和する独立整数計算。directは正確。入口誤差0、復帰開始時点からlead遷移後の観測までcompact、次時刻direct。回復の成功はこの人工モデルの仮定であり、実ランタイム認証ではない。
- 料金はどの方式も毎時刻直接rateまたはcompact rate、各入場でsetup+exit reserveを全額課金（実際に復帰せず終了しても同額）。追加料金を払わない見せかけ比較はしない。単位は無次元cost proxy、時間や電力ではない。
- reactive_threshold: 家賃差額の累積が固定費に届いたら入場、現在知らされた実遷移が次の許容超過を招く直前に回復開始。予測のない正当な比較方式だがリード考慮なし。
- cost_forecast: 固定事前forecast回数×現在節約額が固定費を上回れば入場。将来の家族・誤差を考慮しない。compactが赤字なら復帰開始（全方式共通）。
- guard_threshold / guard_forecast: 同一入場規則に、実際のwsg_rolling_safety::SafetySchedule.decideを適用。家族の最大包絡について独立の整数再帰を実行し毎回decision完全一致を assert。lead+1先まで安全なら継続、lead先までしか安全でなければ回復開始、lead先も保証不能なら失敗扱い。現時刻の許容超過出力は拒否する。
- oracle: 実際の全未来の遷移・費用・horizonを知る動的計画。direct、compact、recoveryの同じ操作・費用で完全安全な経路を最小化。後知恵比較に限り、online保証ではない。入場直後に回復開始する選択も許す。既知の安全な全期間終了も許すため保守guardより有利。
- 計算ループの壁時計は実Rust実行であるが、独立再帰照合・文字列trace・schedule構築等を含む。実ランタイムの処理削減率や本番microbenchmarkとして用いない。

## 反例と結果（各seed平均、1プロセス、2回目も同じ）
- 家族内9条件ではguard2方式の全出力が誤差許容内、拒否・late recoveryゼロ。家族外の突発gain増幅は別条件。guardは超過4観測を拒否、late recovery1、出力違反0。家族外で安全かつ可用である保証はない。
- slow_accumulate (30観測): reactive_threshold違反6、cost_forecast違反23、guard閾値/予測0。直接cost360、guard閾値198、guard予測180、oracle180。
- gain_switch: 2/5違反をguardで0に。direct312、guard閾値197、guard予測166、oracle90。保守的な家族推定は大幅な機会損失を招き得る。
- long_lead: reactive8/30違反、cost予測21/30違反、guard0。
- unsafe_entry: reactive8/16、cost予測14/16違反、guardは最初からdirectを維持。direct160、oracle157。guardは無理な入場を避ける。
- stable_long: direct420、guard閾値180、guard予測164、oracle164。long_underforecast: 予測短すぎるとguard予測440、guard閾値170、oracle146。短期間・費用過大では閾値もdirectより不利（short_unknown 72対48）。
- 低costでも違反/拒否出力があるセッションは完全安全の費用比較に含めない。summary.csvはcomplete_safe_trialsと安全試行だけのoracle比を分離。
- fee reserveを固定とした人工算定であり、一般的競争比を証明しない。回復リードを無視する現実装では契約が壊れる例を示すことが主目的。

## 再現
Cargo.toml、src/holdout.rs、src/main.rs、safety dependency同一SHAのsource。cargo build --release --offline、target/release/rolling_holdoutを別プロセスで2回実行しresults/run1.csv,run2.csv。python3 summarize.pyで集約と全trace一致検査。結果はモデル家族・量子化・費用・遷移についてのみ。
