# 告知文案（非公開・投稿前）
公開URLが確認でき、公開範囲とライセンスを本人が決定した後に使用する。X投稿・第三者連絡は未実施。自然に伝わるようタグは少数。

## 日本語（本投稿）
波共有幾何（WSG）の研究試作を公開しました。既存の波動理論を土台に、応答共有と因果支持の合成による計算効率化を検討しています。専門分野の研究を参照し、Rust・Leanで独立した検証を行いました。研究や開発の参考になれば幸いです。

［公開URL］
#数値解析 #Rust #防災研究

## 返信に添える比較（任意）
人工線形水波モデルの固定観測4点・16波源・32照会の比較では、準備込み21.99→1.56 ms（Apple M4 Pro、同じ離散モデル）。独立直接計算に対する全検証条件最大絶対誤差4.83×10⁻¹⁸ m。全場出力では直接法が有利な条件も確認しました。実災害の予測精度は未検証です。

## English (separate post/thread)
I have published a research prototype, Wave-Sharing Geometry (WSG), building on prior wave theory. It combines response equivalence with causal support restriction and includes Rust experiments and Lean verification. I hope it may be useful as a research and development reference.

[PUBLIC URL]
#NumericalAnalysis #Rust #WavePropagation

English follow-up:
On a synthetic linear water-wave model (16 sources, 4 receivers, 32 queries), the measured preparation + query time was 21.99→1.56 ms. This is a comparison within the same discrete model, not validation on real hazard data. Dense/full-field cases may favor direct simulation.
