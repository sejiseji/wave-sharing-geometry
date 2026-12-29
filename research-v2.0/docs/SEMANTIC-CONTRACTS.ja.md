# 共通契約、実行権限、検査対応

| 操作 | 保証・成立条件 | 実装・検査 |
|---|---|---|
| 現在観測 | 同一time/planにおける契約行列。候補族は宣言・shape・行数・総要素制限。時刻jを未来/過去から再指定しない。 | runtime rolling, bounded_rolling; ObservationBank.lean, peer rolling/bounded tests |
| 厳密再束縛 | S=M Rを全成分検証。保持情報が不足なら拒否、又は真正な再生。 | RCWS020.lean; Hybrid/Runtime tests |
| 近似再束縛 | 既存誤差と残差を合成。指定された未来候補全体に対して誤差上限を検査。明示承認なしで近似しない。 reserveを引いた許容capは保守的で、将来の未知増幅を独立に保証しない。 | Runtime, bounded_rolling GuardedApproval, peer guarded bounded |
| 真正復帰 | 保持x0と同一runの全actual inputから再生。成分誤差内と検査した後だけ旧branch破棄。情報を保持していても有限幅算術の成功は別。 | bridge, coordinator, Bridge.lean, peer tests |
| 復帰資源 | Coordinatorの定常論理slot、replay step、dense replay+projectionのRat呼出上界を前検査。Bridgeは外側+active Runtime保持源slotのみ。逆変換、compile、peak workspace、OS/実期限は含まない。 | coordinator & guarded-rolling, bridge |
| PMWS 先制guard | 外部契約として真のe≤宣言e、許容族、誤差増幅/増分、次の機会までの回復lead上限が成立。同モデルならL+1全prefix安全で待機、Lだけ安全なら復帰要求、Lも不可なら拒否。 | PMWS022.lean, safety crate, integration-v07 (実Run+論理遅延), exhaustive peer |
| 予測費用 | 固定K、非負イベント節約をイベント前に知る、両方式が区間を通じ実行可能、共有を一回開始後終了まで使用、同一費用定義、予算拒否なし。m整数≥1。 | PredictionCostWaveSharing.lean, prediction-cost, predictive-exact, peer tests |
| 閾値判定 | 観測の認証区間が全て閾値以上ならheard、全て未満ならnot、その他uncertain。実ゲームで閾値跨ぎ時は精密化。 | demo (厳密値から量子化した例), Bridge.lean |

## トランザクション境界
現時刻の実入力をcommitした時だけ実履歴に追記。reveal成功時だけその時刻の候補IDを確定。複数時刻の観測値をまとめて公開するAPIではない。未開示の現時刻より前の契約は置き換えない。費用選択は実行受理が成功した時点に課金する別操作。以後のreveal/advance失敗や復帰で過去の受理記録は消えない。last_admissionは過去の記録、receiptは現在の状態。適用条件から外れたフラグは復帰させない。未試行の候補経路の実行可能性や実費用を推定で認定しない。

## 適用限界
- H≤16、状態/観測/入力次元≤64、モデルや準備計算に既存の固定上限。checked Ratの範囲超過は拒否。ゼロ次元・不変構造を含む。
- 観測候補族の真の選択は未知だがA/Bと有限の候補リストは既知。力学が未知の場合、宣言族のスカラー包絡だけを独立研究する。候補集合外の要求は可用性を保証しない。
- Bridgeの相互切替は検査用で、全履歴再生・保持源複製による負荷増を受ける。Bridgeの有限source-slot上限は全ピークメモリ制約ではない。強い復帰期限を保証するには整合した実行資源の別検証が必要。
- v0.7 min–max参照は有限既知シナリオ木での限定方策比較。未知一般や無期限viabilityの証明ではない。
- 回復や費用を別部品で厳密検査しても、汎用リアルタイム制御器の全実行可能性を証明したことにはならない。
