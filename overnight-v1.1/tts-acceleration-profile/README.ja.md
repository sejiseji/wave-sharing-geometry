# 発話合成の固定線形後段と専用処理の適用調査（非公開・人工プロフィール）
2026-12-29 JST。TTSのうち波形側の固定線形演算を共有/合成できるかを検査。**非言語・非音楽の人工数列**を使用し、実TTSモデル・声質/話者参照・学習・発話生成・音源再生は実施しない。既存のFIR融合、polyphase/ConvTranspose、FFT overlap-addを利用する応用上の整理であって、WSGの新数学、TTSを高速化する新原理、実機製品性能の証明ではない。

## 一次資料：TTS全体と固定線形部分の区別
代表的なTTSは文章の読み・発音や韻律を決めるモデルと、波形を実際に生成する処理に分けられる場合がある。ただし全モデルがこの2段構成ではない。

- Shen et al., [Natural TTS Synthesis by Conditioning WaveNet on Mel Spectrogram Predictions (Tacotron 2, 2017)](https://arxiv.org/abs/1712.05884) / [著者所属研究ページ](https://research.google/pubs/natural-tts-synthesis-by-conditioning-wavenet-on-mel-spectrogram-predictions/)。文章からmelスペクトログラムを予測し、WaveNet系vocoderで波形化する構成。
- van den Oord et al., [WaveNet: A Generative Model for Raw Audio (2016)](https://arxiv.org/abs/1609.03499)。前のサンプル列に依存する条件付き確率モデルであり、任意利得・時間移動による固定IR和ではない。因果畳み込み実装があってもネットワーク全体は非線形・自己回帰。
- Ren et al., [FastSpeech 2 (2020)](https://openreview.net/pdf?id=piLPYqxtWuA) / [著者論文](https://arxiv.org/abs/2006.04558)。非自己回帰側の音響モデルに持続時間・ピッチ・エネルギーなどの条件を持つ。FastSpeech 2sの直接波形生成のように中間melを必須としない構成もある。
- Kong et al., [HiFi-GAN (2020), NeurIPS原論文 §2](https://papers.neurips.cc/paper_files/paper/2020/file/c5d736809766d46260d816d8dbc9eb44-Paper.pdf)。全畳み込み型generatorで、transposed convolutionとmulti-receptive-field融合等を用いて波形へアップサンプルするvocoder。線形演算子として切り出せる個別convolutionがあるが、生成器全体の非線形処理を固定線形とみなせない。
- Irodori-TTS v5の[著者技術報告](https://arxiv.org/abs/2612.20156)と[公式アーキテクチャ記述](https://github.com/Aratako/Irodori-TTS/blob/main/docs/architecture.md)：flow matching学習のDiTが音声VAEの連続latentを生成し、codecが波形へ変換する構成。durations/文脈/条件等と生成段に依存する。v5報告に基づく整理で、バージョンごとに仕様は変わり得る。今回Irodori本体・DACVAE decoderの実際の層分解・各段の時間は調べていない。どの部分が何%を占めるか不明であり、この試験からIrodoriを何倍速くできるとは言えない。
- 既存最適化の根拠: [PyTorch公式ConvTranspose1d](https://docs.pytorch.org/docs/stable/generated/torch.nn.ConvTranspose1d.html)、[SciPy公式upfirdn](https://docs.scipy.org/doc/scipy/reference/generated/scipy.signal.upfirdn.html)（polyphase実装で挿入zeroの計算を削減）、[MathWorks公式Overlap-Add/Save](https://www.mathworks.com/help/dsp/ug/overlap-add-save.html)（FFTブロック畳み込みと尾部の和）。ConvTransposeは畳み込みの数学的逆ではない。以下の試験はPyTorch/SciPy等の最適化済みライブラリや実NNと競争した値ではなく、同一Rust人工実装間の限定比較。

### 共有できる条件と共有できないもの
固定フィルタ係数・入出力channel対応・stride・padding/crop・サンプルレート・初期/境界・算術・入力状態が同一で、間に非線形処理がないこと。固定IRやFIR応答、線形upsampling、固定後段EQ、既知のストリーム尾部の再利用/加算はWSG的な「条件付き共有」の契約整理に使える。
発音や読み、文脈依存の音素/共調音、ピッチ/速度/アクセント、条件付き話者/声質・韻律、確率サンプリング、非線形activation/正規化/注意、生成状態、codecの非線形は固定IRではない。同じ音素や文字でも前後文脈・モデル条件で出力が変わるため、音素単独cacheで品質を維持できる保証はない。完全一致する入力・モデル/話者条件・seed・境界/状態等で保存済み結果を利用するキャッシュは別の既存手法であり、意味的な等価性を波動幾何から証明したものではない。

## 人工の比較構成
粗時刻の数列x_c[i]（符号付き有理数、C channels）、stride U、固定短パルス形状p_c、固定FIR h_c。すべて人工で、声や音楽の特徴ではない。二段基準は

    a_c[t] = Σ_i x_c[i] p_c[t−iU]
    y[t] = Σ_c (a_c * h_c)[t]
    y[t] = Σ_c Σ_i x_c[i] k_c[t−iU], k_c = p_c*h_c.

範囲外の係数は0。全出力長は(F−1)U+P+L−1、F=粗時刻数、P/L=各FIR長。bias、padding/crop、状態依存なし。例えば1回ずつの手計算 x=[2,−1], U=3, p=[1,−.5], h=[2,1,−1] はk=[2,0,−1.5,.5]、出力[4,0,−3,−1,0,1.5,−.5]。全方式、1粗時刻ずつのblock処理にて一致。

比較方式:
1. 直接二段FIR：既知zeroは演算せず、pのstride scatter後にhを直接FIR。p=[1]の一段条件では既存効率的なstride scatterを直接利用。
2. 事前結合/直接stride scatter：k=p*hを一度準備し、non-zero xごとにshiftしてgain積和。既知の線形FIR融合、単一ConvTranspose-like層の直接実装そのものであり、既存の最適化された一段演算に対する独自高速化ではない。
3. FFT-OLA：事前結合と排他的な方式ではなく、結合kの周波数応答を準備し、output-rateのブロックFFT・積・逆FFT・overlap-addで線形畳み込み。入力zero挿入列をバッファに書くが、直列zeroのMACを行う基準ではない。空ブロックはスキップ。FFTサイズはケース依存の固定ルール。一部の長いケースは単一FFTブロック。
4. 因果block逐次：直接2段ではp/h双方の尾部を保持、事前結合ではkの尾部だけを保持。64粗時刻ずつのblock、到達したサンプル数の出力を順に返す。最後の余剰ゼロは有限出力長に従い切詰める。正しさ比較用に出力を全保存したが、実ストリームなら出力consumerへ渡せる。既存FIRストリームに対する合理的な比較。

Rust標準ライブラリだけ。独立テスト4/4 PASS：7条件×3入力変種の全サンプル（末尾込み）、手計算7サンプル、集中負荷と非線形反例。直接/結合/streamingはdyadic係数の有限試験で絶対差0、FFT-OLAは最大5.32907e−15。任意の浮動値・実装・異なる層条件に対しこの厳密数値を保証しない。
非線形反例：p=[1,1], h=[1,−1]で第一段の出力を±.5にclipしてから第二段へ渡した値は、間にclipがないp*h合成と一般に異なる。実ネットのactivation等を無視して全段を融合してはいけない。

## 数値・計時（人工条件のみ）
同一Mac arm64、Rust release、2回独立プロセス、それぞれ5反復・方式順をローテーションした中央値。variantごとに数列を変え、p/hは固定。directとcombined/FFTは準備を除いたqueryのみの対比を隠さず、以下は全照会の合計時間μs、共有/FFTは準備込み。baselineもzero-aware、既存一段条件は上記同一scatter。入力生成・正しさ監査・I/Oはタイマー外。GPU/NPUや実時間TTSのフレームレートとは無関係。実データのWAV作成なし。

|人工条件|F/C/U|P/L|照会数|直接|事前結合|FFT-OLA|
|---|---|---|---:|---:|---:|---:|
|短1use単発|1/1/8|7/31|1|0.208|0.209|3.668|
|既存一段dense|512/4/8|1/15|8|72.708|72.916|3417.666|
|短2段dense単発|512/4/8|7/31|1|110.084|15.667|416.209|
|短2段dense反復|512/4/8|7/31|8|781.500|111.833|2994.916|
|短2段疎・分散|512/4/8|7/31|8|116.125|18.417|2714.750|
|短2段疎・集中|512/4/8|7/31|8|131.750|20.000|370.000|
|長2段dense|1024/2/2|128/4096|1|1720.708|856.125|440.458|

run1も方向性一致。短い2つの線形段を1段へ結合すると中間配列と重複積和の削減で短2段反復は約7倍。この値は既存の効率的な単一ConvTranspose-likeとの比較ではなく、2段の数学的融合である。既に一段の最適化を済ませた条件は同じコードであり、測定差は再利用による独自加速を示さない。長密条件ではFFT-OLAが共有scatterより約1.94倍速く、準備/容量を許せるなら逆転。短単発では準備が無益。準備時間の別値・最大誤差はbench1.csv, bench2.csvを参照。実際のCPU SIMD、NPU fused kernels、tensor library、FFT libraryはこの人工手書き実装より優れる可能性があるため、採用前には最適化済み実機backendとの公平な比較が必要。

### ストリーム・メモリ・最悪条件
短2段固定では元p/hの係数1216B（4 channels）、結合だけ1184B（ほぼ同じ、両方を持つなら合計2400B）。FFTの計画索引/twiddleと周波数応答は40960B（別cast/ワーク/時間領域kernel等を除く）。
64粗時刻の因果blockで、事前結合のwork+tail配列要求は4672B、元2段の各channel尾部+逐次処理のwork要求上界13728B。これはテストコードの数値配列要求であって、実RAM/stack/allocator/出力consumer/モデル・通信・backendの追加記憶は含まない。長密ケースでは結合係数67568B、FFT計画+スペクトル393216B、結合stream work+tail68576B、直接2段streamはflush時まで含め135104B。FFTも準備中には元kとスペクトルが共存する。
run2短2段denseの最初のvariantを因果blockで処理した3反復の観測最大総時間は事前結合13.584μs（worst block2.000μs）対二段103.418μs（worst block18.167μs）、共有側の別準備は0.333μsの中央値。独立査読でstream_scatterの末尾flushはタイマー外、stage_streamはタイマー内、初期化もblock外と判明した。したがって上のstream時間は異なる計測区間の診断値であり、同一総処理やdeadline比較の根拠にはしない。観測最大はCPU実時間の保証値ではない。公平なbatch性能表は別である。既に一段のstreamでは同じコードであり、個別タイミング揺れを性能差としない。
同じ全体active 241（4 channels×512粗時刻に対して疎）でも、8frameごとに分散させた場合は最大block31 use/1,147積和、1blockへ集中させると241 use/8,917積和（約7.77倍）。カーネル長37では理論上最大64×4×37=9,472積和/block。このように平均疎性のもとでもバーストが多い条件の遅延・バッファ・処理上限を設計しなければならない。実世界のFIFO/xrun/最悪CPU latencyは未検証。

## 発話合成加速装置へ進める場合
現段階では、固定FIR/upsampling/stream処理の条件付き共有は既存のDSP的な入口として可能。しかしTTS全体が線形波の足し算ではないため、専用装置がどこまで有効かはモデル別計測が先。例としてIrodori v5、他のvocoder/codecのどちらも、テキスト処理、duration、DiT/音響モデル、vocoder/codec、線形後処理の各時間・初回音声までの時間・real-time factor・RAM/VRAM・消費電力を切り分けて測る。
最も時間を占める段が非線形モデルであれば、固定後段だけの改善は全体高速化にほとんど効かない。Amdahlの例として処理全体の5%だけ7倍にしても全体約1.045倍、30%なら約1.346倍（仮定であり実測でない）。既存GPU/NPU/CPUコアでのConvTranspose・量子化・KV/状態cache・ストリーミングなどを適切に利用し、固定線形部分が十分な負荷を占めて初めて専用DSP/FPGAの意義を比較できる。
装置側の候補は固定係数をローカル保持し、valid strideと有限尾部、入出力ID/モデル版・係数版を確認した上で、線形合成を反復する小さなcoprocessor。ホストとの転送・DMA・バースト・実端末電力・PCM出力のタイミング・サンプル量子化・不可聴化/聴感検査・モデル更新失効を含めて既存DSPに対する差を検証する必要がある。現試験はハードを設計/動作させたものではなく、CPU上の数値的な入口に限る。

再現: `cargo test --release --offline`、`cargo run --release --offline`（Rust標準ライブラリ、外部crateなし）。results/bench1.csv、bench2.csv、tests.log、run1.log、run2.log。既存v1.0のRust core不使用・無変更、音声/話者/学習モデル・音楽の取得/生成なし、外部公開なし。

[独立査読](../tts-acceleration-peer/REVIEW.ja.md)では別整数計算の融合/stream尾部と非線形/途中cropの反例、2ログ14行の容量・演算数を照合。上記stream計時区間の差と実FFT/BLAS/任意TTS未計測を明記。
