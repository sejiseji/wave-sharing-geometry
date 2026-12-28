# IoT no_std edge profile 独立数理・資源査読

対象: ../iot-edge-profile/edge/src/lib.rs, src/main.rs, results/edge4.bin, results/edge-full.bin。review-sha256.txtに実対象SHA。原本変更なし。現時点の計算は固定256頂点周期ring（重み1/8、β=0）、H=64、8個の許可源、R=4または256、最大16イベント、信頼済みhostの準備済みpacket、i16 Q13係数、i16 Q8利得に限定。no_stdは依存/割当無しの実装条件であり特定MCUの性能・消費電力・通信成功を示さない。

## 1. 整数レンジ・操作数：合格

i16係数cの絶対値最大32768（−32768含む）、g∈[−2048,2048]、16個以下なので、任意tick/受信点における積、すべての和の途中、最終値について

    |g c| ≤ 2048×32768=67,108,864 = 2^26
    Σ|g c| ≤ 16×2^26 = 1,073,741,824 = 2^30 < i32::MAX.

全項同符号で実際に上限達成する合法値（元edge testsでも両符号）。i32加算の途中も三角不等式で安全。Q13×Q8=Q21、観測数値のデコードはraw/2^21。最大絶対利得8。入力batchは全検査後に追加され、len≤16、source<S=8、when≤next、next=0..63（64でFinished）の不変条件が守られる。負/時刻オーバーフロー無し。

1tick visits=現在までに追加した総イベント数×R≤16×256=4096。MACはこのうち係数にアクセスした件数で、ゼロ係数/ゼロgainでもSomeならカウントする。訪問とMACカウンタu16は安全。全window合計最大262144はu16で持てないため、外部集計はusize/u32以上（hostはusize）を使う。歴史イベントを消し忘れているのではなく、64tick固定の応答履歴に必要。ただし長時間rolling windowまたは17件以上への無検査拡張は不可。

Lean Std 7定理＋2決定例で積和上限、visit/window上限、packet形状最大を証明。公理はpropext/Quot.sound、sorryAxなし。Rustプログラムの完全形式検証ではない。

## 2. Packet構造とデータ来歴

HEADER18 bytes、map S×R、各row3bytes（a: u8、prefix後サンプル開始offset: u16）、i16サンプル列。row count≤64、a<64、offsetは過去rowの全suffix長の和に厳密一致、各row長=H−a。mapは255（窓内全ゼロ）または<count。全サンプル長が算出長と完全一致するため、合法範囲のs,r,tで係数読み位置は正確にpayload内。形状最大は18+8×256+3×64+2×64×64=10450bytes、総samples≤4096（offset u16に収まる）。実packetはunique displacementのため下記の通り小さい。

- 4rx: 18+32+9+256=315bytes、3row128係数
- full: 18+2048+192+4160=6418bytes、64row2080係数

**信頼境界**：parseは形状・contract tag照合のみ。タグそのものは認証ではなく、現在の公開リテラルIDを持つ攻撃者が形状合法のpayloadを改変しても検出されない。独立Python parserで各packet全切詰め（6733件）拒否確認、しかし係数bitflip・mapを255（zero）に置換したvalid-shape改竄例はどちらも受理。これは元コメントのtrusted host契約と整合するが、IoTの外部無線packetをそのまま信頼する設計ではない。受信路で別途認証/完全性（署名・MAC、再送/版管理、適切な認証キー管理）、contractをモデル/源受信ID対応・H・算術・support証明由来・payloadに結びつける運用が必要。単なるCRCだけで敵対改竄対策にはならない。IDは4/fullで同値だがRが区別されるだけで、座標やグラフの一意性を証明しない。アプリ側が許可ペアを誤らないこと。

Bank.coefficientのNoneは範囲外（不正s/r/t）と、合法範囲内の省略（map255、t<a）の2意味を兼ねる。Sessionは合法s,r,tに限定するためNoneを零処理してよいが、外部APIでNoneを無条件に零復号することは不可。必要ならAPIをResult<Option<i16>,...>等と区別する。

## 3. 省略零と量子化誤差

固定ringでQ=2I+L、Lの辺重み1/8、unit時刻t0注入後からradius1依存。t<ring距離dなら厳密零、d≥Hなら全観測窓内零。これは物理到達、ADC閾値、丸めて0となった係数ではない。Pythonでは独立に a_t=8^t u_t と整数化して a_(t+1)=14a_t+a_left+a_right−64a_(t−1) を計算、原packetの全133,120ペア時刻をFractionで検証。省略99,840全て真の零、Q13最近接丸め不一致0。全保持係数誤差の最大は1/16384（=半LSB）。形状検査だけでこれを証明したのではなく、この固定packetに対する実データ照合に基づく。

量子化前の真の応答KとQ13復号値c/Qの差≤1/(2×8192)なら、Q8整数gainに対し

    |E(t,r)| ≤ Σ_{live events} |g|/(256×16384) ≤16×2048/(256×16384)
              =0.0078125.

この bound は同じモデル・全対象unit coefficient・丸め非飽和の条件付き。Packet形状やIDのみ、別モデルや一般のf64由来の誤差は適用外。今回はexact Fractionで最も近いQ13と一致した。

5ケースの全観測も独立再構成と原ログ一致。最大gain16では0.007810855（bound0.0078125に接近、誤差キャンセルに依存しない）。Direct固定小数点はQ21の各stepでdiff/8をゼロ方向丸め、i64作業値からchecked i32 narrowingを行うため、同じ量子化・誤差ではない。独立実装でも最大誤差（該当順）2.49e−5,3.45e−5,4.99e−5,1.17e−4,7.57e−5と元ログ一致した。この例ではDirectの方が高精度。

さらに、この固定ring/Hだけに関する保守的な独立上界を計算した。exact kernel最大絶対値=2.09375、全64tick各時刻のL1= t+1をFractionで確認した。Direct Q21のdiff/8丸めを各tick各頂点<1 countの追加forcingとして重ね合わせると64tickの全時刻までの誤差≤Σ_{age=0}^{62}(age+1)=2016 count（約0.0009613）。全合法イベントのexact振幅＋丸め誤差は16×2048×8192×2.09375+2016=562,038,752 count<i32::MAX。途中のイベント追加の部分和も同じboundで覆える。これによりこの固定モデルと合法イベント範囲ではDirect比較のchecked narrowingも安全という条件付き整数検算。任意グラフ/非線形/別Hへは転用不可。この条件を実装に自動検証する証明器ではない。

## 4. 資源評価：有望だがMCU実証は未了

実測host AArch64/Mac:
- 4rx: packet315B、Bank48B、Session80B、値配列16B（Observationには別にvisits/MAC計4B相当）。直接2×256×i32=2048Bの状態。
- full: packet6418B、Bank48B、Session80B、値1024B、同じcounter。全場は既存直接法が有利。
- ざっくりpacketをRAM保持した場合の名目合計は4rx315+48+80+16=459B（counter/stack/呼出し/配置除く）、full6418+48+80+1024=6570B。BORROWしたpacketをFlashに持てるならRAMとは別。構造体サイズはhost実測で、MCU targetのABI、スタック、コードROM、alignment、通信バッファ、ライフタイム、ピークRAMは別測定。no_stdだけで実MCU対応・全メモリ量・電池持続を宣言してはならない。
- 4rx burst16は累計4096 visit/1024 MAC、full burst16 262144 visit/65536 MAC、peak訪問4096/実MAC2032。1tick最大4096 MACの一般形状上限と実モデル値を区別。
- packetの純payload通信bit数は315×8=2520bit、6418×8=51344bit。ヘッダ、フレーミング、認証、再送、無線wake、計算、host準備、ネット遅延、受信点時系列送信等は含まれていない。もし全値を送るなら64×R×4=1024B/65536Bの出力サイズ（実際の通信形式未定）。時刻ごとのローカル利用なら通信不要だが、実用途でどこにデータを置くかを明示する。
- 4rxの数値は既存hostベンチで直接より速いが、fullは遅い。複数実行で時間の変動が大きい（run1/2）。実MCUのcycle count, target-specific memory map/stack high-water, 冷/温通信時間、電力は確認前。採用は明示された許容誤差/照会数/メモリ予算と端末上計測に基づくべき。

## 5. 再現

    python3 audit.py
    lean Bounds.lean

results/audit.json, audit.log, lean.log, review-sha256.txt に結果。査読判定：**信頼済み固定packet、有限H/16events、少数観測用途の数値codecとして条件付き合格**。一般IoTネットワーク・MCU実性能・実物理センサ予測・他モデルへの適用は保留。v1.0及び対象実装は変更しない。
