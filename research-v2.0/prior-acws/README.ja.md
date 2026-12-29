# ACWS-021: Amortized-Cost Wave Sharing（限定モデル）

WSGの共有計画へ切替える償却費用の選択規則。既存の rent-or-buy（ski rental）問題への帰着であり、競争比2自体を新規の数学結果とは主張しない。v0.5凍結物・公開版は未変更。

## 1. 費用契約・適用範囲

観測要求ごとの有効直接費を d_i、有効共有費を s_i とする。全て非負の整数で同一会計単位。s_i は共有計算の本体・継続する履歴や状態の予約/保存の費用を含む。直接経路から後で安全に切替えるために直接中も必要な予約/保存は d_i へ含める。比較対象の直接経路・共有経路は、観測契約・時刻・情報保持・正確性・資源上限を満たし、どの対象時点でもともに選択可能であることが**別途**確認されている必要がある。

共有の初回固定費 K = setup + mandatory_exact_return + fixed_reservation（正しい計画構築費、後で必須となる厳密復帰費の確定額、固定予約費）。復帰を出口で実施する場合も初回へ前課金して同じ合計を計上する。確定費でなく予約上限を使う場合、証明はオンラインとオフラインの双方が同じ全予約額を負担する**会計上の費用**についてのみ成立する。使わなかった予約を無料とする実時間の最適値への保証ではない。過去に払った構築費は新しい比較の費用へ二重に載せず、将来の増分会計を同じ基準で揃える。

以下の限定オンライン条件では、各イベントを処理する**前**にその回の d_i, s_i が既知、節約 Δ_i=d_i−s_i≥0、Kは固定。共有へ切替えたら区間末の既知復帰以外には切り戻さない。途中の無効化・再構築、情報源喪失、費用変更がない。形式証明の自然数は無界整数であり、Rustの u64 はcheckedで失敗を拒否する。

## 2. 既知の有限回数 N

一定費用 d, s なら

- 直接だけ: D=N·d
- 最初から共有: S=K+N·s
- 最適: min(D,S)

d≥s なら S≤D ⇔ K≤N(d−s)。d≤s なら直接が弱く優れる（K≥0）。同値ならどちらも最適、Rustの既知回数選択は Direct を採用。N=0 は直接費0、共有購入を行う必要なし。

d>s, K>0 の損益分岐回数は ceil(K/(d−s)) = floor((K−1)/(d−s))+1。加算 K+Δ−1 の overflow を避けられる。K=0 は1件でも要求が来れば即時購入可能、Δ=0かつK>0なら購入しない。

## 3. 未知の回数・各回の非負節約が事前判明

閾値規則：共有購入前の実際の累積差額 R=Σ_{j<i}Δ_j を保持し、現在イベント i で R+Δ_i≥K なら**その回の前**に切替えてKを計上する。そうでなければ今回も直接実行し R←R+Δ_i。切替後は以後の回を共有で処理する。一回しか購入しない。空の入力なら購入しない（K=0、Δ_i=0でも正しい）。

S_base = Σ_i s_i、T=Σ_i Δ_i とおく。任意の途中購入は K+購入前の累積Δ であり、Δ_i≥0 なので最初の購入より安くはならない。したがってオフライン最適額は

OPT=S_base+min(T,K) 。

閾値規則について、T<K なら一度も購入せず ALG=OPT。T≥K なら閾値到達直前に払った累積 R<K（K=0ならR=0）、ALG=S_base+R+K≤S_base+2K≤2·OPT。両方に同じ予約、出口復帰、共有の基底費を含む**総費用**の2上界である。OPT=0 も ALG≤2·OPT をそのまま使い、0除算をしない。例えば単位節約1、共有基底0、K=N=1000なら実際の閾値規則は1999、OPT=1000。上界の上限2に近づくが、現実の高速化・予測精度・他の方式選択条件を定理としていない。

## 4. Lean と Rust の区別

- Lean Stdのみ、`AmortizedCostWaveSharing.lean`: `known_break_even`, `direct_no_saving`, `offline_min_le_delayed`, `offline_min_le_direct`, `no_buy_before_break_even`, `online_excess_bound`, `online_excess_lower`, `online_two_competitive`, `online_not_better_than_offline`, `empty_horizon`, `free_setup`, `threshold_is_first` の12補題・定理。2つの境界外の例。no sorryAx。
- Rust `acws021-cost-gate`: `known_horizon`, `constant_threshold`, `CostLedger::new`, `CostLedger::propose`。各計算は checked u64。オンラインで負節約、費用/件数overflow、予算超過なら拒否。閾値比較は残額 K−R を用いて R+Δ の overflow を避ける。費用の提案（Direct/FirstShared/ContinueShared、費用、仮の次ledger）のみ返し、状態・観測・プラン・許可トークンは作らない。
- 外部の Hybrid Runtime で切替・観測・前進が実際に成立した場合に限り、呼出元が仮ledgerを採用する。失敗は提案の成立/購入とは扱わない。競争比は成功したモデル内の経路についてのみ成立し、予算拒否・切替拒否後の任意フォールバックについては保証しない。
- Python `exhaustive.py`: Lean/Rust を呼ばない独立参照。オフラインの全購入位置と直接-only を列挙して比較。可変374,490件、定数15,876件。非零継続費・予約費・0費用・空入力を含む。可変の探索範囲で最大比9/5（5イベントまでの探索結果、定理は一般長）。
- Rust debug/release各4テスト、15,876定数組合せ、境界値、費用分解、予算/overflow拒否。
- 再現: `lean AmortizedCostWaveSharing.lean`, `cargo test --offline --locked -- --nocapture`, `cargo test --release --offline --locked -- --nocapture`, `python3 exhaustive.py`。
- Rustの機械コードに対する Lean の精密な同一性証明ではない。計算契約の定理・実装例・独立有限ケース列挙という区分。

## 5. 適用してはいけない場合と反例

1. 出口費を無視: setup 4、s=2、d=10、N=2。見掛け上共有8<直接20、厳密復帰費50を含めれば共有58>直接20。Kは比較の両側で揃える。
2. 後の節約が負になる: K=1、最初はd=1,s=0で購入、次回d=0,s=M（M>1）。購入維持の費用1+M>2·OPT=2。負節約は本規則で拒否する。
3. 購入後の必須出口費が突然追加される場合：初回費K=1で購入した後、未知の復帰費Mを強制すれば直接1に対して1+M。固定Kの前提が崩れる。
4. 不意の無効化・再構築の反復、複数の互換プラン・可逆なモード選択・計画キャッシュ、観測や時刻による受理条件変更、費用の推定誤差には本定理を流用しない。予測された計算単位の費用と実測 wall time は別。
5. 状態/再生源を捨てて直接・完全状態への遷移が不可能になった場合は、経済的閾値がどれだけ魅力的でも遷移を許可しない。安全な資源保持の事前条件が崩れている。

## 6. 関連研究

既存の deterministic ski-rental（rent-or-buy）の2競争比を、WSGの共有導入・保存/復帰費込みの限定会計へ対応させる。例として一次資料 Aleksander Mądry, Debmalya Panigrahi, *The Semi-stochastic Ski-rental Problem*, §1.1（著者ホストPDF: https://madry.mit.edu/docs/skirental.pdf#page=3 ）で古典問題と既知の決定的2競争比が説明されている。我々の貢献候補は費用・出口予約の契約化とWSGの安全ゲートへの適用にあり、既存の競争比そのものの発見ではない。現段階は非公開研究。
