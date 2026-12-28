# WSG 演算候補の独立記録
この枝は v1.0-private-rc1 を起点とする追加研究。既検証のタグ・main は変更しない。以下の識別子は研究上の命名であり、新規発明・商標権・特許性を意味しない。

|識別子|正式候補名|概念・現在の検証範囲|
|---|---|---|
|CQWS-001|因果商波共有 / Causal-Quotient Wave Sharing|代表化と、因果支持で証明された零接頭区間の省略。v1.0 private RC|
|TFWS-002|時間因子波共有 / Temporal-Factor Wave Sharing|固定テンプレート畳み込み、時間・利得で復号。数学・実装・独立査読済、資源/単発逆転あり|
|LCWS-003|局所補正波共有 / Local-Correction Wave Sharing|基準応答を使う時変少数辺補正。β=0、変動辺候補固定。反例あり|
|SOWS-004|逐次観測波共有 / Sequential-Observation Wave Sharing|有限セッション逐次イベント。既知overlap-add。バースト・密観測で逆転、独立査読済|
|CRWS-005|複素応答波共有 / Complex-Response Wave Sharing|実対称演算子に対する複素入力/観測。独立比較・反例済、複素媒質一般ではない|
|OQWS-006|軌道商状態共有 / Orbit-Quotient Wave Sharing|外部equitable partitionとクラス一様入力、縮約状態全場復号。重み付き相反。数学独立確認|
|CFWS-007|結合場波共有 / Coupled-Field Wave Sharing|実・正・対称な二成分スカラー結合を頂点へ展開。人工例、一般ベクトル系ではない|
|SPWS-008|疎ペア波共有 / Sparse-Pair Wave Sharing|因果支持の後に相反性と被覆で端点単位solveを選択。二部の最小端点数のみKőnigで保証。Rust証明書・独立全探索100例|
|LBWS-009|線形基底波共有 / Linear-Basis Wave Sharing|固定Hの応答代表の厳密線形基底。独立FractionとLean、f64と容量負例。Rust速度未検証|
|MFWS-010|モード因子波共有 / Modal-Factor Wave Sharing|固定均一周期、DFT対角化で任意時刻復号。独立数学・端点・checkpoint比較|
|RAWS-A01|応答アトラス波共有 / Response-Atlas Wave Sharing|映像適用プロファイル。Metal波紋アトラスで因果支持・平行移動共有|
|GEWS-A02|生成イベント波共有 / Generative-Event Wave Sharing|映像適用プロファイル。固定生成モデル/イベントpacketと残差で再生|
|HDWS-A03|ホログラム回折波共有 / Holographic Diffraction Wave Sharing|映像・光学適用プロファイル。固定複素回折のPSF共有・FFT比較、非局所支持反例。|
|CEWS-A04|制約端末波共有 / Constrained-Edge Wave Sharing|IoT適用プロファイル。上位応答準備、固定小数点の有限session復号、通信・資源条件。|
|MOWS-A05|移動観測波共有 / Moving-Observer Wave Sharing|ゲーム適用プロファイル。固定媒質、既知候補点を移る受信者、発生点・時刻の履歴を保持。|
|ARWS-A06|音響応答波共有 / Acoustic-Response Wave Sharing|音響適用プロファイル。固定測定IRの再利用と既知の正則化補正、実音質とは区別。|
|TDPS-A07|時刻付き配送支持 / Temporal Delivery Path Support|通信適用プロファイル。有限時刻の既知有向接続、単一packetのBoolean到達。容量/同時配送は別契約。|
|PDWS-A08|固定パケット配送共有 / Packet Distribution Sharing|通信適用プロファイル。既知の配信木で同一payload共通辺送信を共有。容量/損失/再送/期限の別契約。|
|PXWS-A09|Pyxel動的音響共有 / Pyxel Procedural Audio Sharing|ゲーム音響適用プロファイル。独自合成・固定IRの反復再利用。既登録native音源は置換しない。|
|TSWS-A10|発話合成線形波共有 / TTS Linear-Stage Sharing|発話合成適用プロファイル。固定線形FIR・因果block・既知融合。実TTS全体ではない。|
|TVCS-OP06|時変因果支持 / Time-Varying Causal Support|補助演算。β=0の既知時変辺順序で安全な時刻依存支持。見かけの到達/実振幅と区別|

CQWS以外の候補はv1.0未統合・未承認。実装統合、適用契約、反証、数学、独立参照、時間・容量実測、先行資料・再現の整備を個別に判断。既知技術の組合せを新しい物理原理とは表現しない。

RAWS/GEWS/HDWSは応答共有の映像向け適用プロファイルであり、新しい数理演算を独立に発明したと主張する識別子ではない。[採否プロトコル](METHOD-SELECTION.ja.md)。
