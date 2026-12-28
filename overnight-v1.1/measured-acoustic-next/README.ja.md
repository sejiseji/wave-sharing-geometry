# 固定室内の公開測定RIRによる時間共有検査（非公開・研究候補）

音響の実データとして、次の候補を公式一次資料で選別。楽曲・音楽録音・音声コーパスは取得していない。実験はPCM整数の数値のみで、音声再生/音楽生成/音響制作はしていない。

## データ選定

- **採用（固定測定の数値波形再利用）**：Queen Mary, University of London, Centre for Digital Music の [Room Impulse Response Data Set](https://isophonics.net/content/room-impulse-response-data-set), Great Hall。2008年sine sweep測定、Genelec 8250A固定スピーカー、DPA4006無指向性マイク。公式資料の13×13位置の1m間隔、受音位置は12×12mの範囲。公式layout PDFで点番号を確認：x06は中央列、y06/y07は舞台側から数えた7/8行目（0始まりで6/7）。隣接受音点1m。源は舞台中央（図示、厳密3D座標/高さ/源との絶対距離は資料中で確認できず）。当時の測定構成固定。音圧Pa・源の絶対圧力への校正情報や時刻同期の厳密な伝搬基準は確認できない。PCMカウント（無次元ADCデジタル値）と秒は明確なので、**デジタル応答再利用に限定して採用**。
- [OpenAIR公式](https://www.york.ac.uk/physics-engineering-technology/research/communication-technologies/projects/open-acoustic-impulse-response-library/) は測定とモデルも収録する資料。公式アーカイブの対象IR詳細へのアクセスが不成立、今回の一次比較には採らず。第三者の再サンプル/正規化音源は使わない。
- [MeshRIR公式](https://www.sh01.org/MeshRIR/)：CC BY 4.0、48kHz/32768samples、無指向性Primo EM272J、5cm格子、音源1または32、詳細幾何メタデータ。密な位置比較・補間の将来候補。ただし大規模全データ取得は今回不要、未取得。源と受音を交換して測ったという根拠も未確認。

当該Great Hall公式ページは96kHz32bitと表示するが取得した2ファイルの実WAVヘッダは96kHz24bit PCM mono（各2s=192000sample）。実ファイルを優先し、変換や補正を加えていない。

**Attribution:** Centre for Digital Music, Queen Mary, University of London. Rebecca Stewart and Mark Sandler, “Database of Omnidirectional and B-Format Impulse Responses”, ICASSP 2010. データライセンスCC BY-NC-SA 4.0（公式ZIP内LICENSE）。本試験は非商用の私的数値研究のみ。原データ/文書は第三者へ再配布せず、ゲーム素材・商用利用の許諾を主張しない。もし将来配布なら許諾/ライセンスを改めて検討。

## 原データ来歴（ローカル限定）

- 公式 [Great Hall documentation/sample ZIP](https://isophonics.net/files/irs/greathall.zip) よりlayout、readme、LICENSEを確認。sample.wavは位置・チャネルを特定できず実験には使っていない。
- 公式 [Omni ZIP](https://isophonics.net/files/irs/greathallOmni.zip) 70,938,816bytes、ETag "6ad8d4fb-43a70c0"。HTTP byte range で末尾中央ディレクトリと目的の2エントリの圧縮payloadのみ取得、全アーカイブを落としていない。ZIP CRC検証・SHA256。2点以外の波形を取得せず。
  - Omni/x06y06.wav 576,044bytes SHA256 0a44d55024fb41345b99111c282cc2ce26437405de8566fade56883e2bd93ad2
  - Omni/x06y07.wav 576,044bytes SHA256 fb462f12db8b451f8f3387ef28c14358ed3a63fbc21dada85eb203b1f4a91c79

data-local/はGit除外。固定ハッシュの再取得スクリプトfetch_measurements.pyは当該版以外の入手に失敗する設計。元ZIPを全ダウンロードする必要はない。

## 実験の範囲

固定の測定IR Kを同一入出力ペアの既知デジタルFIRとみなし、抽象的な有限整数パルス列h（1または64samples、音楽でない）と独立イベント（1/12/48件、別時刻/利得、重複開始時刻含む）を数値処理する。直接基準はイベント入力の全係数を時刻ごとに正確に合算後、一つのFIRで畳み込む。別の未合算イベント展開でも参照。共有方式はK*hを1回作り、各イベント時刻/利得でシフト・合算。各IRは独立なキーとして保持。2秒の全実サンプルを使用し、末尾を含むすべての出力をi64で厳密比較、事前にi128で絶対値最大上界を確認しoverflowを除外。不要な正規化・前処理・切詰め無し。

測定では記録全体に微小ADCノイズがあり、両IRともサンプル0が非零。波面の初到達を0と解釈しない。勝手にノイズをゼロ化/因果支持切詰めしない。固定源の隣接受音点間でも192,000点中191,992点が不一致（最大差2,728,689 count）。場所が近いという理由で同一Kに見なすのは誤り。

### 結果（5回median、ms、2点の全出力厳密誤差0）

| IR | テンプレート・イベント | 直接 | 前計算 | 復元 | 準備+復元(medianの和) |
|---|---|---:|---:|---:|---:|
| x06y06 | 1・1 | 0.106 | 0.105 | 0.106 | 0.211 |
| x06y06 | 64・1 | 3.601 | 3.525 | 0.089 | 3.614 |
| x06y06 | 64・12 | 24.727 | 2.491 | 0.458 | 2.950 |
| x06y06 | 64・48 | 106.050 | 2.374 | 1.792 | 4.166 |
| x06y07 | 1・1 | 0.043 | 0.042 | 0.042 | 0.085 |
| x06y07 | 64・1 | 2.335 | 2.292 | 0.045 | 2.337 |
| x06y07 | 64・12 | 25.148 | 2.386 | 0.476 | 2.862 |
| x06y07 | 64・48 | 105.460 | 2.347 | 1.808 | 4.155 |

M4 Pro CPU、最適化Rust。前計算込みで48件の直接数値FIRより約25.4倍、12件で約8.4～8.8倍、単発は同等か損。出力長192,000～336,776samples、8条件すべて要素一致。これは同一の「測定済みFIR」再利用と直接畳み込みの比較であり、従来からあるpartitioned FFT convolution等との比較ではない。実録音の未知の物理応答・異なる部屋や機器・温湿度・人の移動・非線形・測定配置外の予測精度、現場の音を再現した品質、リアルタイムオーディオのdeadlineを保証しない。

### 相反性・物理接続

測定ではスピーカー固定、受音位置のみ変更。源受信点を物理的に交換した相反対データは**未確認**。機器伝達・指向性・配置・軸・校正の同一性も保証されない。理想対称伝播演算子の相反性をそのままMeasured PCM間の完全一致へ転用しない。実測swapを行い同じ条件（源強度/受音応答、位置、同期、環境）を校正してから比較する。今回は両受音点別々の応答を時間方向のみ再利用し、空間相反性による係数圧縮はしない。

## 再現

原データをgitに含めないので、適切な非商用研究用途の場合のみ以下で指定版を再取得:
```sh
python3 fetch_measurements.py
rustc --edition 2021 -O benchmark.rs -o data-local/benchmark
data-local/benchmark
```

results/benchmark.tsv に生計測値、data-local/に受領元ファイル。計測は試作であり採用・公開なし、v1.0未変更。
