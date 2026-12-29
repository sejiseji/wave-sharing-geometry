# v2 acceptance 性能補足（v0.8 final exact rolling）
凍結済み最終source hashについて、同一run1/2.csvから各profile×variant全63組の成功試行 wall/bank/start/enter/return/advance/reveal の median(p50)、nearest-rank p95、最大値を計算。全拒否件数と理由を別列に保存。n=14の場合nearest-rank p95は最大値と同一で、安定したtail性能推定ではない。全試行拒否の組は空欄。成功試行に混ぜない。

|条件|方式|p50 wall µs|p95/最大 µs|
|---|---|---:|---:|
|隔離部屋総和|RowSpace stay|118.4165|139.749|
|隔離部屋総和|RowSpace return|240.834|332.667|
|局所疎角|native direct|120.1055|142.252|
|局所疎角|Coordinate stay|71.083|95.71|
|候補16移動|Coordinate stay|333.874|381.582|

別の2プロセスで同一ハーネス全体を macOS /usr/bin/time -l 測定。両回 maximum resident set size 12,107,776 bytes、peak memory footprint 11,403,600 bytes（OSの異なる指標）。これは全63条件・すべてのruntime variant・fixture/独立oracle・共通Timeline・出力等を含むプロセスhigh waterであり、個別方式のピークRSSでも、状態数のmemory換算でもない。既存の論理state/bank slotsとは分離する。小模型実測であり、本番ゲーム実時間deadline、モバイル端末性能、災害用途の計算性能は保証しない。

再現: python3 acceptance.py → results/latency.csv。最終release bench08を /usr/bin/time -l crate/target/release/bench08 として別プロセス2回起動しstdout/results/rss-run*.csv、stderr/results/rss-run*.timeへ。今後は独立した各方式のRSSと実環境でのp95/p99をより多い反復で測ることが課題。
