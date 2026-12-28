# Pyxel合成試作・独立査読（非公開）

判定：研究用の限定プロファイルとして妥当。現在のゲームへの速度改善としては未実証。ゲーム本体・公開リポジトリは変更しておらず、実音声再生も行わない。入力は人工の非楽曲ノイズ・パルスのみ。

## 既存ゲーム / 公式Pyxelの区別
ローカル既存DriftWithMeの確認対象HEAD 552c7cba4faa99f6f08f892b3e0d6c1882bb6e32 の `src/drift_with_me/audio.py` では、AudioEngine.setupが通常SE・会話・受付・特殊SEを一度登録。通常イベント再生側では登録済みslotをplayする。再生に伴うgain、優先度、mute、lifecycle制御も存在。これらを変えない限り毎イベントの登録を省略する改善は既に実施済み。最新ゲームHEADとの差分は今回未確認だが、現存版の設計上は一度登録済み。

公式Pyxel 2.9.9の実装を参照：
- [audio.rs](https://github.com/kitao/pyxel/blob/v2.9.9/crates/pyxel-core/src/audio.rs): 音声コールバックからnativeレンダリング、Blipの生成音とPCMの混合。play/stopに音声ロックあり。
- [channel.rs](https://github.com/kitao/pyxel/blob/v2.9.9/crates/pyxel-core/src/channel.rs): PCM位置を進めるnative mixerは固定小数点gainと整数丸め・クリップを扱う。
- [sound.rs](https://github.com/kitao/pyxel/blob/v2.9.9/crates/pyxel-core/src/sound.rs): WAV読込と、save用独立Channel・BlipBufferによるオフライン合成／ファイル書出し。saveではループを有効にし指定時間のサンプルを出力する。単発の完走時間・単発再生を測るものではない。
- [pcm_decoder.rs](https://github.com/kitao/pyxel/blob/v2.9.9/crates/pyxel-core/src/pcm_decoder.rs): PCMファイルの読み込み経路。ロード／丸め／サンプル形式を無視した同一性の主張に注意。

## 三層の比較を混同しない

1. API dispatch: isolated dummy audio driver、headless、対象channel gain=0、play直後stop。Pythonからnativeに命令を渡す時間の試験であり、実スピーカー、音声コールバックの処理負荷、mixerで音が完走する負荷を測っていない。最終ログの登録済みnote/PCMはそれぞれ0.178/0.179µs程度（7×1000）。note再set 0.565µs、PCM再読込10.96µs。既存ゲームは登録済みnote方式なので、頻繁なsetより速いという効果は新規改善ではない。PCMロードはディスクと変換を含み、登録済みPCMの発火時間と混同しない。
2. オフラインnative export: 単独の人工ノイズを0.12秒（2,646サンプル）WAVへ出力。native waveをそのままPCMロードするとgain経路が異なり一致しない。8倍入力は1LSB差2,627サンプル。さらに符号方向へ8入力単位を加える試験限定校正で、元exportと2,646全サンプルraw一致。入力最大絶対値9,752でint16範囲内。ただし低振幅で特定のsample rate/bit深度・native Gain・丸め・孤立channelに限る。校正の普遍性、実ゲームの異なるgain・同時音・クリップ、繰返し状態・単発・seek・pauseでのライブ出力一致は保証しない。オフラインの約48.36→39.32µsはsaveによるnative合成とWAV出力の合算。ディスクI/O・OSキャッシュ含む。実ゲームFPS・mixer時間の測定ではない。
3. Python独自整数合成: LCGノイズとパルスの人工IRを畳み込み、gain変更を最後に行い、PCM化時にクリップ。これはnative Pyxel内蔵合成の置き換え比較ではない。同一keyの基底／完成PCMを再利用する場合の処理削減の例。独立oracle `audit.py` は出力時刻ごとの整数タップ和を計算し、元の直接/基底/完成PCMを照合した。cacheキーは固定IR・サンプル形式・version条件に限る。別IR・sample rate・変更後の生成則には明示的なversion/契約変更を要する。

## 補足独立検証 / 反例
`audit.py` を実行。120種類以上の小入力を、異なるループ順・Python任意精度整数で全サンプル照合。noise seed差、gain変更、負gain、ゼロ、異なる長さ、パルスを含む。実際に保存された各WAVについてsample formatを照合し、gain補正前後の差・1LSB差・試験限定校正の完全一致を別経路で検査した。正確な件数とSHAは `audit.log`。

元試作の固定64回（1基底・1PCM）は全完成PCMが有利（約38.8→0.63ms）。gain8種類（1基底・8PCM）も全完成PCMが最速だが、基底のみ4,748 B対全PCM18,992 Bの保持量差がある。seedが全て異なる32件では準備込み約19.4〜19.6msで利益なし。短いパルス単発では約0.032msで利益なし。表中バイトは保持した配列のみ、Pythonオブジェクト/synthetic出力・Pyxel native記憶容量・一時構築・ピークRSSではない。全完成PCMの準備は予定するkeyを先に知っているため、動的入力のcache miss/eviction/実行時登録負荷は別検査。Pythonの丸め規約をnative mixerの丸めと同一視してはならない。

推奨：現行ゲームSEは変更せず。今後の独自波動・反響効果など生成が重い音響処理の候補に限定し、制作時の事前生成と登録済みPCM利用をまず検討。実プレイで本当にボトルネックになれば、同ゲイン・同入力・同チャンネル・同再生寿命を保つnative audio callback実測、音欠けやquality、FPSを別途確認する。
