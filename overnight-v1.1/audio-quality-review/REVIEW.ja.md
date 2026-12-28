# 安価な再生機器の音質改善と WSG の接続（限定研究レビュー）

調査日 2026-12-29 JST。研究のみ。実機聴取・音圧・歪率・好みの新規測定なし。価格同等性を示す試験ではない。v1.0 は無変更。原典・実測データは sources/ 内の私的保存のみ。

## 一次資料6件からの判定

| 研究 | 実証・範囲 | 本研究への接続 |
|---|---|---|
| Olive, Welti, Khonsaripour (2018), [AES 19436](https://aes.org/publications/elibrary-page/?id=19436) | 31機種のオン/オーバーイヤーを130人が仮想ヘッドフォン法で比較。共通再生機を個々の振幅・最小位相応答にEQし、応答目標からの偏差で嗜好をモデル化。公式抄録のみ確認。 | 測定周波数応答に基づく補正は根拠あり。仮想法なので個々の実機の歪、装着、漏れ、ノイズ、耐入力まで同等にした試験ではない。万人に同じターゲットも保証しない。 |
| Kirkeby & Nelson (1999), [AES 12098](https://aes.org/publications/elibrary/elibrary-page/?id=12098) | 単一/多チャネル逆フィルタに周波数依存正則化を導入、逆応答の過大増幅を抑制。公式抄録のみ確認。 | H(f) に対し G(f)=T(f)H*(f)/(|H(f)|²+λ(f)) は代表的な正則化解（独立数式導出）。遅延、有限 FIR 化・因果性、最大ゲイン制限、補正帯域を別途制約。 |
| [An Adaptive Multiple Position Room Response Equalizer (EUSIPCO 2011)](https://eurasip.org/Proceedings/Eusipco/Eusipco2011/papers/1569424631.pdf) | §1–3 複数マイク位置に対する共通傾向抽出と適応型EQ。単一点の補正域は小さく、非最小位相補正はプリエコーを生じ得る。 | 部屋・位置・向き・温度・障害物変化で固定IRは失効。複数位置の頑健性を評価し、鋭いディップの完全反転を追わない。WSGは固定IR候補の計算共有に限る。 |
| Wenzel et al. (1993), [JASA DOI](https://doi.org/10.1121/1.407089), [NASA 原文](https://human-factors.arc.nasa.gov/publications/wenzel_1993_Localization_Head_Related.pdf) | 16参加者。非個人化HRTFでも混同を解いた後は12人が自由音場に迫る定位精度。ただし前後・上下取り違えが増えた。原文PDF web確認。 | バイノーラルは両耳の複素応答と耳介・頭部の個人差を考慮。片耳のEQ又は左右対称性だけで定位改善保証不可。頭部運動時のDIR/IR切替は別課題。 |
| Moliner, Rämö, Välimäki (2020), [DAFx](https://dafx2020.mdw.ac.at/proceedings/papers/DAFx2020_paper_40.pdf), [Aalto原文](https://aaltodoc.aalto.fi/bitstreams/0caec5f4-6b01-46f2-aa21-bdcda9088ac7/download) | §1・実験・結論。欠落基音の知覚を上位倍音で促す。音色の変化、相互変調、位相ボコーダの時間にじみを抑えるため過渡・定常音・雑音を区別。既存手法との主観比較。 | 小型スピーカーの低音感は補える可能性があるが、欠落した物理的基音・振動は戻らない。信号依存かつ非線形な倍音生成は固定線形WSGの対象外。 |
| Klippel (2005/著者公開稿), [AES 13346](https://aes.org/publications/elibrary-page/?id=13346), [著者PDF](https://www.klippel.de/fileadmin/_migrated/content_uploads/Loudspeaker_Nonlinearities%E2%80%93Causes_Parameters_Symptoms_01.pdf) | §1・後続の実測例。低振幅と大振幅で異なる挙動、高調波・相互変調。 | 周波数応答だけで最大音量時の歪を予測できない。振幅・温度・機械的ストローク・アンプ電力を物理限界として分離する。 |

## 高音質化の優先順位と WSG の担当境界

1. イヤーパッド/装着/密閉、スピーカー位置・室内反射の見直し。低域漏れや深いノッチをEQだけで回復させない。
2. 実測IR/HpTFの複数回平均、補正目標と帯域を固定、正則化されたゲイン。狭帯域ピークを過度に補正しない。例えばデジタル +6dB は振幅約2倍、+12dB は約4倍。入力余裕の確保やプリゲイン低下が必要であり、音圧・機器許容値の安全確認を別に行う。単一ヘッドフォンには通常のIIR/短FIRが最初の比較対象で、WSGの適用を無理に求めない。
3. バイノーラル・多点室内最適化は固定配置ごとに線形IRを保存・共有できる。左右・配置対称の厳密検証が取れた場合のみ代表応答を共有する。近似は未知位置・装着・周波数帯ごとの誤差上限を実測で確認する。実測応答にグラフ局所支持や相反が自動で成り立つわけではない。
4. Virtual bassやコンプレッサ、非線形補正器は独立DSPとして扱う。固定線形応答重ね合わせの証明を適用しない。

DSP既存方式との公平な比較では、同一目標・音量整合・最大ゲイン・フィルタ長・遅延・計算予算・未補正対照を固定。振幅誤差は帯域別/装着別/左右別に、THD+N・IMD・クリップ・聴取評価は別に調べる。速度/メモリの改善と聴感品質の改善を別々に主張する。装着や機種の測定IRだけから安全音量・故障リスク・主観音質を認定しない。

## 次の小規模実測入口

[FABIAN HRTF database](https://doi.org/10.14279/depositonce-5718.5)。Brinkmann, Lindau, Weinzierl, Geissler, van de Par, Müller-Trapet, Opdam, Vorländer。CC BY 4.0。Sennheiser HD650の再装着12回・両耳・44,100 Hz の測定HpIR。pyfar公式教材 [Measurement-based equalization filter](https://pyfar-oer.readthedocs.io/en/latest/oer/courses/Experimental_Methods_ASSA2026/eq_filter/eq_filter.html) が同一データで平均/平滑/帯域制約/正則化/位相比較を説明。

- [公式データ実体（SOFA）](https://media.githubusercontent.com/media/pyfar/files/main/pyfar.signals.files/headphone_impulse_responses.sofa)、[個別ライセンス](https://raw.githubusercontent.com/pyfar/files/main/pyfar.signals.files/headphone_impulse_responses_license.txt)。727773 bytes、SHA256 e46dacf9e39b8fa36f963630b8ef5e1cfaeac804f1ab3f0b0eaa8342e5379434、Git LFS pointer とサイズ・ハッシュ一致。HDF5コンテナ識別確認、内部数値は未読（h5pyなし）。音楽データは取得していない。
- 次段階：装着12回を固定8/4に分け、学習8から1回/平均/平滑正則化の補正フィルタを作成し、保持4で補正前後帯域別誤差、ゲイン上限、因果FIR遅延を評価する。両耳同一補正の負例も検査。HD650しかないので価格や安価機種への一般化は不可。高級機に似せるなら別の許可済み実測候補とターゲットの測定方法・校正を一致させる必要。
- PHOnAは公開11/2015版1.3GBなので取得せず。HRTFの装着遮蔽データはヘッドフォンそのものの伝達応答と異なるので代用しない。

## 取得状態・停止理由

短時間のGear1相当の探索。検索語：headphone measured response preference、room regularized inversion/multiple position、nonindividual HRTF、virtual bass、loudspeaker nonlinearities。媒体 AES/JASA、NASA、EURASIP、DAFx、Aalto、著者サイト。6原典をWebで確認。PDF3件ローカル確認（Klippel、EUSIPCO、Aalto）。AES本文2件は有料のため公式抄録止まり。NASAの原文はWeb読取成功・ローカル直接取得失敗。DAFx直接取得はHTMLを返したため不採用。データ固有ライセンスおよびSOFAサイズ/ハッシュのみ検証。専門レビューの全網羅・最新優位性の評価なし。追加の実装や実機再生は未実施。

追記：既存の /opt/homebrew/bin・/usr/local/bin の h5dump/ncdump、Homebrew opt、研究/Applications/tmp 下の h5py/libhdf5、既存仮想環境候補・uv cache・システムPythonを調べたが利用可能なHDF5解析器なし。追加インストールは禁止条件のため8/4試験は未実施。取得済み資料の実体・ライセンス・同一性だけが検証済み。

## 後続の実測検査
追加導入なしのCloud既存HDF5 C APIで読取に成功。[8学習・4評価](fabian-hpir/REVIEW.ja.md)は100–8000Hzの平均振幅誤差3.3265→1.0509dB。[独立査読](fabian-hpir-peer/REVIEW.ja.md)で生測定の別計算、held-out混入排除および全495分割を検査。左右共有で低域の3測定悪化、平滑化が無平滑に敗れる例も保存。HD650の装着変動の検査であり、安価な機種・聴感・因果FIR・実出力音圧は未検証。外部原データ非同梱。

別機種[Superlux HD681 EVO保持評価](fabian-superlux/REVIEW.ja.md)と[独立査読](fabian-superlux-peer/REVIEW.ja.md)：自己専用補正2.83→1.56dB、HD650の流用3.64dB（全8悪化）。逆方向の改善も自己専用より劣る。メーカー間の絶対感度/価格/聴感の優劣ではない。各機種の別基準と元SOFA内旧ライセンスを区別し、原データ非同梱。
