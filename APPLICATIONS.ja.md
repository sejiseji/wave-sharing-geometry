# 発案者の視点：応用研究の方向
Sageの発想「波の挙動を共有の結果として捉え直す」「人のためになることをする」「特に災害関連研究を押さえる」を、先行研究を尊重した具体的な研究仮説へ整理する。以下は著者側の候補であり、発見・実証済み・提携済みの主張ではない。

|優先|分野|比較したい内容|主な既存手法・原典|実証に必要な条件|
|---|---|---|---|---|
|1|地震波・固定観測局|多数の震源条件や逆問題の反復計算と記録量。同じ離散モデルの応答を保持する方式の比較|[Instaseis](https://doi.org/10.5194/se-6-701-2015)、[Pyrocko GF](https://doi.org/10.5194/se-10-1921-2019)、[OpenSWPC](https://doi.org/10.1186/s40623-017-0687-2)|3D弾性・粘弾性ベクトル波、密度・質量内積、励起と読出しの対応、境界・吸収、公開観測データ|
|1|沖合津波・水波|固定観測点に対する線形伝播の反復事前計算、保存量、観測再構成。同精度・同モデル比較|[NOAA伝播DB](https://nctr.pmel.noaa.gov/propagation-database.html)、[Tang et al. 2009 methods](https://www.pmel.noaa.gov/pubs/outstand/tang3332/methods.shtml)、[Shimozono 2021](https://doi.org/10.5194/nhess-21-2093-2021)|線形浅水/線形分散近似が妥当な条件、実地形、境界、保存則・実測。近岸浸水・砕波・非線形摩擦・移動海岸線は別モデル|
|2|音響・建築音響・VR|固定室内での少数観測点、反響・障壁、厳密ゼロ前置除去と同値共有の比較|[Raghuvanshi 2010](https://doi.org/10.1145/1778765.1778805)、[2014 wave field coding](https://www.microsoft.com/en-us/research/publication/parametric-wave-field-coding-precomputed-sound-propagation/)、[RLF 2026 preprint](https://arxiv.org/abs/2602.06937)|3D、吸音、指向性、周波数範囲、実測、HRTF、動的遮蔽・位置補間。相反性・前計算自体は既存|
|3|光学・顕微鏡・固定光学系|複素振幅の時間応答再利用、回折、疎受信モードの比較。生物顕微鏡などの平和的利用|[pyGDM](https://arxiv.org/abs/1802.04071)、[Popoff 2010](https://arxiv.org/abs/0910.5436)、[蛍光伝達行列 2020](https://arxiv.org/abs/2003.04255)|Maxwellベクトル場、偏光、境界、分散履歴、励起・受信モード対応。周波数領域の定常応答は時間先頭ゼロ除去を直ちに適用不可。強度ではなく複素振幅で線形合成|

## 実装から還元した有限ゲーム応用（2027-01-02）

[WSG-APP-FP-001：有限パターン・基底・活動状態の共有](applications/finite-pattern-sharing/README.ja.md)。著者環境の非公開ゲームで、同じ観測を保持した計算の局所的省略、有限位相選択、近似の閾値反例を測定した。雨波場は通常の単一場と同じ線形合成で、個別滴や音を消去する根拠ではない。移動窓の重複だけでは全域同値にならないことも[別の契約・反例](reproduction/moving-window-contract/README.ja.md)に整理した。これは上の災害・実物理の研究仮説を実証するものではない。

## 災害関連の具体的な研究計画の入口
1. 実用の既存手法では、相反性や応答データベースが既に使われている。WSGはこれらを置き換えるのではなく、既存ソルバーと同一の計算契約で削減可能な保存・計算を定量化する。
2. 先行の公開データ・解析解に対する小規模な格子収束、保存則、到達支持・相反条件を検査する。物理モデルごとに別途、専門家によるレビューを行う。
3. 同じ観測地点で異なる波源条件を反復し、基準ソルバーを固定した誤差・計算時間・論理容量・実RAM・準備時間を測定する。WSGが不利な条件も公表する。
4. 津波は沖合の線形応答再利用と近岸非線形浸水を分ける。地震波は弾性・粘弾性、質量と境界条件、P/S波や計器方向を考慮する。実災害の警報・予測・避難判断は本研究試作の適用外。

Androsov et al. (2024) [Nonlinear processes in tsunami simulations](https://doi.org/10.5194/nhess-24-1635-2024) は非線形項の有無を比較した原典。近岸・移動境界等を線形モデルで無条件に扱わない理由になる。

## 日本の国際防災研究協力と今後の翻訳
日英を正本（同一の数式・成立条件・制約）。将来の紹介用翻訳は、直接関連する共同研究を根拠とした候補として次を記録する。これら機関がWSGと提携・承認しているとの主張ではない。
- インドネシア語：[地震速報・対応システム](https://www.jst.go.jp/global/kadai/r0609_indonesia.html)、[沿岸防災](https://www.jst.go.jp/global/kadai/r0310_indonesia.html)。
- スペイン語：チリ、ペルー、コロンビア、メキシコ、エルサルバドル [SATREPS中南米](https://www.jst.go.jp/global/kadai/by-country/latin_america/index.html)。
- トルコ語：[マルテスト](https://www.jst.go.jp/global/kadai/r0409_turkey.html)。
- ネパール語：[ヒマラヤ巨大地震](https://www.jst.go.jp/global/kadai/h2711_nepal.html)。
- フィリピノ語：[地震火山監視](https://www.jst.go.jp/global/kadai/h2113_pilipinas.html)（英語も利用可能）。
- 英語：国際研究の共通語。トンガ・フィジー・バヌアツ [広域火山災害リスク軽減](https://www.jst.go.jp/global/kadai/r0509_tonga.html) を含む。

現時点は日英正本を優先。他言語は希望に応じて翻訳し、各言語の数式・測定値・未検証の条件を等価に保つ。原典本文は私的調査フォルダに保存し、公開資料には書誌情報とリンクのみ含める。
