# WSG v0.8 独立査読（v2.0候補への入口）

## Exact rolling

100の独立乱数モデル（600観測時点、74零次元時点、200 Direct・400 Reduced選択）、1,217スカラーを独自i128直接計算と完全一致。選択IDは実際のreveal時に生成し、compilerには全候補の宣言unionのみを渡す。事前に選択列を与えていない。形状、空family、候補上限、union上限、foreign timeline、未来時刻、重複同ID、別ID再選択、未reveal中のadvance、終端、隠れ候補の演算overflow、失敗時世代/時刻/値不変を検査。最終shape/終端事前検査版で独立2/2 PASS。

これは固定数理モデル・指定された有限時刻別候補集合内の厳密結果。任意の新Cや動く媒質、未来の未知力学を自動許可しない。Union全行を逐次評価するため、選ばれていない候補のoverflowで安全側に止まる場合もある。

## Bounded rolling replacement

80個のno-replay有界セッション、382スカラーを独立i128直接計算に照らし、うち実際の非一致235件が全cap内。400 exact/replay拒否。全結合union（選ばれない候補を含む）のtolを検査し、空候補の選択だけでは別候補誤差が消えない。max_work=0、hidden候補のみtol超過、現在epoch前後のreveal、reveal後置換、exact replay失敗の時刻/世代/値/候補/保持源不変を検証。別の真正なReplayケースで実入力を使ったexact復元も確認。epoch必須の最終APIで独立2/2 PASS。

ここはv0.6 Runtimeの統合委譲であり、PMWS先制ガードのRust APIをこのwrapperが自動的に走らせるわけではない。事前の誤差は保有し続ける。True replayあるいは既知の厳密状態が無いのにモードだけexactへ戻すことは不可。候補familyを段階的に置換する研究用APIであり、保証を超えた要求は拒否する。

## Exact recovery resource coordinator

独立300ランダムケース（n=2..6、入力0..3、slot/step/op上限）、620 admission、277 atomic refusal、345 exact reduced更新と対応する全状態真正復元を独立行列積和で照合。1/1 PASS。保有checkpoint・log長、実入力記録に基づく算術呼出上界等を検査し、源を喪失する変更を拒否。失敗時receipt・観測値・時刻・世代を不変。復元源存在は演算範囲内成功を保証せず、論理slotはRSSや一時workspaceでもない。Replay scalar ops上限は実再生+projection照合のRat呼出モデルに限り、contract compile、その他切替操作、full-rank factorization、数値幅成功、実時間上限は対象外。CoordinatorはHybrid exact runtimeを所有する別の実装で、BoundedRollingやPMWSとの全自動協調を実証したものではない。

## ベンチとv2のリリース範囲

9人工2D波風fixture×7seed×7variant×2process=882試行。742成功、140拒否（RowSpaceの分母制限）、11,270スカラー一致。native/rolling direct, coordinate, full全試行成功。タイマーはbank生成・start・compile/enter・return・advance・reveal込み、共通oracle生成等除外。RowSpaceの失敗時間は成功比較に混ぜない。同一力学で候補4/8/16に増加した場合に倍々でunion entryが増え、bankは候補とunionを両方保持する。最高約1.69倍は局所疎観測の特定人工条件。候補多/途中復帰では逆転あり。制約検査と実測を混同しない。実音響・3D実用・実災害モデルの波動精度を証明したものではない。

v2.0の「完成」はこの限定した研究API・形式定義群・比較再現物の範囲として扱う。異なる内部状態からの厳密観測契約、有限候補bank、誤差保証付き置換、真正な復帰、費用proxy、PMWSの理論ガードと資源制約を各々検査した。これらの別コンポーネント全てを結んだ本番用自律ランタイム、未知物理、実時間保証、汎用高速化保証とは呼ばない。以前の公開v1系とv2 RCを混同しない。依存を固定したclean packageの再実行、ソースfingerprintと計測sourceの対応、Lean sorryAxなし、他者データ/資格情報/未許諾ソースなし、公開前ユーザー承認を最終gateとする。
