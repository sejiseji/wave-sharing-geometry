# WSG core API（v1.0-rc.1）
Rust標準ライブラリのみ、ネットワーク不要。格子に限らない、有限・固定・線形のスカラー波応答の研究用ライブラリ。本番安全用途には未検証。

## 入口
- Model::new(vertex_count, edges, beta): 頂点IDは0..vertex_count。辺は一回だけ (u,v,weight) として供給。自己ループ・重複・無効な重みは拒否。重みは有限正値、辺なしはリストに含めない。beta>=0かつ安定性の十分条件を外向きに評価して検査。
- Model::prepare(sources, receivers, horizon, automorphisms, strategy, logical_budget, expected_queries): source/receiver IDは集合内で重複禁止、順序を保持。horizon>0。自己同型は頂点置換を列で渡す（空列でも同一性と相反性の条件は利用可能）。不正な置換・重みを保存しない置換・生成群上限は拒否。受信点集合が置換で閉じる必要はない。許可された代表は全頂点集合の合法な同値類内に取る。
- Event { source, delay, gain }: sourceは宣言済み、delayは0以上horizon未満、gainは有限。時刻0は零初期状態からの注入直後。
- Prepared::query(model, events): 戻り値 output[t * receivers.len() + j]。Preparedが保持する同じModelのクローンは利用可能。別生成のModel（同じ値でも同一性なし）は拒否する。変更した地形・境界・点集合・horizonを使うときは再準備する。
- Model::direct(sources,receivers,horizon,events): 直接計算の便宜API。
- Prepared::stats(): 選択戦略、代表計算回数、代表ペア数、論理キャッシュバイト、保持予約容量、明示配列の作業量等。

## 戦略
Direct: 全時刻の直接計算。Zero: 全許可ペアについてHの範囲に到達可能な支持がないことを検査したときのみ厳密な0を返す。Dense: 全ペア密応答。Support: 各ペア厳密ゼロ前置除去。Quotient: 代表密応答。Composed: 代表＋支持制限。Auto: 照会予定数・粗い演算量・論理予算に従う保守的選択。全場相当では直接経路を優先。選択された方法はstats.strategyに表示。最速選択や同じ照会分布を保証しない。明示キャッシュが予算等を満たさない場合はErr、Autoは適格な候補を比較して選ぶ。

## 条件と資源
論理キャッシュBには波形係数・代表行・索引を含む。Model、アロケータ、作業一時配列、出力、余剰予約容量は別指標。stats.retained_capacity_bytesはPreparedの所有領域の明示的な容量などを数え、共有Modelは除く。作業配列指標は要求配列を対象とし、実ピークRSS/全割当を保証しない。公開定数で個別サイズ・組合せ仕事量に保守的上限を置く。これはCPU時間の保証や無信頼入力サービスの防御を保証するものではない。信頼済み・管理下の研究用データに限定。巨大な有限gainでも浮動小数点の中間演算順により方式ごとの受理/拒否が異なる場合がある。非有限の観測値は有効な結果として返さない。エラー条件と範囲はソース・独立QAを参照。

## 実行例
cargo run --manifest-path quickstart/Cargo.toml --release --offline --locked --bin wsg-quickstart
cargo run --manifest-path quickstart/Cargo.toml --release --offline --locked --bin hide_and_seek -- open
cargo run --manifest-path quickstart/Cargo.toml --release --offline --locked --bin hide_and_seek -- closed

前者は合成環状グラフ、後者は架空ゲーム信号。現実の音響・津波をシミュレートするものではない。直接法との観測比較を出力し、閉扉で遮断された受信点の応答が0、変更モデルへのキャッシュ再利用拒否を確認する。
