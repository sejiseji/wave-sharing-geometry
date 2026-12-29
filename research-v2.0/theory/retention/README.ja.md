# RCWS-020 Retention-Conditioned Wave Sharing — 保持条件付き波共有（Lean 4.19/Std）

v0.6の独立理論検査。既存研究版・公開版を変更しない。核・ファイバー・商空間の線形代数に新しい定理を主張するものではない。新しい研究上の焦点は、正確な全状態（native）、縮約座標、実在する再計算源の保持条件を、計算方式の選択で**第一級の状態表現・可用性契約として扱う**点にある。

## 1. 復号の必要十分条件

ある時刻の可能な状態 x、保持した厳密な線形符号 E x、復元したい目標 P x を考える。固定有限次元整数ベクトル上の加法的写像 Lin とし、零・加算・差への保存則を明示した。

    ker E ⊆ ker P
      ⇔ E x = E y なら P x = P y
      ⇔ ∃ D, ∀ x, D(E x) = P x

- kernel_iff_fiber: 核の条件と、同一符号から目標値が一意に定まることの同値。
- fiber_iff_decodable / kernel_iff_exact_decoder: 厳密な復号関数の存在と同値。
- failed_kernel_witness: E h=0 だが P h≠0 の方向が存在すれば、0 と h を区別できず、全初期状態で正確な復号器は存在しない。

形式証明の chooseDecoder は到達し得る各ファイバーから代表元を選ぶ集合論的復号器（Classical.choice）。線形係数を高速に計算できること、Rustで有限幅の分数に収まること、不可到達の符号にも特別な意味があることを主張しない。行空間包含と有限次元体上の線形因子構築はOSWS-016/DOWS-017で既知。実装では係数を具体的に検査する。

### 既知入力を伴う時間発展

現実に適用された線形状態更新と加算入力をまとめた履歴 hist を、順序付きのアフィン写像列とする。

    x_t = Φ(t,s) x_s + b(t,s)
    Q x_t = Q Φ(t,s) x_s + Q b(t,s).

affine_compose_exact / replay_affine_exact / target_known_affine は、実際の順序付きモデル・既知入力列を一つのアフィン写像として合成できることを示す。入力が既知なら加算項は元の状態の隠れ方向の識別に無関係なので、過去時刻の E x_s から Q x_t を復元する必要十分条件は、

    ker E ⊆ ker(Q Φ(t,s)).

known_history_recovery_iff がこれを形式化する。同じcheckpointでも異なる／欠落した入力列から異なる真値が生じる負例 unknown_input_ambiguous を確認した。未知入力を0で埋めることは禁止。immutable model版・絶対時刻・実際の入力履歴が一致することを別途認証する必要がある。

## 2. 全状態復元・保持の境界

同じ時刻の全状態を現行の厳密符号 E のみから復元したいとき、目標 P は恒等写像。full_state_decoder_iff_injective / full_state_decoder_iff_zero_kernel で復元可能性が E の単射性（零核）と同値になる。有限次元体上では通常の全列rank条件。ここでは rank 計算そのものや体上の行列分解を形式化しておらず、整数写像に対し集合論的復号可能性を証明する。

all_targets_iff_full_state により、全ての任意線形目標を現在の符号だけで常に答えられるなら全状態復元も必要（目標の中に恒等写像が含まれる）。したがって将来任意の観測契約を約束するなら、必要な情報を失わない全状態／単射な符号／独立の正確再生源を保持しておく。実際に予告済みの目標のみに応じる契約ならより小さい行空間や構造依存集合でも正確に保持できる（これがWSGの圧縮が有効な条件）。

過去のcheckpoint時刻から未来の全状態を復元する条件は ker E ⊆ ker Φ(t,s) であり、Eの単射性より弱くなり得る。例えば未来の遷移が旧状態を完全に消去する場合、rank=0の旧符号でも既知入力があれば未来状態を復元できる（future_full_state_iff_pullback の有限例）。この例は「rank落ちならどの時刻のどの目標でも絶対に復帰不可」という誤った強い主張への反例。

**全列rankまたは真正な完全checkpoint/既知入力履歴**は、現行の保守的な実装復帰規則として有効。一般数学の排他的な必要十分条件ではない。状態空間を限定したり、複数の部分値・追加情報を合わせて保持するなら、真の許可された状態集合上での識別性や、全部の保持事実をまとめた E を用いて評価すべきである。

## 3. Hybridの表現と可用性

Rep は native（真の全状態）または quotient（符号器 E、推定縮約座標、成分別誤差上限）とする。RepSafe は nativeなら厳密に真値と一致、quotientなら成分別誤差上限内を意味する。符号器を変更するだけでは旧近似誤差を消去しない。

- native_can_reduce_exactly / reduce_native_preserves_safe: 真の native から縮約へ移す際は Eを計算して座標誤差0。情報を意図的に捨てる場合は復元源の有無を別に記録する。
- exact_quotient_can_recover_native: 現在の符号器と一致する検査済み左逆写像があり、縮約座標の全誤差capが実際に0の場合のみ、厳密なnativeを生成できる。符号器が単射でも座標値が近似なら左逆の適用は正確復元にならない。
- recoverFromCheckpoint: 現在のランタイムに保持される真正な同Originの完全再計算源が存在する場合、縮約rank・旧誤差にかかわらず実際の状態を再生してnativeに移れる。ReplaySourceは実モデル・実入力と一致していることを証明した内部の証人。
- recovery_available_iff / recover_native_preserves_safe: この保守的動作モデルの成功条件（既存native、または同符号器の検査済み左逆+全誤差0、または現に保持・認証済みの完全checkpoint履歴）と、安全な状態遷移を確認。この定理は他の追加情報を用いた復号の可能性を排除しない。
- approximate_not_native_by_inverse: 全誤差0でない場合は逆写像だけでのnative化を拒否。identity符号器で推定0、誤差cap=1の情報には真の状態+1と-1が両方可能という有限反例。
- retireCheckpoint: 保持フラグを落とすだけで現在の座標値・真の時刻・契約は変えないが、その源からの復帰は認めない。正確nativeがまだ存在すればcheckpointを退役しても現在の全状態は利用可能。
- captureNativeCheckpoint: 現時刻の真のnative自身から、空の追加履歴の正確checkpointを真正に取得可能。nativeでない縮約状態を生の全状態としてcheckpoint化することは拒否。正確な復号を先に通せば取得可能。

Origin=(run, immutable model, absolute epoch, inputVersion)、generationと契約をStateに与える。表現変更は物理時刻/入力を変えず、成功時の状態更新・保持変更でgenerationを加算。ReplaySourceの真正性の証明欄は checkpoint+実履歴=replayされた真値という前提を表し、Rustのcallerが任意に宣言できるフラグとは異なる。内部の記録実態、immutable model所属、run同一性、履歴欠落、世代番号wrapなどの試験が必要。retired flagを勝手にtrueへ戻せないことと、実在nativeから改めて正当な保持源を得られることは区別する。

## 4. 時刻更新・原子的な拒否

native_advance_exact は実際のstepと同じ更新をするなら真のnative状態を保つ（epochおよび入力履歴版を一つ進め、同run/model）。exact_quotient_factored_advance は全誤差capが0で、実際のアフィン更新を因子化することが検証済みの縮約遷移であれば、次時刻においても厳密な縮約値を得る。既存誤差のある場合の上界輸送はAOWS-019等の証明・実装に別途従う。物理的な状態更新を近似のため任意に変更してよいという契約ではない。

atomicCommit は拒否／演算失敗時に以前のStateを返し、成功の安全性を確認してから置き換える。refusal_unchanged / atomic_safe は抽象純関数としての原子性と安全不変条件を確認する。Rustのメモリ副作用・外部I/O・panic・実メモリの原子性の形式検証ではない。

## 5. 再現と検証範囲

    lean RCWS020.lean

Lean 4.19 Stdのみ。**44定理・12有限例、主要24定理の標準axiom依存は propext、Quot.sound、Classical.choice のみ。sorry/custom axiomなし。** エラー・警告なし。ソースと lean.log を同梱。固定次元整数ベクトル上の加法的写像／抽象正当な再生源を用い、集合論的な必要十分条件と保守的な保持・復帰規則を形式検証する。Rust全体、可変次元有理数計算、数値overflow、資源見積、最適な方式選択、測定波の物理精度は別個の検査対象。性能最適化がこの条件を崩さないことを独立実装・参照計算・反例で確認する必要がある。
