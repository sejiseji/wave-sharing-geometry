# v0.9：資源上限付き厳密候補観測ファサード

v0.8の厳密候補観測と実際の回復 Coordinator を単一の実行状態として接続した試作。先行版のコードと API は変更せず、新しい孤立したクレートに組み立てた。近似誤差、物理モデルの真正性、CPU時間保証は扱わない。

## 構成
- `GuardedRolling` は一つの実際の Coordinator と、その Timeline を使って検証した一つの immutable CandidateBank を非公開で保持。
- 候補行列を連結した厳密観測契約はファサード内でのみ生成する。Direct は選択候補だけ直接評価し、Reduced は union 出力から選択済み行ブロックだけ返す。
- 候補IDは時刻ローカル。現在時刻1種類の選択を確定し、同一の再読は許すが別候補・未来/過去の選択は拒否する。advance は現在の確定済み選択が必要。
- 許容済みの実際の入力のみ Coordinator に記録される。回復は同じ実行の全階数復号または真正なチェックポイント+実入力履歴だけ。
- 既存モデルの有理数算術上限により縮約・全回復が拒否される場合もある。回復源や資源の余裕があることと、回復成功は同じではない。

## 資源制限と真正性
Coordinator は次元の異なる3つの独立制約を確認する。
1. `max_logical_slots`：状態・チェックポイント・実入力履歴の有理数要素数、およびその時点の全状態を保持し得る必要要素数。
2. `max_replay_steps`：回復時に再生する実履歴のステップ数。
3. `max_replay_scalar_ops`：回復時の有理数の加算・乗算呼び出し数の保守上界。

これらはRSS、最大一時メモリ、CPU時間、planやbankの構築費とは異なる。候補矩陣と union は各々保持する。契約構築の失敗も拒否するが、契約構築費の上限をこの3制約で保証しない。

Receipt は実際の私有状態を監査する読み取り専用報告。予測計算費・Receipt・ユーザー申告によって資源枠または回復の権限が与えられることはない。操作ごとに Coordinator が自身の最新状態を再検査し、成功した場合のみ進める。縮約により全状態の回復条件を失う場合は明示的に拒否する。ただし数値上限による後の回復失敗まで防ぐことはできない。

## API
```rust
use wsg_guarded_rolling::{GuardedRolling,Limits,HybridRetention,Strategy};
let limits=Limits{max_logical_slots:100,max_replay_steps:2,max_replay_scalar_ops:10000};
let mut run=GuardedRolling::start(a,b,dims,families,&x0,limits)?;
let y=run.reveal(0,id0)?;
run.enter_reduced(Strategy::Coordinate,HybridRetention::Replay)?;
run.advance(&u0)?;
let receipt=run.receipt()?;
let y=run.reveal(1,id1)?;
run.enter_direct()?;
```

## 再現
```sh
cargo test --offline --locked
cargo test --release --offline --locked
```
依存する `runtime` と `coordinator` はこのクレート内の相対パスで固定。runtime はv0.8のCandidateBank公開読み取り用アクセサ4件の visibility のみ変更（宣言済み行列・行ブロック・検証済みplan生成、実行状態や観測結果は公開しない）。Coordinator と runtime を同じ package instance として使う。

8テスト、480件の独立直接観測照合。資源上限による実行拒否、古いReceiptで許可が得られないこと、真正な復号・再生、回復源がある場合でも数値上限により拒否される例、誤った候補IDや入力、全状態回復用枠の必要性、拒否時の状態・時刻・選択・Receipt保持を検査。
