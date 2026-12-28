# 夜間追加研究 v1.1 — 探索研究枝
2026-12-29 JSTの追加検証。v1.0-private-rc1を凍結したまま独立研究枝として公開します。独自の実装と文書は[MIT](../LICENSE)、外部資料は[NOTICE](../NOTICE.md)のとおりです。実災害予測・警報・PA設定に使用しないでください。以下は非公開時代の検証記録であり、v1.0への統合や人間の専門家査読を意味しません。

## 検証済み追加項目（02:52 JST）
- [人工2D可変水深の製造解](physical-convergence/README.ja.md)：周期境界、固定正水深、線形モデル。N16→128 L2誤差7.068e−5→1.055e−6 m、約2次収束。外力を省く負例は不収束、CFL違反を拒否。N16のcore比較4,352値、誤差6.95e−18 m以下。
- [公開解析式との照合](public-benchmark-review/REVIEW.ja.md)：磯部2024の水深段差反射・透過、人工パルス8条件。最大相対L2誤差9.636%→0.1480%、約2次。閉端反射を観測窓に混ぜた負例も保存。実測データではない。
- [人工2D室内音響](acoustic-room/README.ja.md)：剛壁・無損失。固有モード格子収束。13照会反復の比較は矩形9.851→2.746ms、対称障壁9.752→2.705ms、単発はむしろ不利。SPL・実会場・3D・PA判断は未検証。
- [人工スカラー開口・干渉](optics-scalar/README.ja.md)：独立有限差分と162比較、124,740サンプル、最大誤差4.55e−15。同相2倍、反相0、強度単純加算なら2倍と誤る反例。完全遮断0。光学精度やMaxwell方程式、偏光の検証ではない。
- [明示的反証5件](falsification/README.ja.md)：時変境界、非線形、分散項の誤った半径、支持下界と検出閾値、極端な浮動小数点打消し。条件を破ったときの具体的な失敗。
- [時間因子数学候補](temporal-math/README.ja.md)：Lean14定理と独立36グラフ2,096観測、20,806テンプレート係数、9,879厳密零prefix、完全有理数一致。既知の離散畳み込み再利用の構成であり、資源・実装検証は別途。
- [演算候補の名称と状態](METHOD-CANDIDATES.ja.md)。図解・Xに添付可能な誠実な性能図は public-communication/ に保存。外部投稿は未実施。

## 追加探索（03:10 JST）
- [時間因子](temporal-factor/README.ja.md)、[査読](temporal-peer/README.ja.md)：長い共通励起の繰返しで有利、短い単発・異質入力で逆転、作業量上限を追加。
- [局所補正](dynamic-correction/README.ja.md)、[数学](dynamic-math/README.ja.md)、[反証](dynamic-peer/REVIEW.ja.md)：β=0の線形時変少数辺。一辺8照会1.56→0.58ms。18辺・長時間・全場では逆転。時変相反性と個別CFLによる安定保証の反例。
- [時変因果支持](time-varying-support/README.ja.md)：48厳密例、3,556点中1,240零を安全に除外。静的unionより絞れるが、支持内で波が観測される保証はない。
- [逐次観測](streaming-observation/README.ja.md)：有限H。疎イベントの平均改善と、集中/密観測の最悪時増大の両方を記録。
- [複素応答](complex-response/README.ja.md)、[独立査読](complex-peer/REVIEW.ja.md)：実係数固定線形系、12比較最大誤差3.82e−15、非線形強度・複素係数交換の反例。
- [3Dスカラー](scalar-3d/README.ja.md)：1920頂点、全条件最大差3.33e−16、疎8照会2.47→0.915ms。全場キャッシュでは速度とメモリを交換。
- [軌道商状態](orbit-state/README.ja.md)：4032→504状態（3D一様クラス）、8照会全場復号込み10.49→3.32ms。非一様入力拒否。不均衡クラスは重み付き対称。
- [結合場](block-state/README.ja.md)：独立2配列36比較誤差9.99e−15、結合時・非結合の到達検査。一般ベクトル波ではなく未計時。
- [分散と非局所支持](dispersion-boundary/README.ja.md)：有限水深近似の物理誤差とグラフ支持は別。8周期格子距離4の非局所応答1ステップ50/25623。
- [実験データの適合性](public-benchmark-review/experimental-data-review/REVIEW.ja.md)：公開波浪データはkh≃1.8で浅水近似不適合、誤適用を避けた。実観測との一致は未検証。
- [線形基底実験](basis-factor/README.ja.md)、[独立数学](basis-math/README.ja.md)：非対称鎖H64で3355→882係数、環では427→434と逆転。厳密復元≠f64復元。近接基底の破綻反例。
- [2026 AI数学](ai-math-2026/REVIEW.ja.md)、[ATG原典点検](ai-math-review-of-atg/REVIEW.ja.md)、[局所平滑化](ai-wave-smoothing/REVIEW.ja.md)：理論適用範囲を分離し、既知の被覆への帰着を実験。論文の直接転用・計算速度保証の主張はしない。

## 03:17 JST追加
- [疎ペア](sparse-pair-selection/README.ja.md)：100二部小グラフ全探索、31要求で16→2solve、準備11.646→1.486ms。キャッシュ論理量は同じ。直積/独立matchingでは不利。
- [結合場・逐次観測の独立査読](block-stream-peer/REVIEW.ja.md)：異質量、有限H再初期化、バーストとoverflow反例。
- [モード因子](modal-factor/README.ja.md)、[独立数学](modal-math/README.ja.md)、[独立checkpoint比較](modal-peer/README.ja.md)：均一周期格子の既知Fourier対角化。256²・8seek総18.10〜18.76ms vs時刻順直接57.44〜57.61ms。連続再生では逆転。準備済み密checkpointも速い。丸めにより厳密零を非ゼロ化する反例。
- [生成イベント映像](visual-encoding/REVIEW.ja.md)、[独立査読](visual-encoding-peer/REVIEW.ja.md)：特定合成4秒95B（共通デコーダー・cache別）から294,912画素完全一致。モデル外の移動模様は残差と合わせ6,020B。同じ固定モデル32本で準備込み約30%短縮、1/8本は不利。H264と一般圧縮優位は主張しない。checksum/復号器識別等は要追加。
- [映像量子化反証](render-quantization/README.ja.md)：高さ相対誤差0.709%でもパレット7.339%変化。強度区間が同一bin内の画素のみ許可、他は精度復帰し81,920サンプル一致。Lean5定理は閾値区間、GPU性能/IEEE全域厳密証明なし。
- [方式選択の契約](METHOD-SELECTION.ja.md)：厳密支持、精度、準備、保持、最大時間、復号時の費用を別契約に。

[Metal応答アトラス](shader-wave/README.ja.md)：実GPU96フレーム比較、4条件の色差最大13/1,572,864画素、支持圧縮・融合前後では全監査画素一致。持続キャッシュ6.29→3.63MB、8独立seek（4波）wall3.91→2.38ms準備込み、順次多数波では直接優位。比較MP4は直接対全アトラス共有。[独立査読](shader-wave-peer/README.ja.md)済（生画像、支援省略とMP4読込）。

## 実測・光学への接続（03:25 JST）
- [公開NTHMP BP5水槽](disaster-benchmark-next/REVIEW.ja.md)：固定小振幅の第一波に限定、g4既知入射でg5/6独立評価。最細の実測波形誤差16.59%/18.92%、ピーク時刻差各0.05s。WSGと独立離散法差5.42e−16m、単発前計算は不利。公式全問題とは別。[独立査読](disaster-benchmark-peer/REVIEW.ja.md)で指標再現。固定水深の[追加分散比較](disaster-benchmark-next/bp05-dispersive/REVIEW.ja.md)は波形誤差17.88→19.09%と悪化、ピーク振幅は改善。
- [公開実測ホールRIR](measured-acoustic-next/README.ja.md)：2地点PCM各192kサンプルを固定測定応答として使用。48合成イベントの直接FIR106ms→共有準備込み4.2ms、整数完全一致。[実数FFT追加比較](measured-acoustic-next/fft-comparison/README.ja.md)で同形48イベントは実数FFT10.74–10.79→共有4.16–4.17ms、異種48イベントは逆に約10.4倍FFT優位。[独立査読](audio-peer/REVIEW.ja.md)で整数1,128点と諸条件を照合。実音圧Pa・相反性・室内音響予測未確認。原データはCC BY-NC-SAのため再配布しない。
- [スカラーホログラム](holography-scalar/README.ja.md)：複素角スペクトルで二深度の数値合焦とクロストーク。疎観測反復でFFT4.78→PSF0.21ms、全場多数源ではFFT優位。2×2周期で非局所応答反例、単純位相抽出は劣化。既知技術であり実光学装置の検証ではない。[独立査読](holography-peer/README.ja.md)済。
- [物理検証の段階](VALIDATION-LEVELS.ja.md)：数理、離散実装、連続モデル、実測、現場妥当性を分ける。公開・v1.0変更なし。原文参照はURL/DOI、外部原本と原データは研究用ローカルのみに保管。専門家による査読は未実施。

## 再現性スナップショット
`python3 overnight-v1.1/verify-research.py` により凍結coreのSHA256を確認し、クリーンな一時コピー・空Cargo home・ネットワーク不要で30工程合格（Rustテスト6パッケージ、Lean8ファイル、5厳密oracle、4独立検査、5 Rust実験、映像符号化/独立復号のPython2工程）。[ログ](reproduction/offline-run.log)。GPU/Swift・外部実測・専門家査読は含まない。計測時刻の差は正常で、既存ベンチを正しさのgoldenとは扱わない。ホログラムのRustと独立DFT/FFT復元、量子化の実coreとPython検査を追加した拡張版はさらに34工程合格。[拡張ログ](reproduction/offline-run-extended.log)。

## 03:35 JST追加：実用化の入口
- [制約端末CEWS-A04](iot-edge-profile/README.ja.md)：無ヒープno_std、上位準備したQ13応答＋Q8 gainの積和。4受信×64tickで315B応答packet、Mac ABI指標RAM463B（packet含）対直接2064B。Mac端末相当処理約8.5–9.4倍、全256点で逆転。通常誤差max2.19e−4、最大gain16で誤差0.007811（理論上界0.0078125）。上位準備/通信・実MCU時間電力は別、packet識別子は認証でない。[独立査読](iot-edge-peer/REVIEW.ja.md)はLean7命題・2境界例、133,120係数と6,733切詰め、不正payload受理反例。
- [移動観測MOWS-A05](moving-observer-game/README.ja.md)：固定人工マップ4 NPC移動、76,800観測値比較、差2.44e−15、隔離室厳密零。疎8sessionの準備済み5.230→0.176ms、準備7.103ms込みで不利、損益推定12session。密条件・最大tickは別。前の受信位置/発生位置を現在座標へ移す反例。査読対応で有限性と異常系を追加、[独立再確認](moving-observer-peer/REVIEW.ja.md)済、別Python640値と集計76,800値を区別。
- [音響品質原典調査](audio-quality-review/REVIEW.ja.md)、[人工EQ実験](audio-correction/README.ja.md)、[独立査読](audio-correction-peer/REVIEW.ja.md)：既知正則化補正で人工周波数応答RMS 5.50→2.08dB、深ノッチの無制限逆は駆動飽和/大幅減衰。共通駆動上限の比較は同一出力音量とは異なる。因果FIR・実時間・実聴は未検証。公開HD650装着変動データはCloud既存HDF5 C APIで解析成功。[8学習/4評価](audio-quality-review/fabian-hpir/REVIEW.ja.md)3.3265→1.0509dB、[独立全495分割検査](audio-quality-review/fabian-hpir-peer/REVIEW.ja.md)も改善、左右共有の低域悪化・平滑の劣位あり。安価機器や聴感の証明ではない。補正は既存DSP、ARWS-A06は固定応答再利用の適用プロフィール。

## 配送ネットワークへの接続（03:38 JST）
- [時刻付き配送支持 TDPS-A07](timed-delivery/README.ja.md)：既知時刻の有向接続と待機による単一packetの可能到達。Lean3命題、100人工接続、5,400点時刻・2,958到達不能。静的union過大69件、各々到達可能でも容量1により2packet同時不可の反例。波の実数線形場とは別のBoolean契約。[独立査読](timed-delivery-peer/REVIEW.ja.md)で1636接続条件・27,540点時刻と512容量例の照合。

- [固定配送共有 PDWS-A08](packet-delivery-profile/README.ja.md)、[独立査読](packet-delivery-peer/REVIEW.ja.md)：同一固定経路での人工8宛先・4メッセージ（各メッセージ内で同一payload）の独立転送96→40リンク送信、仮定ヘッダ込み58.3%減、期限内6→32/32。共通経路損失/再送、別経路の遅延、到達失敗で費用が小さく見える反例。既知マルチキャスト、実ネット未計測。
- [IoT端末と配送を結ぶ設計案](EDGE-DELIVERY-DESIGN.ja.md)：モデル・packet認証、状態/通信/準備費を含む比較計画。実端末、通信電力、現場の安全性は未検証。

## 最終繰り返し検査（03:41 JST）
クリーン一時コピーのオフライン検査で、34工程版に制約端末/移動観測/音響補正/配送支持を加え44工程、さらに固定配送共有と独立配送監査を加え47工程が全合格。[47工程ログ](reproduction/offline-run-final.log)。GPU・Swift・実測原データ再現は別証拠。量子計算はユーザー判断で探索保留、[既知研究の接点メモ](QUANTUM-NOTE.ja.md)のみ。公開・v1.0変更なし。

## Pyxel・TTSへの接続（03:52 JST）
- [Pyxel音響](pyxel-audio-profile/README.ja.md)、[独立査読](pyxel-audio-peer/REVIEW.ja.md)：DriftWithMeの既存SEは一度登録済、Pyxel2.9.9のnative音源混合はPython処理でないため現行変更不要。独自ノイズ×固定FIRの64イベントは38.79→0.63ms（準備込みの完全PCM cache）、独立120効果/102,174サンプル一致。短単発・異種seedで利益なし。headless APIやoffline WAV保存の比較は実ゲームFPS・live mixer負荷と別。人工WAVは再生成可能でGit非同梱。

- [TTS線形加速profile](tts-acceleration-profile/README.ja.md)、[独立査読](tts-acceleration-peer/REVIEW.ja.md)：人工固定二段FIRの8回準備込み0.795→0.108ms（最終再計測。旧0.782→0.112msも保存）、dyadic完全一致。効率的な一段・短単発で利益なし、長密なら融合核のFFT-OLA優位、バーストで最大積和1147→8917。独立指摘後にstream初期化/flushを含む計時区間も揃えた。実Irodori/TTS全体・聴感未計測。Macの既設環境調査では実モデルを確認できなかったため、新規導入せず停止。
- [別機種Superlux実測](audio-quality-review/fabian-superlux/REVIEW.ja.md)：8学習/4評価において自機補正2.83→1.56dB、HD650の補正流用3.64dBで全8保持悪化。逆方向も自己専用1.05dBに劣る。価格・実音質・現場実装未検証、原データ旧ライセンスCC BY-NC-SA4.0を尊重して非同梱。[独立査読](audio-quality-review/fabian-superlux-peer/REVIEW.ja.md)で同機種56行/異機種24行の全集計・全495重複分割、学習データ分離を照合。

追加のTTS線形試作・独立検査・Pyxel独自合成を加え、クリーンコピーのオフライン再実行51工程すべて合格。[51工程初回ログ](reproduction/offline-run-audio.log)、ストリーム公平計時の最終修正後の[51工程ログ](reproduction/offline-run-audio-final.log)。Pyxel native、GPU、公開実測音声の検証は別証跡。
