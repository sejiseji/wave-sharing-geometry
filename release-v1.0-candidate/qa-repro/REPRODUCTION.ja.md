# 独立再現査読（非公開）

- v0.5 private Git HEAD `a5a348b3393f35d877be8443b5ee8cd7e6519cff` は変更なし、作業ツリーclean。
- `environment.txt` は独立実行環境。別ディレクトリのRust/LeanツールチェーンをPATHに指定した。新規パッケージ取得・インストールなし。
- 手作業再現のソース・ロックのみを新規一時ディレクトリへコピーし、空のCARGO_HOME、CARGO_NET_OFFLINE=true、`cargo test --offline --locked` を各Rust crateに実行。quickstartは `cargo run --release --offline --locked --bin wsg-quickstart`、ゲームは同様に `--bin hide_and_seek -- open` / `closed`、水波は `--bin wsg-water-benchmark` / `--bin compare`。Leanは `lean -o GraphFoundations.olean GraphFoundations.lean`、続いて `LEAN_PATH=. lean FiniteExample.lean` と `LEAN_PATH=. lean ReleaseContract.lean`。既存target/oleanを使用せず全PASS（手作業時点のcoreはコンパイル確認のみ。直後に追加されたcoreテスト10件は別コピーverifyでPASS）。
- 手作業再現の水波比較CSV243行は、既保存run1に対してタイミング3列を除く全16列が完全一致。最大絶対誤差 4.82469966756e-18、独立参照CSVもbyte一致。タイミングは測定環境に依存し一致を求めない。
- **別のクリーンコピーの verify.py も13ステップ全PASS**。core10、独立QA9、security7、有理数QA24、水波4（計54 test）とQuickstart、ゲーム開閉、水波参照及び比較、Lean3ファイルを確認。`verify-full-source.sha256` はこの別コピーの対象ソース一式。同一環境・同一CPU上の再現であり、異なるCPU/OSや最低Rustバージョンでの動作は未確認。
- Leanは条件付き数学命題の再計算であり、Rust・IEEE-754・実物理・性能・実RAMの形式的検証ではない。`sorryAx`なし。極端な入力の方式間一律等価性、実災害の予測精度・運用、安全性、一般的な高速化、学術的新規性、特許性は未確認。研究用途のみ。
- 公開・外部送信・ライセンス付与・出願操作は一切行っていない。Gitタグ・リモート照合は親担当の別ゲート。

## 最終凍結版の追試（判定の正本）

- 最終 core lib SHA256 `366b58c978789fbd77ece816c924aa2b38c085ecba7f8f21c7402e6fccdc6f8e` を確認。水波担当の2回の計測を終えてから、別の新規クリーンコピー、空のCARGO_HOMEで修正済み `python3 verify.py --output <new-directory>` を実行。`--offline --locked`、Fraction生成2工程を含む **15ステップ全PASS**。ログは `final-verify.log` / `final-verify-logs/`。
- **55テスト全PASS**：core10・独立QA9・security8・有理数QA24・水波4。独立Fraction 24グラフの4283全ペア係数・1590指定ペア係数・380イベント観測・1882先頭ゼロ・1020距離証明書・195代表を検証し、Rust fixtureを再生成。Lean3ソースも新規コンパイル、sorryAxなし。
- 凍結版検証時のソースとロック、oracleスクリプトとfixture、verify.py のSHAは `final-source.sha256` と `final-verify-source.sha256`。検証後に候補側の31ファイルおよびverify.pyがすべて一致したことを確認。以前の途中スナップショットは `prior-snapshots/` に隔離。本節が最終判定。
- 凍結版の独立再実行は比較CSV243行、保存された凍結版run1と時刻3列以外の16列すべて完全一致。最大絶対誤差4.82469966756e-18。独立参照CSVも完全一致。再現性の判定は速度値を一致条件としない。
- 同一環境では受入条件を満たす。異OS、異CPU、最小Rust 1.86での動作は未確認。リリースライセンス・Gitタグ・公開承認は別ゲート。
