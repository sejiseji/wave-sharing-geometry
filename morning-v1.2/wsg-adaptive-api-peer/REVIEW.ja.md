# 適応WSG facade独立査読（内部・非公開）

対象 ../wsg-adaptive-api-v0.1/src/lib.rs と固定依存crate。元コード・公開物未変更。独立 external path crate のrelease 7 integration＋4 compile-fail全PASS。

## 数値と信頼境界

- NumericContractはExactDyadic、CertifiedDyadicInterval、FloatEmpirical、CertifiedFloatを分離し、全40種組合わせで適切な候補admissionを確認。CertifiedFloatはすべて拒否（Padéのf64研究証明を接続したと装わない）。Exact/Certifiedは固定実対称・row norm≤2のdyadic依存Q、有限H、分母2^(5t+8)、checked i128の成功値だけ。Floatは別モデル/別型/依存演算。Temporalは固定線形応答の時間テンプレート浮動評価で、TDCWS時変スケジュールとは異なる。
- 独立6頂点環に欠陥を加えた密整数再帰を実装し、ExactDirect/Support/Cache/AutoSafeの96係数を照合、出力時刻順・入力順（receiver非昇順）・分母一致。Certified 6方式×予算0/1/100/2^24×24観測の576区間を直接oracleと照合、中心±非負radiusが真値を包含し各予算以下、端点checked、is_exact=radius0。予算0のBRR/DCWS/DCWS_BRR/CCRで実fallback発生、すべて半径0・独立exact一致。
- CertifiedPlanは信頼したin-process依存実装のraw boundとfallback countを使用。Noneは誤差0と扱わず、依存側の厳密直接値への切替が成功した場合だけ半径0にする（依存sourceのfallback実装を確認）。count不一致、負bounds、shape不一致・端点overflowを拒否。外部から任意のbound/proofを注入するAPIはない。private Stamp、DyadicSample、異型contract混合・f64→exact混合はcompile fail。
- ただしCertifiedOutputの公開Vecとfallback count、FloatOutput/evidenceは呼出し側が変更・再構成可能。戻り値にはmodel/contract/queryの独立IDが含まれず、外部配布・永続化・第三者の独立検証可能な認証証書ではない。APIはこれらを入力proofとして消費しないので、現設計の内部戻り値の正しさとは矛盾しない。改竄防止済証明だと主張しない。halfzeroは構造/予算内真一致/直接fallbackのいずれも含み、fallback_valuesは集計値（観測別fallback maskではない）。
- FloatEvidence::FiniteOnlyは数値の有限性だけ。EmpiricalAgainstDirectは当該queryの丸め済みf64差比較のみで、実数真値の厳密誤差保証ではない。非有限gain、tol負/NaN/∞、極大有限gainによる破綻、範囲外queryを拒否する試験を確認。0 toleranceで一致した場合にも実数exactへ昇格しない。

## 版・型・不正入力

Stampはprivate stateを持つAtomicU64のprocess-local identity＋caller Version。同version・同内容の別modelを拒否する。旧契約、receiver／sourceの順序、H、budget、catalog stamp、template key/version、pair、別model、invalid onset等の不一致は実検査で拒否。ObservationSpec/contractはprivate fieldsでimmutable clone。同一model+specの同値contractは受理される設計。TemporalContractはそのFloatContract・catalog・pairsを束縛するが特定FloatPlanのalgorithm identityは束縛しないため、同一契約の別互換planへ再準備可能。Direct baseは依存側拒否。実行中のモデル変更や永続版、並行transaction、外部revision権限は未実装。

## 費用・方策

LogicalBudgetはretained logical payload（方式ごとの定義）であり、実RSS/peak/CPU期限、出力・準備作業・allocator等の上限ではない。logical=0のDirectは割当ゼロではない。explicit Cache/Support/BRR/Composedの予算0を拒否する試験、AutoSafe予算0でDirect選択、topology symmetry不正と非Cache指定の不適切symmetry拒否、Float expected_queries0拒否を確認。保守的な上界によるpreflightは実logicalより厳しめの拒否があり得る。上限と数値契約を混ぜて実際の処理時間保証にしない。

rank_advisoryはCandidateEstimate（caller提供time u64、optional estimated peak）を対象領域でフィルタし、peak ceilingが指定された場合、unknown peakを除外（ゼロとは見なさない）。同値境界を許可、0 ceilingで全候補なし、重複を拒否。領域不一致とCertifiedFloat拒否、時間同値で保守的順、peak ceilingなしで不明値をランキング可能、すべて検査。推定timeは必須フィールドだが任意値を提供できる、未検証metadataであり性能保証でも選択済み実行計画でもない。Adviceは実行せず、候補が空の場合は明示的に空。候補選択後は型・版・logical budget・モデル条件を別途prepareで検査する必要。AutoSafeは対応domainの安全な単純方策（Exact: Support if upper fits else Direct、Certified: Direct）、計測に基づく汎用最速optimizerではない。

結論：信頼された固定依存・有限小規模モデルの型付き研究facadeとして受入れ可能。一般の未検証証明・外部配布・実行システムの動的版更新、認証済みf64・時変DCWS・物理妥当性・資源ハード上限・速度最適化を保証しない。元ソース未変更。

再現 cargo test --offline --release（このpeer crate）。results/test-release.log。

最終README確認：in-process信頼境界、public output編集可能、別証明書不可、Temporal契約とbase algorithm identityの相違、unknown peakのadvisory除外、float認証拒否、logical予算限定、依存側厳密fallbackを明記済み。
