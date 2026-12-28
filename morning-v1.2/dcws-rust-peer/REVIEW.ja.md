# DCWS/CCR 独立敵対査読（暫定スナップショット）

2026-12-29 JST。開発中の dcws-rust-v0.1 本体を変更せず別ディレクトリへ複写。外部送信・公開なし。

## 独立検証

独自密更新式（checked整数）とFloyd-Warshall距離を基準とし、DCWSの3モードの支持・差分cutoff・上界・強制応答、同強度のSupportDirectとExactCacheについて照合。lib/differenceのスナップショットは results/independent-test.sha256 に記録。debug3/3合格、72,613係数/応答比較（他の極端入力試験含まず）。

- 対角変更、辺削除でAが分断、小さい厳密非零長辺1/32、符号変更、Bが分断された状態でAに長辺追加、並列経路の符号相殺、26の固定seed対称符号付き行列。
- 4つの予算0,1,32,MAX_BUDGET、負利得・遅延・最大gainとn1端点A=2/B=-2の64イベント、重複/不正点、h境界、i128::MIN、不正予算。
- A/B独立距離から cutoff=min_{E_ij≠0} dist_B(s,j)+1+dist_A(i,r) を算出。有限距離の年齢切替、不連結の∞、対角Eも含む（支持距離には自己辺不要、差分辺は必要）。
- Aの真の支持未到達ならBが非零でも真値0。差分の潜在到達は非零を意味しない（並列相殺の観測時刻に厳密0だがcutoffは証明不能→fallback）。
- Coneの残差をA suffixの支持で絞る方向は正しい。反転方向は固定対称A/Bの差分応答相反性で安全、非対称／時変には転用不可。Cone ≤ BRRを全宣言点/時刻で検査。
- cached modelはQ借用の不変状態に固定されqueryに別モデルを渡せない。ハッシュ照合の実装ではない。新モデルには別Planが必要。
- ExactCacheの反射対称性・不正回転/重複置換の拒否、支持suffix、相反、モデル差が結果に出ることを独立検査。単一任意置換のmin正規化は全生成群の完備orbitではなく、保守的部分共有。最適解主張不可。
- SupportDirectは全到達不能で解を行わず0を返すため、ECWS以前の素朴directだけでは不十分。最終ベンチではこの基準とexactキャッシュも含めること。

## 計測の合格要件

1. 同一厳密整数モデル、同じイベント・観測点・時刻・出力数。準備/BFS/対称性検査/差分構築/証明・fallbackの全費用、かつdrop境界を一致。1回/反復、5交替以上、負例も保存。出力量・非ゼロ真値数・実fallback数・全直接計算が省けた照会数。
2. 近源遠点の全零例だけで優位を主張しない。実際の非零応答例、変更前の非零経路/変更後の影響、全場出力、近欠陥、同一モデル、予算切替、混在、再生成すべきモデル変更を分ける。
3. 強い対照は同じ整数算術の支持対応direct、ExactCache（支持suffix・相反・検査済み対称性）。公開v1.0 CQWSはf64実装で対象演算/データ幅が異なるため別指標とし、厳密同じ整数の比較と混同しない。CQWS Autoは全零早期判定、単発や全点側は直接選択。
4. 24照会が同一6イベントの繰返しであればそのまま表示。総出力確認回数を独立ケースと誤称しない。メモリはpayload論理量とモデル・一時配列・RSSを区別。
5. 実測物理・浮動誤差・時変条件・通常の実運用高速化ではない。

最終ベンチと最終ソース凍結は未確認。後続更新時に差分・CSV・SHA照合予定。

追記：疎行マージ/refactor版の2ファイルを独立コピーしてdebug/release4/4合格。旧スナップショットは results/pre-sparse-refactor/ に保管。mode別cold/warmの全証明値、fallback数、出力を同じにすること、B同一instance・Hのみ再利用可能（同内容clone、別B、H違いを拒否）を追加。Aを変更した場合はそのAに対して別DPlanを作り、旧証明書を持ち越さない。SupportDirectのlast tick zero-aware高速経路も独立oracleと照合。最新確認src SHA lib51ee7b21bac3e30ec0491a53c898d0cec576b39d226e930eb58ef6599d8fb0f1, difference ae62ffc9eb79eb2218d8a446ad2c99fab5f5b09800d7d58a9b3f6ac572b370bb。

### 最終 static ベンチ独立照合（07:40 JST）

本体results/source.sha256の5件全一致。検査済みlib/differenceのhashは最終凍結と同一。最終debug/release各12/12、独立4/4。13 workload×10 mode×3反復×2 process=780行、1,071,840返却assertion値。両プロセス390行ずつ、prep_us/query_us/warm_initial_build_us以外の全列が一致。公開core f64は121×2=242行、非時間列一致、誤差最大4.440892099e-16。厳密整数返却の予算内最大誤差0.6791531146。3反復/プロセスで、24照会のうち6種類という入力重複もCSVに明記。

各6試行のprep+query中央値（µs）、同一整数の最強既存対照 vs DCWS cold/warm:
- nonzero_24 ExactCache72.25 vs 95.9/50.9
- zero_24 SupportDirect3.71 vs 76.5/40.1（真値全ゼロの場合の強い対照）
- full_4 Direct50.46 vs 361.1/335.6
- offsite_12 ExactCache36.90 vs 37.6/20.0
- far_24 ExactCache101.00 vs 113.8/66.8

Coldは全13ケースで最強の三対照に勝たず、Warm（同一既存B kernel、初期build費を別項目）で少数条件の有利があるだけ。warm_shared_Bはretained logical_B/peakに含まれ二重加算しない。peak_estimateは概算でRSSやallocator保証ではない。support_zero欄は構造上のゼロ機会数で全モード共通（DirectやBRRの実際省略数ではない）。direct_solvesにfallback_solvesを含み二重加算しない。Public CQWSはf64・別幅・別演算で、精度/性能を整数と同じ保証に読み替えない。計測境界は共通の入力事前作成、モデル事前構築、prep+query内に各手法の準備やfallback、同等black_box借用/返値保持。Warm既存kernelは別記初期build。返却値診断は計時外。静的限定研究として合格、新規性・実物・一般高速化不成立。
