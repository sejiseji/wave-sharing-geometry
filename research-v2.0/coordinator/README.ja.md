# 同期復帰・論理資源コーディネータ (v0.8 研究)

変更のないv0.6 HybridRuntimeをプライベートに所有する外部補助クレート。今後の排他制御・予約審査の土台として、既存の正確な投影と復帰の成功前に源を落とさない。コスト予測の採用・選択方式のスコアとは独立の検査。実行時間や最大RSSの保証ではない。

## 契約とAPI
`Coordinator::start(a,b,c,x,Limits{max_logical_slots,max_replay_steps,max_replay_scalar_ops})` は Model::new で不変のタイムラインを構築。入力次元と時刻毎の保守的な演算量をprefix sum化（u64検査付き）。`timeline()` は読み取り専用Arcであり、認証済み観測契約のコンパイルに使用できる。呼出側が別の状態・履歴・チェックポイントを渡すAPIはない。

- `enter_reduced(plan,retention)`: 現在状態と候補の保持量を先に検査。古い源を維持/新しい完全チェックポイントに更新の両方がありうるので両方の上限を満たす必要あり。意図的な過大拒否あり。
- `advance(input)`: 正しい入力次元、次の時刻の資源と復帰可能な情報源を先に検査。失敗時に状態・保持された入力・時刻を進めない。
- `enter_direct()`: 本物の数値復帰を同期実行。成功時のみ保持源が消える。失敗時は現状態・保持源をそのまま保持。
- `receipt()`: 診断用の現在状態（mode, epoch, generation, rank, logical_slots, reserved_direct_slots, replay_steps, replay_scalar_ops, source）。認可トークンではない。古いreceiptを渡すAPIなし。
- 各操作直前、privateの実Hybridによる保持checkpoint/input/logical_slots/source有無の値と、内部で追跡したanchorおよびprefix差分を照合。不整合ならSourceMismatch。実操作後にはdebug assertionも実施。
- 不完全座標だけになってしまう源破棄は拒絶。全ランクで履歴無しにしても、次のadvanceで不完全ランクへ移るなら拒絶。明示的な不可逆圧縮を許可するモードは設けていない。

## 単位付き上限
タイムライン t の全状態次元 n_t、入力次元 m_t、現在rank r_t、実際の保持源のepoch a とする。
- 定常論理スロット L_t=r_t+n_a+Σ_{j=a}^{t−1} m_j。保持源無しなら r_t。別途、復帰後の定常全状態 n_t も同じ上限内とする（max(L_t,n_t)）。同時ライブ配列や割当容量ではない。
- 保持入力ステップ t−a。入力次元0のイベントも数える。
- フルリプレイの Rat 乗算・加算の呼び出し上限 W = Σ_{j=a}^{t−1}[2 n_{j+1}(n_j+m_j)+n_{j+1}]+2r_t n_t。各Sparse::mvの係数1個あたり乗算＋加算2回以下、A*x/B*uのベクトル和にn_{j+1}加算、最後のbasis projection equalityに最大2r_t n_t回。ゼロ係数/値でスキップしても安全な保守側。v0.6の実装に対する上限であり、将来の変更時に再検査必須。
- 上記Wは算術呼び出し数のみ。GCD、整数演算内部、allocation/copy、係数走査、検証済みplanの構築・factor・full rank recovery等は別。特に空ランクや次元0でもtime及びメタデータ費用が残る。履歴有無の実照合は保持ステップに比例する走査を含む場合がある。
- 全ランク収容源ではリプレイ不要（W=0）。履歴保有状態では全ランクで実際にリプレイしない場合も上限を予約する保守策。入力列の不正・overflow・各限度を別々に拒否する。

## 源の存在 ≠ 数値復帰の成功
非観測成分にRat範囲外の振幅が生じる場合、縮約計算が成功し続けても実復帰は算術エラーで失敗する。試験で確認し、状態・源・時刻を変更せずに失敗を返す。保有を数値的可復帰の証明にしない。予約は自動再生や復帰成功を約束するものではない。

## 再現
Sibling `../runtime` に凍結v0.6のruntimeクレートを配置、依存Rust標準のみ。 `cargo test --offline --locked -- --nocapture` / `cargo test --offline --locked --release -- --nocapture`。7統合テスト、うち60可変次元の系・180回独立整数直接計算照合。3別上限の境界、次ランク欠落、隠れ振幅の実失敗、foreign/early plan、入力次元ミス、空次元・空期間、rebind/replay reanchorも検証。
