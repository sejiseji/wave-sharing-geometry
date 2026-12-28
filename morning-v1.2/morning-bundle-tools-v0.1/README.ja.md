# 朝の研究束・独立再現手順（追加公開候補）

この補助スクリプトは研究結果を再現しやすくするためのものです。公開 v1.0 の変更や新しいリリースではありません。研究用、非武器・市民用途、災害予測の実用保証なし。研究の数理的成立条件は各 README を参照してください。

## 配置と実行

Python 3.9+、Cargo/Rust（各 Cargo.lock と互換の版）、Lean 4.19 相当（標準ライブラリ）。必要なコンパイラは別途準備します。依存パスを保つため、束のディレクトリを改名せず展開してください。スクリプトは標準 Python のみ使用し、インターネット接続を要求しません。Rust は `--offline --locked --jobs 2`、テストは2スレッド。測定用ベンチ、描画、音声生成、コード公開、依存取得は実行しません。

```sh
python3 morning-bundle-tools-v0.1/verify.py --root . --out ../wsg-verification
# コンパイラの場所が標準 PATH と異なる場合
CARGO=/path/to/cargo LEAN=/path/to/lean python3 morning-bundle-tools-v0.1/verify.py --root . --out ../wsg-verification-2 --strict --archive-license-check
# Release も再検査する場合（コンパイルが長くなる）
python3 morning-bundle-tools-v0.1/verify.py --root . --out ../wsg-verification-release --release --timeout 300
```

出力先は既存でなく束の外に指定します。既定では許可一覧にある研究ディレクトリを一時領域にコピーし、原本のCSV・ログ・ソースは変更しません。展開済みの**破棄可能な**束なら `--in-place-safe` でコピーを省略できます（信頼済みソースのみ。Pythonスクリプトが持つ相対出力はその破棄可能な束の内側に作られ得るため、原本には使わないでください）。Rustビルド領域とLean生成物は常に一時領域。`--inventory-only` は実行せずハッシュ・パス位置を調べます。ツールはセキュリティサンドボックスではなく、未知の外部コードには使わないでください。

* `summary.json` に PASS/FAIL/SKIP/UNAVAILABLE と各ログを記録。失敗は非ゼロ終了。`--strict` は列挙済みチェックの不足・未導入ツールも失敗にする（列挙外の旧研究はSKIP報告のみ）。
* `inventory.json` は選択された研究ファイルの相対パス・サイズ・SHA-256。保存済み `results/source.sha256` および明示登録した追加ハッシュ台帳の相対パスを照合。絶対パスや束外の参照は検査せず、SKIPと明記。履歴のスナップショットハッシュは現行ソースと混同しない。
* `absolute-path-review.json` はコード／設定に見つかったローカル絶対パスの**位置のみ**。ヒューリスティックなので完全な秘密情報検査ではありません。ログ、README、データに含まれる環境固有メタデータは別途点検が必要です。
* 保存CSVへの再検査（Python oracle、独立メタデータ検査）は数値・記録の整合性の検査であり、所要時間の再測定ではありません。実機性能・RSS・他環境での速度を認証しません。

## 依存配置・研究の区別

- `release-v1.0-candidate/wsg-core` : 公開 v1.0 Rust 実体。元の LICENSE/NOTICE を同梱し、元公開コミットと出典を保持すること。
- `overnight-v1.1/temporal-factor` : 既存の時間テンプレート研究。該当公開ブランチに由来する場合のみ、そのブランチの実際の LICENSE/NOTICE を同梱。由来と版を同時に明記。
- `ecws-theory-v0.1`, `ecws-rust-v0.1`, `dcws-rust-v0.1`, `dcws-rust-peer`, `dcws-physics-v0.1`, `dcws-physics-peer` : 固定演算子の定義・厳密試験・非局所物理反例。
- `tdcws-theory-v0.1`, `tdcws-rust-v0.1`, `tdcws-rust-peer`, `tdcws-overlay-v0.1`, `tdcws-overlay-peer`, `tdcws-game-hearing-v0.1`, `tdcws-game-hearing-peer` : 時変演算子・差分更新・ゲーム用例。
- `taws-rust-v0.1`, `taws-rust-peer`, `taws-weighted-v0.1`, `taws-weighted-peer` : 時変随伴・重み付き候補。
- `adaptive-plan-v0.1`, `adaptive-plan-v0.2`, `adaptive-plan-v0.3-preflight` : 選択方針（非拘束の予測）と真支持 preflight。
- `wsg-adaptive-api-v0.1`, `wsg-adaptive-api-peer` : 型付き別数値契約 API、独立統合・compile-fail テスト。
- `tecws-theory-v0.1`, `tecws-constant-mode-v0.1` : エネルギー契約候補と定数モードの限定拡張。

この追加公開候補の原著ソフトウェア・関連文書・人工例は明示的に [MIT](../LICENSE) の対象です。公開済み依存は実際の元ライセンスを親アーカイブで保持します。既知手法・論文は各研究READMEの出典を参照。第三者文献のコピーや無関係な記録は束に含めないでください。

### 由来の照合（2026-12-29 ローカル Git の追跡ファイル）

|対象|Git commit|対象 SHA-256|
|---|---|---|
|main の wsg-core/src/lib.rs|`c3b4bb51596895156208d97b346581e0e7a82ddd`|`366b58c978789fbd77ece816c924aa2b38c085ecba7f8f21c7402e6fccdc6f8e`|
|research/overnight-v1.1 の temporal-factor/src/lib.rs|`c29d1784e57461d1fa54f350f7a83c3f31bd1129`|`13a79c7baec036a4767db3e91f23fbd1ddc27b2a7fcae05e20db5aef610bd1a1`|

束の根にある `PUBLIC-DEPENDENCIES-LICENSE`, `PUBLIC-DEPENDENCIES-NOTICE.md` は `--archive-license-check --strict` で必須照合。両コミットの追跡 LICENSE は同一（SHA-256 `0676c1aafcda20a7d8a554921976840c9fdb2b3fced6d6b954a26c7ffb8ffcaf`）、NOTICE.md も同一（`fa06c87dda99c049ca2addc27bcb8e6758c41498762f5e5f4ec0276ad821b0ca`）。上記は実際のソース、ライセンスをローカルGitから読み取った値であり、ネットワーク上の現時点のリポジトリ表示を再確認したものではありません。出典: https://github.com/sejiseji/wave-sharing-geometry 。
