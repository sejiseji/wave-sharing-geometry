# WSG 型付き追加研究API v0.1

公開v1.0に対する**別crateの研究facade**。元コード・公開履歴を変更せず、既存の実装をパス依存で接続する。新しい統一計算エンジン、全モードの性能優位、汎用float区間証明、実物理予測を主張しない。既存研究候補を誤った数値契約で呼び出さないための安全なAPI入口を実装した。非公開・publish=false。

## 数値契約は混ぜない

|型|計算方式|返値・意味|
|---|---|---|
|ExactModel / ExactPlan|実モデルi128 dyadic Direct、真A SupportDirect、真A ExactCache|ExactOutput / DyadicSample。分子i128、分母2^exp。固定研究モデルの代数的厳密値|
|CertifiedContract / CertifiedPlan|exact Direct、BRR、DCWS、DCWS_BRR、CCR|CertifiedOutput / CertifiedInterval。中心と非負の整数半径を同一分母で返す。下端上端checked。各観測の半径は許容予算以下。真値はその間にあるという固定モデルの数理契約|
|FloatModel / FloatPlan|公開v1.0 CQWSのf64 Strategy（Direct/Zero/Dense/Support/Quotient/Composed/Auto）|FloatOutput / FloatEvidence::FiniteOnly。明示query_comparedでのみ当該照会の同一モデル直接法とのEmpiricalAgainstDirect（許容値・最大差・比較数）。形式的な誤差区間ではない|
|TemporalCatalog / TemporalPlan|既存TFWS研究のf64固定テンプレート|FloatOutput同上。明示query_comparedではテンプレートを有限個のインパルスへ展開し同一モデル直接法と比較。実測一致・有限誤差は当該照会だけ|

Exact i128の係数・予算・イベントはDyadicEventとDyadicBudget（gain/budgetの分母256）、FloatEventやTemporalUseとは別型。DyadicSampleのas_f64_approxは表示専用。exactとcertifiedは既存DCWS試作のQnum/32、H≤16、N≤256、イベント≤64、gain上限・対称性・絶対行和≤64・checked整数契約を引き継ぐ。certified surrogateは明示した固定巡回B（Directの場合はBを利用しない）。floatは公開coreの安定性・入力検査・非有限拒否の契約を引き継ぎ、facade追加上限N≤256,H≤256、FloatEvent/TemporalUse各4096以下。**CertifiedFloatはadmitで明示拒否**。floatの丸めや物理誤差を形式保証へ昇格させる経路なし。

## 不変モデル・観測・契約失効
ModelStampはユーザ指定のVersionと、プロセス内で単調割当する非公開instance番号。異なるモデルを同Version/同内容で作り直しても異なるstamp。モデルは所有し、計画は不変借用。ObservationSpecには順序付きのsources/receivers/Hを固定し、重複・範囲・空入力を検査。モデルから生成する契約値を準備・照会の都度渡す。同一物を意図して新契約を渡すと照会できるが、別モデル、H、観測順、代理モデル、誤差予算が違えばContractMismatch。イベントは契約済み源・有限遅延・利得限度内で各照会ごとに独立指定。出力はtime-major（t * receivers.len() + j）、t=0は注入直後、0..H−1。

TemporalCatalogは固定のtemplate id/versionと実値、独立catalog stampを持つ。TemporalContractはモデル＋観測仕様＋catalog stamp＋source/template組合せの固定集合。選択されたbase計算法のidentityを別途固定する契約ではない。同一モデル・仕様の別の互換base planでも同じ契約が成立し得るが、実際のTemporalPlanは準備に使ったbase Prepared/cat/modelを不変借用し、DirectだけのbaseはTFWSの実装で拒否される。異なるcatalogインスタンスは同内容でも拒否。

## 誤差・未解決条件・fail-closed
CertifiedPlanは既存ECWS/DCWSのraw boundを同分母で予算比較し、証明付き代理値ならその整数上界を半径とする。raw boundが不明または予算超過なら、依存計画が実際のA直接更新を行い、その返値に半径0を与える。このwrapperはfallback数の内部整合も検査。直接計算が無効/過大/overflowならErrであり、根拠のない近似値へ落とさない。未知の数値契約、非巡回Bの明示代理計画、非法な対称、未知template、無効入力、f64非有限出力、論理予算不足、比較許容差超過は明示Err。強制的に他数値域へ変換しない。ExactPlan Cache以外で未利用のsymmetry指定も拒否。

**これは信頼済みin-process APIの型・契約制限である。** 他者が供給する証明書を検証するシステム、認証署名、独立シリアライズ証明書、ネットワーク安全性は実装していない。stampは暗号識別子でも永続IDでもない。返値の公開Vec、FloatEvidence、出力順序はcallerが編集できる。CertifiedIntervalの内部はprivateでも、返値を独立した認証証明書として第三者へ再提示してはいけない。このAPIはcaller作成の出力を証明として取り込む入口を提供しない。Rust全体の形式証明ではなく、固定モデルの既存数学・依存実装と今回の回帰検査を前提とする。

## 候補選択（拘束しない）
admit(NumericContract,Candidate) は数値型別のadmission。ExactDyadicに近似/float候補を入れず、CertifiedDyadicIntervalにfloatを入れない。CertifiedFloatは全候補拒否。rank_advisory(kind, estimates, ceiling) は選択以前に入手した費用/論理peak見積りを与えると、数値型・任意の見積り上限で除外し、予測batch時間順に候補名を返すだけ。同時間はDirect優先。予算を指定した場合peak不明候補は除外。候補がなければ空rankingで、無理に実行しない。見積りはcaller提供の非認証値、時間やピークの保証ではない。自動実行しない。実際のprepareには別の型付き契約とLogicalBudgetが必要。

ExactMethod::AutoSafeは明示的にSupportDirect（保持論理予算前置上限不足ならDirect）が既定。全イベントが最終時刻まで届き得ないことを実A支持で判定した照会だけstructural_zero_no_solve=true/direct_solves=0。他方式が返す零≠支持証明零。CertifiedMethod::AutoSafeは厳密Direct返値（半径0）を選ぶ。FloatStrategy::Autoは公開CQWSの既存選択を使う。これらは費用学習器や最速保証ではない。実測policyのwarm/cold比較は別研究。DCWSのwarm再利用は既存研究crate側にあるが、この最小facadeでは露出しない。将来既存有効銀行を利用する条件を別途検証する。

LogicalBudgetは明示保持論理量であり実RSSや一時配列/ピーク制約ではない。exact/certifiedのpreflightは十分側の保守上限（実際の疎cacheが予算に収まり得ても先に拒否する場合あり）、実prepare後も論理値を検査。coreの論理cache予算を利用し、Temporalは追加論理予算でありbaseは別。total_core_and_temporal_logical_bytesは両研究の明示論理量の和でcatalog/Vec付帯/allocator/実RAM等を含まない。rankのpeak見積りをhard memory budgetと同一視しない。

## 実例・再現
examples/typed.rs に、固定対称dyadic実モデルと代理から、同じ64観測の厳密値と区間を照合、float CQWSとTemporalを独立に当該照会直接法と比較する例。実測出力:
- dyadic 64 certified exact intervals, 0 fallbacks
- float 32値 empirical max 0.0（この入力のみ）
- temporal 32値 empirical max 0.0（この入力のみ）
外部QAも独立に型違いのcompile-failと密厳密参照を確認。自前debug/release各6/6（失効、区間包含、範囲、予算、浮動非有限、テンプレート契約、支持零、domain選択）。別QAの結果は親の監査を参照。

cargo test --offline --locked -- --test-threads=2
cargo test --release --offline --locked -- --test-threads=2
cargo run --release --offline --locked --example typed

現在の相対path依存は同じ研究ディレクトリの公開同SHA CQWS、DCWS/ECWS研究、Temporal研究。可搬配布のdeps整理と独立クリーン実行は別工程。results/source.sha256を参照。新しい統一性能測定、一般float外向丸め、実機・物理・安全判断の保証なし。公開・pushなし。
