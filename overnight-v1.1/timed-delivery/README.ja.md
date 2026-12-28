# TDPS-A07 時刻付き配送支持 / Temporal Delivery Path Support
波動演算とは別の配送グラフ適用プロファイル。既知の時刻付き有向接続、正整数の転送時間、有限期限、待機可能を仮定した、単一packetの可能到達を求める。Boolean再帰・time-expanded graphの既知手法。新しい数学・通信プロトコルとは主張しない。実ネットワーク変更、送信、測定なし。

## 契約
時刻tの頂点集合S(t)を伝播する。待機可能ならS(t)をS(t+1)へ含める。接続(u,v,t,d)が既知でu∈S(t)、t+d≤Hならv∈S(t+d)。到達集合はその接続が予定どおり利用可能な単一packetの経路存在を表す。実際の配送/ACK/混雑/期限の一般保証ではない。接続、遅延、期限、発生地点が変更されたら再計算する。既知接続に容量やpacket-size条件がある場合は別に照合する。

## 独立検査
- Lean Timed.lean：単位tickの待機または送信からなる帰納的ReachとBooleanに相当する到達support再帰の等価性（3命題。主等価性は追加公理なし）。整数複数tickの転送時間はtime-expanded graphによる数値検査であり、このLean証明そのものは単位tickに限る。
- Python：100固定乱数接続の6頂点・H8、5,400頂点時刻を明示time-expanded graph BFSと独立前進集合で比較、全一致、2,958到達不能。時刻を無視する静的unionはH終端で計69頂点を過大に可能と判定。
- 逆順の接続では静的A→B→Cが存在しても順序上の到達不可。二つの異なるpayloadが個別には期限t2で同一宛先へ到達可能でも、ボトルネックの1接続を両者が必要とする例では容量1なら同時配送不可。t2の追加接続と期限t3があれば両方可能。列挙で独立チェックした。

## 採否
因果支持に似るのは到達候補を証明付きで絞れる点。物理波の実数線形和、相反性、振幅、支持内の非零性とは異なる。マルチキャスト、ネットワークコーディング、待ち行列、再送、TCP/QUIC等の一般通信を置き換えない。複数packetは独立到達性だけでは十分でなく、容量制約、優先順位、バッファ、失敗・再送、制御状態の新契約が必要。実通信効率・遅延・電力は未測定。

関連する既知研究・仕様：IETF Bundle Protocol Version 7 https://www.rfc-editor.org/rfc/rfc9171.html （異なる接続条件を取り扱う蓄積転送の仕様。今回の試験は実装ではない）、BIER https://www.rfc-editor.org/rfc/rfc8279.html 、Ahlswede et al. 2000 Network information flow https://research.cuhk.edu.hk/en/publications/network-information-flow-4/ （ネットワークコーディングは別問題）。

再現: `python3 verify.py`、`lean Timed.lean`。既存v1.0不変更、非公開。
