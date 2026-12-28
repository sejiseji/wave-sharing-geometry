# 適応API独立受入プラン（暫定）

実行APIと方策選択器を混同しない。型タグ・条件・実バックエンドの能力を分け、実行が未接続なら明確に計画の検査だけとする。

1. 数値契約：厳密な整数/有理数/構造零、f64近似、f64認証済みは別。整数exactを丸めてf64として返さない。f64で数値的に0/一致したことは理論的厳密性の証明でない。固定モデル・動的スケジュール・非局所・対称/非対称の成立条件と、数値表現・評価契約を型または明示的な検証で分離。無条件にexactとラベル付けしない。

2. 認証：ユーザー入力の「証明済み」「誤差0」「信頼 backend」というbool/string/数値をそのまま信じない。trusted in-process constructor、独立verifier、検証済経路の識別子が必要。外部未検証証明は拒否するか明確な未検証結果型にする。有限・非負bound、有限tol、shape・順序・観測ID・model/plan/schedule identity・horizon・source/delay・gain・表現/丸め条件に結びつける。個々の係数marginと観測別総誤差は区別。証明が別query用、途中欠落、長さ一致でも順序異なる、モデル版が異なる、型タグの自己申告などを破壊試験。非有限、負値、負零、極小/極大、overflow、NaNを検査。許容誤差一致境界は仕様を明記。

3. 費用契約：不明cost/memory/timeを0とみなさない。制約がある場合は対応値・単位・overhead含有範囲を確認、無ければ拒否。計画の論理バイト、capacity/peak RSS、比較予算の型を区別。初期/更新準備とwarm query、見積算術のchecked加算・乗算、expected_queries=0、曖昧/欠落、予算exact境界、極大入力。見積が実測deadline・RSSを保証しないことを明示。未知推定を使うheuristicは認証された資源上界と分離。

4. フォールバック：厳密要求に未認証f64や誤差不明を許さない。認証予算超過・不明boundの候補から別法へ落とす場合も、その方式自体の数値契約・費用・版・shape・許容誤差検査を独立に実施。成功とは全観測が予算内または明示的に未解決・不受理とした状態。単に直接法の名前で成功/真値としない。全候補不適合ならErr（または明確なunsatisfied plan）。無限再選択・silent downgrade禁止。

5. 版と結果：同一モデルの同じ内容の別identity、旧revision、新plan、異なるhorizon/ordering/strategy/request/queries、再使用・別instance、変更適用の失敗時に旧plan不変。指定されたplanのbackendが実際に返すschemaと数値型を検査。計画のみで動作性能・浮動証明・実世界精度を保証しない。

実行可能になり次第、作者crateへpath依存する独立integrationテストを新規作成し、具体APIでこれらを検査。author原本は変更しない。
