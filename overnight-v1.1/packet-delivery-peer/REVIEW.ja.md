# 固定配送・独立査読（非公開）

対象 packet-delivery-profile/compare.py と results/comparison.csv、check.log。ソースSHA256 4f2213991a43398a9a076e147ace68dd772b0cfa559c6123749905d169d4c949。原本変更なし、実ネットワーク未使用。

## 契約と比較

単一の発信者から、既知の固定有向リンク経路（有根木）で、同じメッセージ識別子/同じ1024B byte列を複数受信者に届ける。分岐点で複製する既知のmulticast型配布の応用であって、新しい通信理論・波動定理ではない。別メッセージは偶然同じpayloadでも混同しない。末端以外の受信者も木では受理できる。抽象フレーム毎に32B同一ヘッダを加え、リンク通過試行数に掛ける。物理媒体でのbroadcast一送信、実IP multicast/NDN/P2P/ファイル同期、誤り訂正、ネットワーク符号化、暗号化・認可・輻輳制御等は実装していない。

同一経路unicastとの比較はリンクcap、伝搬delay、release、同じ抽象header、背景投入、queue_limit、loss時刻を揃える。これは経路上コピー数という対象について公平。ただし全リンクが独立並列で節点/送信NICの合計容量や複製CPU、ヘッダ/制御の違い、会員管理費用は未モデル化。個々の配送のdeadlineは送信開始からのslot差≤期限。期限後にも配送を続け、lateを欠落と区別する。p95/max latencyは到達分のみで、欠落全体を含めたQoSではない。deadline判定に実時間の単位は付けられない。

## 独立検査と反例

原シミュレータをimportせず、固定木のリンク数和/和集合と時刻の閉形式で16条件を確認。18行全てについてattempts=success+lost、payload_link_B=1024×attempts、frame_link_B=1056×attempts、planned=送信数×受信者、missed=planned−on_time等の集計を照合しPASS。背景条件2行は集計のみ、時刻列の独立再現ではない。元50 seeded trees×2方式のassertはコード・ログを確認したもので独立100再試行ではない。

- 無損失trunk：8者への3リンクずつの24試行→共有幹線2＋枝8=10試行（58.33%減）。cap1で到達slot3..10→全員slot3、期限8で6→8。4連続releaseでは96→40、期限内6→32。cap4なら両方32/32期限達成（容量改善で期限差は消える、byte差は残る）。独立閉形式で同じp95/maxを再現。
- 幹線最初slot0の損失が1試行だけ起きるとunicast 7/8に対しshared 0/8。このモデルでは同じlink/slotに複数送信があれば全frameが同時に失敗するので、独立Bernoulli lossではない。unicastとsharedで同じslotに載るdelivery集合が違い、損害相関が異なることは期待される。
- 再送1（3slot後に再投入）で両方8/8到達、ただし期限5でunicast2/8、shared0/8。共有到達6slot、unicast最大11slot。「届いた」だけで期限を保証しない。再送は失敗即時既知のoracleであり、ACK/NACK、反応時間、再送トラフィックの制御・検出・経路障害回復は未実装。queue overflowのdropは再送しない。
- queue4 boundでunicast 7/32 vs shared 32/32。絶対frame-link bytesは、届かずdropが多いunicast22176Bの方がshared42240Bより少なくなる。成功/期限内/byteで分母を定義しない比較は誤解。背景送信はforeground byte集計外で別countとなる。
- starで共通幹線なし、両方式8試行・同じ期限内8・全員slot1。異なる配送計画detourはunicast16→shared11試行になるが期限内8→0。これは経路自体が異なるため純粋な共有方式の比較として掲げない。

## membership・保守

固定revision・全リンク属性・受信者集合の比較を呼出し側が正しく与えればstale checkは働く。変更revision、削除会員、cap改変は元テストで拒否し、reconvergent unionも拒否。ただしsimulate内部でcheckへ渡すrevision/membersはplan自身の値であり、実ネットワークの更新通知・途中join/leave・権限取消・古い配送の回収を実装していない。配送計画の更新と有効性を外部から確実に供給する必要がある。共通payloadを全会員が受領権限を持つことを前提とし、個人別内容・暗号化・プライバシー境界を勝手に共有してはならない。

結論：合意済み固定経路・単一メッセージの共同配送の抽象的コピー数、および期限/損失の負例を示す既存multicastの研究例として妥当。現実のTCP/QUIC/IP multicastとの性能比較、実回線帯域・p95・スループット・信頼性・SLA・費用改善の保証は不可。実用化なら同じ実装環境の成熟したmulticastやアプリ層fan-out、制御plane、実際の計画更新、独立/相関損失、再送を含む総wire bytes/成功率/期限/CPU/メモリの測定が別途必要。

再現: python3 packet-delivery-peer/check.py、results/check.log。
