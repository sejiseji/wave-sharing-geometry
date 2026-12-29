# v0.9／WSG v2.0候補 独立査読

## 新規実装の独立検査（最終ソース）

- Native↔bounded bridge: 128実セッションを独立i128直接計算と比較、1,408スカラーのうち468件が実際に非厳密で全てcap内。2回ずつ計256件の真正なnative帰還を文字列やmode変更ではなく実x0と完全実入力履歴で計算。midrunの新bounded初期化、foreign plan・future epoch・work=0・源slot cap・hidden full-state overflowで安全拒否。状態、履歴、世代、値が失敗直前のまま。前段のcandidate内部整合をcommit前にも検査した最終版で再実行2/2 PASS。
- Guarded exact facade: 120独立乱数run、394スカラー真値一致、245 reduced admission、108 atomic resource refusal。独立式で論理slot・復元step・復元Rat演算呼出上限を検査。未来reveal、別候補、失敗advance、明示native回復を含む。1/1 PASS。
- Guarded bounded replacement: 75最小cap境界ケース（負のA係数と入力絶対項を含める）、73実非厳密を独立i128真値と比較、すべてcap内。候補中の最大誤差と全suffixの最大誤差を独立に計算し、reserve差し引き後capが1不足、max_work=0、既reveal、復元源なしを拒否。1/1 PASS。
- PredictiveExact: 96実セッション×5epoch=480 cost+family観測、82 genuine purchase。各時刻の申告費用と閾値を別算術で計算し実際のadmission、全観測値と一致。failed advance、真正復帰、negative saving、budget不足範囲のreceipt/charge/last admissionの保持確認。根の修正後、actual failureまたはreversal以後はscopeをmonotone falseにする仕様を再検査。2/2 PASS。

## 安全境界

全て同期・有限モデル。Bridgeはnativeからboundedの導入に初期epoch0の正当なcontractを必要とし、midrunでは過去実入力を最初から再生。現在の観測一致で初期化を確認し、旧boundedからnativeへは真正な全状態の再生と当該観測の旧区間包含を確認。観測の誤差ゼロを全状態復元とは同一視しない。私有x0と実履歴を常に保持し、bounded側保持と二重計数。source_capはこれら**永続源の論理slot**のみを制限、active状態全体、計画、ピーク一時確保、全Replay work、期限、実RSSを保証しない。Bridgeの全再生そのものにはmax_workの強制上限がない（replace側選択routeのwork上限とは別）。有限幅算術や再生過程でのoverflow・中間表現限界は真正な源があっても拒否。圧縮を選べば一般に軽くなる、という主張は不可。

Guarded exactは同期Coordinatorの上限内で実際の変換に成功する場合のみ許可。guarded boundedのreserveは明示値をtolから差し引く安全余裕であり、PMWSのL+1回復時刻保証をこのAPIが自動計算・認証するわけではない。exact first、失敗時に明示承認かつ新suffix全観測のcapに独立認証を要する。二回のmax_workは各試行の指標であり合計実処理上限ではない。PredictiveExactはadmission chargeを成功したselect後に確定し、次のreveal/advanceが失敗しても前に成立したadmission recordをなかったことにしない。失敗で会計額・状態は不変、scopeのみ保守的に失効。`last_admission`は歴史値、現在modeは`receipt`。未完遂、不安全な拒否、負節約、復帰などは一回購入競合保証の成功事例に数えない。

## Local Codex xhigh（v0.6）8 gate 再点検

|ゲート|v2候補時点の評価|
|---|---|
|意味仕様|限定モデルのnative/厳密縮約/bounded、状態/誤差/費用、絶対時刻、候補reveal順、実入力・保持源の区別を実装と資料に明記。契約外要求は拒否。|
|Rust／Lean対応|数学モデルの抽象証明（整数・有限列・真正性の仮定）と有理数/有限幅/可変次元の独立実装テストを分離。全Rustの機械的証明ではない。|
|exact／bounded統合|実bridgeで256件真正native復帰を含む複数方向の再計算を実証。誤差ゼロ見せかけの復帰は禁止。|
|資源／失敗処理|論理slot/generation/実入力・replay step/演算proxy, 失敗時不変は限定的に接続済。実ピークメモリ、旧新同時確保、compile前の確保上限、実時間deadline/無期限運用保証は未解決。|
|実オンライン切替|有限候補bankと現在reveal、明示bounded family置換、真正再生、native/縮約の実費用gateを接続。未来の実ラベルを事前利用せず検査。ただし全許容列に対する実runtimeの因果的viability不変集合、未知力学、無期限rolling終端集合は未確立。|
|回帰／独立検証|v0.9独立6テスト、v0.8/0.7以前の独立oracleもあり。最終clean releaseの総回帰・hash再照合が必要。|
|性能|人工波の未見条件を計測、準備込み、拒否を別カウント、候補幅増加・速度逆転報告。実時間deadline・実際の改変場面・普遍優位は主張不可。|
|ゲーム聴覚|人工格子の3scenario×15時刻×3point=135比較を同じ離散直接値に照合。量子化区間判定uncertain19は断定しない。近似の実波/実ゲーム音響ではない。実デバイス期限、人の聴覚との適合は未。|

従ってv2.0には限定した有限離散研究版として価値があり、native-exact/bounded接続という前回未解決の技術的gateは実行検査で前進。実時間・有限幅全状態の無失敗を含む継続可能性は未達。これらを分けた上でのみリリース候補とする。ユーザー確認前に公開やライセンスを変更しない。
