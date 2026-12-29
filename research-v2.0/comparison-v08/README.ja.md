# v0.8 rolling exact benchmark — 2D lattice wave toy

実際の音圧、音響、ゲーム、災害波、音源再生ではない。2次元格子（最大25点、状態50、6–10ステップ）の人工線形波動風モデル。部屋分断は横方向隣接を削除、非局所は全点結合、切替gainケースは時刻別に状態更新を増幅する。fixture ID damped_aggregate は便宜上の名称で、実際の減衰はモデル化していない。入力2チャネル、厳密有理数。観測は点または領域の総和、一部多行パネル。

## 公平な比較
実測前にfixture SHA固定。7初期条件×9プロファイル×7方式×2独立プロセス=882試行。各反復で順番反転。実際の選択IDをcompilerに渡さず、宣言済み候補の全unionだけを使い、IDを時刻ごとにAPIへreveal。全計算値を独立の密行列直接演算oracleと厳密比較。
- native_direct: HybridRuntime、現在受信行のみ。bankなし。
- rolling_direct: bankを含むRollingRuntime、direct維持。
- row/coord_stay: RowSpace/Coordinate union contract、Replayなしで終了まで縮約。
- row/coord_return: 同様のunion contract、Replay保持、途中で一回明示direct返還。これは事前宣言した切替であり自動方式選択ではない。
- full_stay: Full union plan、Replayなし、全状態。点観測直接baselineより仕事が多い同等のunion API比較。
- 固定fixture/共通Timeline/oracle準備は計測外。bank作成（候補clone含む）、runtime start、plan compile/enter、復帰、advance、reveals込み、oracle照合時間を個別差引。rank/slotsは計測途中の論理状態（immutable plan/dynamics/bank、temporary workspace、heap overheadを除く）。rank minは各時刻を通じた最小で起動時圧縮率ではない。bankは候補とunion両方のコピーを保持し、union_entries×2がその論理rational数。RSSではない。

## 結果
882試行、742成功、11,270スカラー完全一致。140拒否すべてRowSpace denominator limit（5条件×2 row方式×14）。native/rolling direct, Coordinate, Fullは全試行成功。拒否を成功時間に混ぜない。
|条件|native direct µs|最良の縮約stay µs|
|---|---:|---:|
|isolated_rooms_sum|151.17|row118.42|
|local_sparse_corner|120.11|coord71.08|
|moving_corridor4|191.40|coord258.92|
|moving_corridor8|198.92|coord290.65|
|moving_corridor16|197.65|coord333.87|
|dense_sensor_panels|124.90|coord216.46|
|damped_aggregate|156.89|row128.56|
|switch_gain|79.27|coord100.40|
|nonlocal_edges|159.75|coord168.73|

候補4/8/16の同一力学・horizonケースではunion 1,760/3,520/7,040 rational entries、bankの複製込みは2倍。候補が増えるほど構築/union全体評価費が増え、現在の一点だけが必要ならnative directが勝つ。局所の疎受信の短い時間窓では約1.69倍改善した例があるが、結果は候補幅・地形・horizon・状態/観測次元・分母制約を強く受ける。
- isolated_rooms_sum row_stayは最小rank2/32、row_returnは途中復帰費50.77µs、全体240.83µs、peak logical slots46（直接32）。縮約の準備・実際の再生返還まで込みでは有利でない。各実際のreturn routeとstep数はraw logに記載。
- 正当でない候補ID、未来epoch、既決定候補の変更、別timeline、revealなしadvanceを独立に拒否。失敗後の時刻、世代、選択結果が維持されることを各caseで検査。

## 再現
最終core SHA manifestを確認し、src/bench08.rs→crate/src/bin/bench08.rs、src/holdout.rs→crate/src/bin/bench08_fixtures/holdout.rs。cargo build --release --offline --bin bench08 → target/release/bench08 を2回実行しresults/run1.csv,run2.csvへ。python3 summarize.pyで結果集約。測定は本機の小模型実測、一般速度保証なし。

最終 advance 形状/終端事前検査を含む版で同一凍結条件を2プロセス再実行。旧ソースの初回ログは prior-run*.csv として分離。
