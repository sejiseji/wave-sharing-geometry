# 固定周期媒質の波紋シェーダー・共有応答実験（非公開）

## 要旨
Apple M4 Pro の Metal compute で、同じ離散波動方程式と RGBA8 色変換を使い、逐次直接計算と、固定の波紋応答を平行移動・時間シフトして合成する描画を比較した。連続再生は直接計算が有利だが、異なる入力履歴の指定時刻だけを飛び飛びに描画する際には共有が有利だった。因果支持によるゼロ省略は結果を変えず、一つの応答表の保持量を42.34%削減した。実験上の離散波紋であり、海面・海岸の物理モデルや実ゲームへの移植ではない。

## 契約と比較
128×128周期格子、96時刻、β=0、係数c²=1/8（無次元）。初期値ゼロ、同じ5×5ブラシ（中心からの距離0,1,2で1,0.625,0.125の分離積）。時刻0は入力を注入済み。以後 u[t]=2u[t−1]−u[t−2]+(1/8)L u[t−1]+f[t]。整数座標の平行移動と整数時刻の遅延、振幅を変えたイベントを加算する。固定均質周期境界のため、線形・平行移動不変のインパルス応答で再構成可能。時刻tのブラシ支持は座標方向の距離t+2以内で、それ以外は厳密ゼロ（周期座標、範囲が格子幅以上なら全域）。実数上の等価性であり、浮動小数点の加算順序は異なる。

- 直接：Metal 3状態循環バッファの格子更新→色変換。
- F：単一の全時刻応答表→イベントの平行移動・時間シフト合成→同じ色変換。
- C：Fを支持矩形へ格納し、局所索引で合成→同じ色変換。
- FC：Cの5近傍サンプルを直接合成し色変換を一つのGPU dispatchで行う。中間高さ場を生成しない代わり、イベントごとに5サンプル読み出す。
- 色変換は高さ、傾き、光沢、31等分量子化（各ch最大32値）を利用する同一式。全て実Metal computeの結果であり、CPUで画像を合成して水波を擬似描画する手法ではない。CPUはイベント準備・Metal dispatch・監査／書出し。GPU内の依存dispatchに明示的バリアを設定した。fastMath無効。

固定条件の変更をキーで拒否する（格子、時刻範囲、係数、ブラシ、境界）。負例で壁を設けた直接計算に、あえて古い均質応答を適用すると、一場面16,384画素のうち978画素が変化、最大高さ誤差0.2173213。従って固定応答を異なる障害物配置へ流用してはならない。任意媒質・任意ブラシ形状・動的境界・非線形波を扱う一般APIではない。

## 数値・描画の検査
全96枚（1,572,864画素／条件）を比較。支持圧縮で省略された666,314個の全係数が数値として厳密零（±0許容）であり、保持係数は元表とbitPattern一致することを確認。CとFCは元表Fと数値・RGBA8画素が全条件で完全一致。直接 vs Fの差はFP32加算順の差により生じる。

| イベント数 | 最大高さ絶対誤差 | 高さRMS | 色が変わった画素 | RGB最大差（8bit） |
|---|---:|---:|---:|---:|
| 1 | 1.70e-7 | 8.35e-9 | 1/1,572,864 | 8 |
| 8 | 2.91e-7 | 2.89e-8 | 2/1,572,864 | 9 |
| 32 | 9.83e-7 | 7.39e-8 | 13/1,572,864 | 9 |
| 4（映像） | 4.62e-7 | 3.55e-8 | 6/1,572,864 | 9 |

最大の画素差率は約0.000826%。色が段階的に変わる閾値の近傍で微小な高さ差が色の1段階差になる。RGBA8監査の結果はMP4の画素差評価とは独立。連続2プロセスで比較PNG・96枚の生RGBA列はSHA-256一致。

## 時間（ms、2独立プロセス×4反復、中央値）
各計測ラウンドで順序を入れ替えた。連続再生：異なる3本の入力列（各96枚、計288枚）。指定時刻：異なる入力履歴8本の指定8枚（時刻18,77,42,93,29,81,55,88）。後者の直接計算は各履歴の必要時刻まで進め、要求された1枚だけ色変換する。**同一履歴の順次再生済み全場をキャッシュする方式に対する優位性は測っていない。** 下表のF/C/FCは準備込み（直接は準備不要）。GPU時間はcommand bufferのGPU実行区間合計。wall時間はCPU側割当・各時刻のイベントfilter/encode・コマンド発行・同期待ちを含み、プログラム初回起動、シェーダーコンパイル、イベント生成・事前checkEvents、数値監査、書出しを含まない。

|ケース|直接 GPU/wall|F GPU/wall|C GPU/wall|FC GPU/wall|
|---|---:|---:|---:|---:|
|連続1波|3.236 / 4.384|3.527 / 4.971|3.693 / 5.525|3.082 / 4.926|
|連続8波|3.155 / 4.546|4.797 / 6.594|4.788 / 6.581|8.630 / 10.650|
|連続32波|3.509 / 4.943|9.252 / 10.993|10.428 / 12.427|23.413 / 25.193|
|指定4波|2.236 / 3.911|0.561 / 2.383|0.674 / 2.566|0.584 / 2.565|
|指定32波|2.221 / 3.828|0.738 / 2.342|0.758 / 2.660|1.138 / 2.926|

全応答表の準備中央値はGPU0.365／wall0.719ms、支持圧縮の追加はGPU0.062／wall0.333ms。準備済みの連続1波FCはGPU2.658／wall3.907msだが、連続8・32波は悪化する。したがって大量の波のリアルタイム連続計算は直接方式を選びたい。編集タイムラインのスクラブや、同じ固定媒質で発生位置・時刻・強さを変え、必要な時刻だけレンダリングする用途が候補。ゲーム全体のフレーム時間、エンジン結合、他機種、消費電力は未検証。

## 保持量（論理配列バイト数）
全表 1,572,864×4=6,291,456 B。支持圧縮後3,626,200 B＋96時刻の索引16 B×96=1,536 B、計3,627,736 B（42.34%削減）。構築時は全表と圧縮表が共存し、これはピークメモリやGPUドライバーの割当量ではない。直接状態3×65,536 B、F/Cの合成には高さ場65,536 B、FCは本番色変換経路に高さ場不要（監査用高さ場などは実験用）。描画出力・イベント・定数・コマンド等は別。96枚出力の生RG​​BA（各経路6,291,456 B）は全方式共通のため応答表保持量と区別する。実ゲームでフレームを保存しない場合、全出力列も不要。

## 実映像
`results/ripple-comparison.png` は実GPU描画4時点（16,32,56,80）の直接／共有／絶対RGB差×16。 `results/ripple-direct-vs-shared.mp4` は左直接、右共有、256×128、96枚、24fps、4秒、無音。96フレーム全てGPUの実生RGBA列を並置のみで符号化、補間なし。MP4を復号して枚数・タイムスタンプ・大きさ・無音を確認（`video-verification.log`）。H.264は非可逆であり、復号後RGBの差はGPU等価性の証拠にはしない。画面は人工の青緑の平面波紋で、実際のカミト海岸ではない。

## 先行研究との関係
波の基本解・重ね合わせ・局所支持／応答キャッシュは既知で、本実験は新たな物理法則・新規性の主張ではない。以下は関連する一次資料であり、その手法との速度優位は未計測。
- Schreck et al., 2019, [Fundamental Solutions for Water Wave Animation](https://visualcomputing.ist.ac.at/publications/2019/FundamentalSolutionForWaterWave/): 基本解による水波アニメーション、時間依存波紋の重ね合わせ・GPU描画。固定環境の前計算の考え方も関連する。
- Yuksel et al., 2007, [Wave Particles](https://www.cemyuksel.com/research/waveparticles/): 波粒子を用いた水面の高さ場生成と描画。
- Jeschke & Wojtan, 2015, [Water Wave Animation via Wavefront Parameter Interpolation](https://visualcomputing.ist.ac.at/publications/2015/WWAvWPI/): 波面の補間による反射・回折・屈折を含む方法。
- Jeschke & Wojtan, 2017, [Water Wave Packets](https://visualcomputing.ist.ac.at/publications/2017/WWP/): 波束による水波描画。
- [Generalizing Shallow Water Simulations with Dispersive Surface Waves (2023)](https://visualcomputing.ist.ac.at/publications/2023/GSWSDSW/): 分散表面波と浅水流の組み合わせで、本試作より物理的対象が広い。
- Apple [MTLCommandBuffer.gpuStartTime](https://developer.apple.com/documentation/metal/mtlcommandbuffer/gpustarttime): GPU時間計測の基準。

## 再現
macOSのSwift/Metal/AVFoundationを使用。既存v1.0ソースとタグは不変。
```sh
mkdir -p results/frames
swiftc -O Ripple.swift -o RippleMetal -framework Metal -framework CoreGraphics -framework ImageIO
./RippleMetal >results/run1.log
shasum -a 256 results/ripple-comparison.png results/direct-96.rgba results/shared-96.rgba >results/visual-run1.sha256
./RippleMetal >results/run2.log
shasum -a 256 results/ripple-comparison.png results/direct-96.rgba results/shared-96.rgba >results/visual-run2.sha256
cmp results/visual-run1.sha256 results/visual-run2.sha256
swiftc -O Video.swift -o RippleVideo -framework AVFoundation -framework CoreVideo
./RippleVideo >results/video-verification.log
```
最終計測値は `results/run1.log`, `results/run2.log`, 集計した中央値と最小最大は `results/summary.csv`。開発過程の旧測定は参考に過ぎない。

独立査読（../shader-wave-peer/）：周期L∞支持の有理数小例7,280応答・1,045省略零を確認。Manhattan半径とは異なる。実アトラスの算術容量と生RGBA/MP4を独立照合。MP4は直法対全アトラス（packed/fusedはGPU監査の等値で別証拠）。

呼び手が現時点のモデルkeyを正しく渡す必要があり、自動的な壁変更検出ではない。任意極端gainのoverflow制御は未実装。信頼された限定fixtureのみ。
