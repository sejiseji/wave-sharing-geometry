# PMWS予測費用提案と実資源制約付き厳密ランタイム

`PredictiveExact` は `GuardedRolling` を所有し、公開cost proposalを実際の契約構築・状態保持・観測に接続する。初期状態はnative direct、1epochにつき1回だけ `select(epoch,offer)`、次いで `reveal(epoch,id)`、 `advance(actual_input)`。成功していない共有購入は課金しない。共有拒否時は予算範囲で直接維持。負の節約や復帰により条件が変わったときは限定費用保証のscopeを永久に閉じる。

`last_admission()` は受理時の履歴であり、現在mode/状態は `receipt()` で確認する。費用は宣言modelによる受理課金。受理後の観測・advanceに失敗しても過去の受理課金を取り消さない。再生や直接化は別の真正なtransaction。失敗や逆転後の累積額は履歴の指標であり、実時間費用・完全な処理の競争比ではない。scope flagがtrueでも、未試行の代替経路が全時刻で実行可能だったことは証明していない。仮定を別途満たす区間だけPMWSの(1+1/m)/(m+1)を適用できる。

予算・費用誤予測・資源制約を区別。予測ミスでも数学的に不正な観測、偽の復元、同一時刻の二重課金を容認しない。失敗時のscope診断変化は意図的（実state/chargeは当該操作前のまま）。実機メモリ/壁時計の保証なし。
