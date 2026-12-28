# TAWS-014 独立査読（時変有限整数）

2026-12-29 JST。開発元は読み取りのみ。別スナップショットのlib SHA f86680b32be360aad7ef8ed4f1e535d0ee4464dba58c07d1d2eda9c8094ff701 は作者最終確認時のlibと一致。v1.0無変更、公開なし。

## 逆時間の正確さ

物理更新を Qnum/4 とし発生dの初期状態 e_s,0、各時刻分子の尺度4^(t−d)。整数更新 u_{q+1}=Qnum_q u_q−16u_{q−1}。lift M_q=[[Qnum_q,−16I],[I,0]]。転置作用は M_q^T(a,b)=(Qnum_q^T a+b,−16a)。観測時刻tでa_t=e_r,b_t=0とすれば、a_q=Qnum_q^T a_{q+1}−16a_{q+2}。コードのreverse散布はincomingを用いて転置、q=time−1の順に反復。発生時刻dにおけるa_d[s]は真の分子と一致。d=t定数はδ_sr、同じ頂点でも異なるd/tは別端点。時変演算子の対称性は端点相反性を意味しない。

独立密再帰は生の時刻別行列を毎step構築・checked整数積和と記憶項16を用い、実装の sparse scatter/adjoint/cacheを使わない。44固定seed符号付き非対称時変スケジュール全有効d/t/s/rおよび疎要求、Forward/Adjoint/UnitCoverの57,636返却値を照合。ほか3セルの対称直交swap順序反例（0→2=16分子、逆0、逆順は逆結果）、同時刻定数、同点別時刻、重複要求、混合集合、空要求、n1記憶項、別Arc origin拒否、無効d/t/r、i128 overflow拒否。両profile4/4合格。

## 最小被覆

二部端点は(source,d)と(receiver,t)の別集合、各非定数要求が辺。同一要求の重複排除はmatching用のみ、全出力は入力順を維持。交互増加路から最大matching、未マッチ左から交互到達の補集合＋到達右でKönig最小被覆。独立の全ビットマスク探索により3×3以下全グラフ＋5×5 seed計945グラフ（さらに重複辺を追加した再検査）を照合、辺被覆条件・count=min cardinalityを確認。別々のstarで1 forward＋1 adjointの最小2群となる実行結果も密oracleと一致。これは群数のみの最適性であり、時刻範囲・実演算・メモリ・計時の最適性ではない。

整数演算はchecked。入力上限を検査、stats.work_upperの32bit usize加算についてchecked_add/早期capへの修正を最終ソースで確認。巨大な係数ではどの群もoverflow拒否、実行順による中間のoverflow拒否領域不一致の可能性は残る。モデルprovenanceはArc同一性、同内容別Arcは拒否。LeanのorderedAdjointは局所双対法則を仮定した順序合成の抽象証明で公理依存なし、具体的Rust/演算器の形式証明ではない。

## 最終ベンチ独立照合

作者debug/release5/5、2CSV各18行、4タイミング列以外が全一致、返却値総数28,056（7計時反復の独立入力数を意味しない）。mixedは65forward又は65adjoint→1forward+1adjoint、31更新 vs 402/1447。84/128非零真値、全方法厳密一致。run2 plan+execute29.125µs vs 最良従来adjoint84.333µs（2.90倍）。cold mixedはrun1 cover519.708 vs adjoint468.542で敗北、run2 435.375 vs528.125で勝ち、安定したcold高速化主張不可。full_field/many_sourceは既存の片側1群が優秀、matchingは群数改善なし。duplicate4096ではcover最小群でもplan+execute173.792 vs adjoint104.458、計画費負け。unit-cost反例は2群48step vs adjoint3群26step、実計算でも優位を失う。群数最適≠工数最適。

7反復中央値、同じ要求列・Schedule構築のcold/plan+executeの境界を揃える。CPU変動を保存。作者CSVのForwardを基準照合、別査読の密oracleも一致。物理予測、時変安定性、一般速度、F64誤差は未検証。

成果：tests/adversarial.rs、results/adversarial-debug.log、adversarial-release.log、source.sha256。
