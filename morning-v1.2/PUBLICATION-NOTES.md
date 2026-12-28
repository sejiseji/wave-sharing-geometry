# 公開用コピーの整合性と研究履歴 / Public copy integrity

このコピーは午前研究アーカイブ v0.2 を元に作成しました。原著のRust/Python/Leanソース、全CSV、数値JSON、外部依存の元LICENSE/NOTICE、旧研究のハッシュ台帳を維持しています。公開意図・ライセンスの説明をトップREADME・再現手順で更新し、明示ライセンスを追加しました。プライバシーのため以下のログのみ環境固有のパス接頭辞を伏字にし、各変更ログの先頭に公開用ログである旨を追記しました。測定値、test result、警告・失敗の内容は変更していません。

- `[bundle-root]/`: 元のローカル研究ディレクトリの接頭辞を置換。
- `[verification-work]/`: 一時検証環境の接頭辞を置換。
- ツールの一般的なパス検出用の正規表現や再現用の一般的な一時ファイル名は元環境の識別子ではないので保持。

`MANIFEST.sha256` はこの公開版の現存ファイル（自身を除く）のSHA-256で、元の非公開アーカイブの全体台帳を再使用しません。個別の旧研究 `snapshot.sha256`、`review-snapshot.sha256`、`pre-audit`、`pre-dinic`、`final-verification/inventory.json` 等は、当時の入力/未伏字ログの記録であり公開コピーの完全一致を保証するものではありません。元の記録を都合よく書き換えず保持しています。現在のソース/CSV照合は、再現スクリプトで明示登録された台帳およびこの公開版MANIFESTを使ってください。再現実行により新たに生成したログを公開する場合も別途パス等の点検が必要です。

非公開元アーカイブは未変更。結果や速度を再測定したという意味ではありません。公開候補のライセンスはトップREADMEとLICENSEを参照。第三者原文や生測定ファイルは同梱しません。

## 伏字を施したログ

- `adaptive-plan-v0.3-preflight/build.log`
- `adaptive-plan-v0.3-preflight/tests.log`
- `dcws-physics-v0.1/results/build.log`
- `dcws-physics-v0.1/results/nonlocal-build.log`
- `dcws-physics-v0.1/results/nonlocal-small-build.log`
- `dcws-rust-peer/results/adversarial-baselines.log`
- `dcws-rust-peer/results/adversarial-debug.log`
- `dcws-rust-peer/results/adversarial-release.log`
- `dcws-rust-peer/results/adversarial-sparse-debug.log`
- `dcws-rust-peer/results/adversarial-sparse-release.log`
- `dcws-rust-v0.1/results/bench-build.log`
- `dcws-rust-v0.1/results/initial-tests.log`
- `dcws-rust-v0.1/results/pre-sparse-refactor/tests-debug.log`
- `dcws-rust-v0.1/results/tests-debug.log`
- `dcws-rust-v0.1/results/tests-release.log`
- `ecws-rust-v0.1/results/pre-audit/tests-debug.log`
- `ecws-rust-v0.1/results/pre-audit/tests-release.log`
- `ecws-rust-v0.1/results/tests-debug.log`
- `ecws-rust-v0.1/results/tests-release.log`
- `final-verification/019-cargo.log`
- `final-verification/020-cargo.log`
- `final-verification/021-cargo.log`
- `final-verification/022-cargo.log`
- `final-verification/023-cargo.log`
- `final-verification/024-cargo.log`
- `final-verification/025-cargo.log`
- `final-verification/026-cargo.log`
- `final-verification/027-cargo.log`
- `final-verification/028-cargo.log`
- `final-verification/029-cargo.log`
- `final-verification/030-cargo.log`
- `final-verification/031-cargo.log`
- `final-verification/032-cargo.log`
- `final-verification/033-cargo.log`
- `final-verification/034-cargo.log`
- `final-verification/035-cargo.log`
- `final-verification/036-cargo.log`
- `taws-rust-peer/results/adversarial-debug.log`
- `taws-rust-peer/results/adversarial-release.log`
- `taws-rust-v0.1/results/test-debug.log`
- `taws-rust-v0.1/results/test-release.log`
- `taws-weighted-peer/results/adversarial-debug.log`
- `taws-weighted-peer/results/adversarial-release.log`
- `taws-weighted-peer/results/pre-dinic/adversarial-debug.log`
- `taws-weighted-peer/results/pre-dinic/adversarial-release.log`
- `taws-weighted-v0.1/results/test-debug.log`
- `taws-weighted-v0.1/results/test-release.log`
- `tdcws-game-hearing-v0.1/results/build.log`
- `tdcws-overlay-peer/results/adversarial-debug.log`
- `tdcws-overlay-peer/results/adversarial-release.log`
- `tdcws-overlay-v0.1/results/test-debug.log`
- `tdcws-overlay-v0.1/results/test-release.log`
- `tdcws-rust-peer/results/rust-exhaustive.log`
- `tdcws-rust-v0.1/results/test-debug.log`
- `tdcws-rust-v0.1/results/test-release.log`
- `wsg-adaptive-api-peer/results/test-release.log`
- `wsg-adaptive-api-v0.1/results/check.log`
- `wsg-adaptive-api-v0.1/results/tests-debug.log`
- `wsg-adaptive-api-v0.1/results/tests-release.log`
