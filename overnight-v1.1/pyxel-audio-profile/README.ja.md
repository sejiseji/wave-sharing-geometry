# Pyxel固定効果音・応答再利用（非公開応用プロファイル）

既存ゲームの登録・音源処理位置を確認し、別の固定効果音（自作の非楽曲短ノイズ/パルス）だけを比較した。BGM・メロディ生成、再構築、抽出、外部音源取得はしていない。v1.0・DriftWithMeは変更していない。既知DSP/キャッシュの応用であり、新発明や一般Pyxel性能向上を主張しない。

## 現行ゲーム・公式実装（読み取り）
- [DriftWithMe公開リポジトリ](https://github.com/sejiseji/DriftWithMe) のREADMEはPyxel 2.9.9。 [AudioEngine](https://github.com/sejiseji/DriftWithMe/blob/main/src/drift_with_me/audio.py) はsetupで固定SE・会話声色・UI等の音設定を一度だけ登録。実行中はイベントID重複、優先度、ミュート・lifecycle、他音による遮断、busy、会話cooldownをPythonで判断し既存スロットへplay、gainを変更。遅延queueによる後追い再生はない。**通常SEはPythonでイベント毎に波形を生成していない。** BGM制御の内部素材・演奏内容は今回調べておらず、BGM個別の負荷/生成頻度は未確認。
- [Pyxel v2.9.9 audio.rs](https://github.com/kitao/pyxel/blob/v2.9.9/crates/pyxel-core/src/audio.rs) のAudioStreamRendererはRustサンプル生成処理とBlipBuf、[channel.rs](https://github.com/kitao/pyxel/blob/v2.9.9/crates/pyxel-core/src/channel.rs) のprocess/Voiceは音源進行、mix_pcmは既存PCMから固定小数点gain・加算・int16クリップを行うRustミキサー。gain_fixed=0時にPCMサンプル積和を省く。したがって音源の合成そのものは既にPython外。固定PCMでも混合等は残る。
- [公式Pyxel利用ガイド](https://github.com/kitao/pyxel/blob/v2.9.9/docs/user-guide.md)、[PCM再生例](https://github.com/kitao/pyxel/blob/v2.9.9/python/pyxel/examples/18_audio_playback.py)。手元の本体2.9.9型定義でもSound.set、Sound.pcm（WAV/OGG）、Sound.save、playを確認。実ゲーム音楽・効果音データを取得/再生したわけではない。

## 独自効果音試験
人工22050Hz、16bit mono。固定seedのノイズ、短いパルス、線形減衰包絡、固定7tap疎人工IR。整数の一次応答を計算しQ8 gainを掛けて最終的に一回丸め/クリップ。比較は全応答をイベントごと生成／IR込み固定base応答だけ事前計算しgainを実行時適用／最終PCMを完全一致keyごと保持。gain、seed、長さ、versionで契約固定。固定seedの変更・利得変更・version失効・非線形クリップ順序の反例を確認。
全出力バイト完全一致。2独立run、5反復交替の中央値、準備費込み。run2:

| 条件 | 都度生成ms | base共有ms | 完全PCM共有ms | base/PCM保持（論理B） |
|---|---:|---:|---:|---:|
|同一効果64、各1187samples|38.792|6.548|0.629|4,748 /2,374|
|base1、gain8種、64回|38.815|6.483|1.282|4,748 /18,992|
|全seed別32回|19.401|19.378|19.582|151,936 /75,968|
|短パルス単発227samples|0.0321|0.0325|0.0330|908 /454|

共有効果が大きいのは何度も同じ重い合成をPythonで実際に行う場合。完全PCMは速いがgain組合せ数で保持が増える。base共有なら保持を抑え柔軟なgainも選べる。短音・種が全て違う場合は準備費の利益なし。メタデータ/Pythonオブジェクト/RSS・ファイルロード・音声デバイス負荷は別。完全PCM共有は同じbyte bufferの参照で、毎回コピー/デコードなら別計上。

## 実Pyxel2.9.9 API指示の比較
Macの既存Pyxel2.9.9本体、16×16 headless、プロセスにSDL_AUDIODRIVER=dummy、試験チャネルgain=0、システム音量・設定変更なし。非楽曲の単一短ノイズの同じSound.set＋play＋stop対あらかじめ登録してplay＋stop。PCM側は自作ノイズWAVを同じファイルから毎回pcmでロード対事前ロード済み。即時play_posを確認。各1000回×7反復交替、Mac API指示だけの中央値。run3:

|操作|µs/回|
|---|---:|
|set+play+stop|0.565|
|既登録ノイズplay+stop|0.178|
|PCM load+play+stop|10.957|
|既ロードPCM play+stop|0.179|

毎回PCMロードは不利。既登録synth指示と既ロードPCM指示はほぼ同じ。既存DriftWithMeのSEは既登録方式のため、これを理由に大幅改善とは言えない。headless・gain0・連続API呼出しなので各音の最後までのリアルタイム合成や描画フレームは測っていない。

### 出力同一性の負例
Pyxelの単一ノイズをSound.saveで0.12秒=2646samples書出し、これをPCM読み込み再出力すると二重gainで不一致。入力8倍でも1LSB差（2627/2646値）。今回の小振幅ノイズに限り、入力を8×sample+8×sign(sample)としてi16範囲を検査する試験校正で全サンプル一致（SHA256 0ae68af1218254a9b979f67e2f3cd6a17beff347722e371da25620d3f8242efa）。**固定条件のオフラインexportの証拠のみ**。任意音・channel gain・複数音・時変音源・実再生への一般校正は未検証。
一致条件だけでnative Sound.saveと校正PCM Sound.saveを双方20回×5反復交替。run3 native48.36µs、PCM39.32µs（ディスク書き込み込）。実mixer callbackやゲームフレーム測定でなく、性能差も限定的。

## 現実的な改善
現行の固定SE登録方式を維持。全編音あり/なしの同一フレーム計測と、AudioEngineのplay_events/update_music等のPython側時間・ネイティブcallback時間を分け、実ボトルネックを先に確認する。多数の重い独自エフェクト、畳み込み残響、反復環境音を後からPythonで追加するなら、固定PCM・包絡・IR応答の再利用候補。既存の音色・gain・priority・cooldown・停止/ループ・再開・音声ポリシーと丸め順序を保持する。native全4ch、実ゲーム、iPhone/WASM実機は未計測。FPSや省電力の改善は主張しない。

再現: python3 synthesis.py; PYTHONPATH=<Pyxel2.9.9の既存許可環境> python3 engine.py。実素材は非楽曲の人工ノイズ/パルスのみ。既存ゲーム/音源/設定変更なし。resultsに証拠、非公開。
