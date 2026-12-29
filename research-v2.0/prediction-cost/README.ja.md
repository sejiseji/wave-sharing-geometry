# PMWS-022 — Prediction-Mediated Wave Sharing（予測介在波共有）

ACWS-021 の限定された一回切替に、最終総節約額の二値予測を加える。新しい波動方程式や予測精度の保証ではない。Purohit, Svitkina, Kumar, “Improving Online Algorithms via ML Predictions” (NeurIPS 2018), §2.2 の決定論的 ski-rental の既知の整合性・頑健性トレードオフを、イベント前に判明する非一定の整数節約額とACWSの費用勘定に適用する。 [原論文](https://proceedings.neurips.cc/paper_files/paper/2018/file/73a427badebe0e32caa2e1fc7530b7f3-Paper.pdf)

## 成立条件
- 全期間を通じて直接・共有両経路が独立に成立し、一度購入した後は不可逆、再切替なし。
- K=準備+必須の正確復帰費（あるいは双方の共有経路に同額を課金する予約費）+固定保存費。一定。
- イベント i の直前に d_i と s_i（共有費＋継続保持費）が判明し、整数 Δ_i=d_i-s_i≥0。直接費にも必要な予約を含める。
- 総期間・総節約額S=ΣΔ_iは未知。開始前に予測 Buy（S≥K）/Rent（S<K）と整数 m≥1 を固定。途中更新なし。
- 共通基礎費 B=Σs_i。オフライン最適は B+min(S,K)。一回途中購入は非負の過去の差分を余計に払うため、全直接または最初から共有が最適。

## アルゴリズムと定理
閾値 T=ceil(K/m) (Buy) または mK (Rent)。購入前の既払い差分 R に対し、イベント**前**に R+Δ_i≥T なら K を払い共有、そうでなければ直接。購入後共有を継続。K=0なら最初のイベントで無料購入、イベント0なら購入なし。巨大なΔでも閾値を越えるイベントの直接費は払わない。

Lean の `robust` は任意予測に対し ALG≤(m+1)OPT、`consistent` は正しい予測に対し m ALG≤(m+1)OPT を、ゼロ最適値でも除算せずに保証。`offline_lower` は OPT≤ALG。Bを含む全費用の主張。m=1でACWS、mを増やすと正解時1+1/mに改善する一方誤予測の上限m+1が悪化する。

証明: 購入しない全区間で S<T の場合、超過費はS。買う場合の購入前差分R<Tより超過費≤K+T−1。早い閾値では T≤K、m(T−1)<K≤mT、S≥Tなら min(S,K)≥T。正予測Buyでは min(S,K)=K。遅い閾値では T=mK、S<K の正予測Rentでは直接が最適。S≥Kなら超過費≤K+mK−1。これから各定理が従う。

## 実装
`pmws022-cost-gate` の `CostLedger::new(fixed,budget,prediction,trust_m)` と `propose(offer)`。固定予測・閾値を途中変更するAPIなし。u64チェック、m=0、負節約、費用溢れ、予算超過を拒否。R+Δの計算溢れを避けて残差T−Rと比較する。Proposalは純粋な仮勘定であり、実際のHybrid遷移の権限証明ではない。成功した実処理に対してのみ対応するhypothetical_nextを採用。拒否・失敗・再試行を跨ぐ競合比は保証しない。予測を更新したい場合は別契約であり既存定理を流用しない。
 
## 再現
Lean 4.19 Std: `lean PredictionCostWaveSharing.lean`（14定理、sorryAxなし）。
Rust: `cargo test --offline --locked --release -- --nocapture`。3テスト、202,150件の明示的な全購入位置比較。
Python: `python3 exhaustive.py`。2,249,856件の独立整数検査、結果は各 log。最悪比は有限列挙の観測値であり定理上の極値を推定しない。

## 負例・限界
K=100m、誤った短期予測で直前差分 mK−1 から購入する例は比 m+1−1/K。誤った長期予測で早いT到達直後に終了すると比m。信頼mを際限なく大きくすることに安全性の保証なし。Kの変更、後の負節約、状態破棄や復帰失敗、反復無効化、複数切替を含めると定理の仮定が崩れる。実時間・RAM等の異種量を無根拠に加算しない。Rust費用の代理値は計時結果の保証でない。波動の物理精度、誤差証明、経路の真正性、復帰可能性を予測で変えない。実行への適用は別の検証対象。
