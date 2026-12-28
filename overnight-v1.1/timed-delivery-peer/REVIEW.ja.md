# 時刻指定配送（timed-delivery）独立査読

元の Timed.lean / verify.py を変更せずに再実行した。結果は results/。SHA256を保存。査読結果：有限時刻接触グラフのBoolean reachabilityとして条件付き合格。波動方程式、物理的伝送時間、現実の通信網の到達保証、新規数学原理ではない。

## 1. 数理

Lean の Reach は0時刻のsourceから出発し、任意のtickで1tick待機、またはそのtickに使える有向edgeで1tick送信。supportの再帰はこの二択を正確に表す。reach⇒support、support⇒reach（時刻帰納法）、両者の同値、3定理を再確認。support_exactは公理依存なし。対象は単一の到達可能性、時刻0出発のunit-tick。任意release時刻へは時刻をずらすことで意味を定義できるが、元Leanの定理そのものには現れない。正整数durationを中間in-flight状態で表せることは本文コメントにあるが、元Leanで一般durationの変換を証明していない。

Pythonの正整数duration版は、接触が指定departureのみに存在し、到着はdeparture+duration、待機自由、有限H、正整数duration、頂点・seed・departureが有効範囲という条件付き。前方集合更新と明示時刻展開グラフBFSが同値。独立の「待機を暗黙扱いし可能な未来接触列を時刻増加順に再帰列挙」方法で1636例／27,540 vertex-time点を照合。元の100例・5400点も再現。duration=0を許すと同tickの順序で前方更新が漏れる反例を確認（元の設計条件外）。もし外部入力へ拡張する場合は明示的にduration>0・範囲を検査し、不正を拒否する。

静的辺unionは実際の時刻順を捨てるので、到達可能性の過大近似。B→Cがt0のみ、A→Bがt2のみならAからCへの静的道はあるがH4内到達不能。元負例・独立検査とも合格。

## 2. 複数配送／容量

各packet個別の到達可能性は、独立送信スケジュールを同時に実現できる十分条件ではない。元の2packet・容量1 bottleneck負例を再現。各時刻のpacket状態（現在/到着先頂点、次に出発可能な時刻）を同時に更新する独立DPで512の小接触スケジュールを照合、元の経路集合のdisjoint判定と一致した。

期限緩和**だけ**では単一のbottleneck接触しかないと不可能。第二の利用可能接触と緩和期限の両方があれば具体例では同時配送可能。元の例は正しく両方を変えているので、期限延長だけで容量問題が解消するとは言わない。

容量は各接触record IDあたり1packetという契約。異なるIDに同じ物理リンクが重なる時間を占有するなら、この契約だけでは物理チャネルの相互排他を保証しない。例: X→Dがt1開始duration3とt2開始duration3という別接触ならこのモデルで両方を使えるが、同じ単一チャネルを3tick占有する場合は重なって実際には不可。この場合は時間帯・資源別予約を別制約として持つ必要がある。受信バッファ、待機許可、信頼性、再送、実通信の遅延や帯域、multicast codingは検証対象外。

## 再現

    python3 audit.py
    lean ../timed-delivery/Timed.lean
    python3 ../timed-delivery/verify.py

独立監査結果 results/audit.json, audit.log、元検査再実行 original-verify.log, lean.log。非公開、原本変更なし。
