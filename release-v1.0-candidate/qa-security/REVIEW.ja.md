# Rust APIの安全境界・独立査読記録（非公開、初版確認）

## 初版検査
独立crateの6本が debug でPASS（0.00秒、外部crateなし）。再現: Rust 1.86以上の PATH、当ディレクトリで `cargo test --offline -- --nocapture`。保存ログ debug.log。

- 不正グラフ（頂点0、usize::MAX、自己辺、逆順重複辺、0/負/非有限重み、非有限/負β、CFL境界・巨大係数）を拒否。最小正のsubnormalをゼロ辺とみなさず、因果支持のZero契約に反映。
- 微小1ULPの辺重み差を消す不正鏡映、不正置換（長さ、範囲、一意性）を全戦略で拒否。129位の生成群を上限で拒否、重複identityの群位数1。
- 同一Arcのcloneは受理、新規作成した同値モデルは失効として拒否。Zeroを含む全戦略で範囲外イベント・NaN/Infを拒否し、正常な問合せは失敗後も有効。
- usize::MAX、出力上限超過、ペア上限超過、H=0、期待問い合わせ0を拒否。出力上限ちょうどのprepare（結果出力を実際に割り当てていない）も確認。usize::MAXの期待問い合わせ数は飽和算術で安全。
- 論理予算B−1を拒否、B/B+1を受理。保持容量が論理容量より大きいことおよびDirectの論理容量0が保持容量0ではないことを確認。query workspace式とcache simulation workspace式を手計算照合。
- 旧v0.5と同様に極端finiteの受理差が残る。2頂点 w=0.125、H=3、源0・観測1、gain=f64::MAXのとき Direct は NonFiniteResponse、Dense/Support/Quotient/Composed/Auto選択Support は [0, 2.2471164185778946e307, 8.426686569667105e307] を返す。正常gain=1 の結果は全方式 [0,0.125,0.46875]。f64の方式間普遍的同等性・受理条件の一致は主張不可。二つの最大gainが同一源・観測に重なると全方式でNonFiniteResponse、証明済みZeroは観測ゼロを返す。不正事件拒否はZeroでも実施。

## コード読査
unsafe禁止、Model/Prepared内部フィールド非公開、参照先のArc内部グラフ変更なし。並べ替え済みの無向正辺、厳密ビット値保存の全辺照合、置換全単射、生成群の有限閉包なので重み付きグラフ同型の証明条件に整合。正値のCFL評価を next_up で外側へ丸めている。キャッシュには監視点の有限値のみ保存され、クエリにも観測非有限値を返さない契約が適用されている。これは非観測内部状態の有限性保証とは異なる。

初版の資源課題は入力個別のサイズ上限だけでは積の計算量が極大となる点。MAX_EVENTS×MAX_OUTPUT_SAMPLESは約1.68e13回のcache再構成、source membership比較は最大約6.55e10比較、代表ごとのBFS、群閉包、軌道正規化などにも独立した負荷がある。計算量の上限チェック追加を実装担当へ提案済み。後続改訂で再試験予定。入力上限によりOSメモリ不足やプロセス停止からの完全復旧を保証するものではない。信頼済みローカル研究入力用、無信頼のサービス入力にはそのまま使用不可。論理容量は保持データと対応索引のバイト和で、総RAM・ピークではない。

## 組合せ負荷制限追加後の中間再試験
debug-cap.log: 7/7 PASS、0.04秒。solver work、support BFS、軌道訪問数、query termsの上限が追加され、源索引が二分探索となった。巨大計算の実行ではなく割当前の拒否を確認した（直接法1e9単位超・Dense1e9単位超、Zeroは演算なし、Support 64M超、Quotient 32M超、Cache query 100M項超）。同じ100,001イベントで全てを最終時刻に遅延したときは、100,001項として受理される。

追加読査：キャッシュ構築中に各時刻で省略行も走査する費用が初回cap式に含まれなかった。live源数×V×H≤solver work/2の範囲だが、cap内訳を完全にするため修正依頼。Auto推定の「全宣言源1 impulse」に対してcache query capを別途満たす必要がある点も提案した。source lookupは共通保持量に含め、キャッシュ論理容量に含めない明文化が必要。OSメモリ/RSSと実際のCPU時間上限は依然保証しない。

## 最終凍結ソースの再試験
src/lib.rs SHA-256: 366b58c978789fbd77ece816c924aa2b38c085ecba7f8f21c7402e6fccdc6f8e（試験前後一致）。
- Debug 8/8 PASS、0.07秒（debug-final.log）。
- Release 8/8 PASS、0.02秒（release-final.log）。
- live groupの全row×Hを計上し、solver + row_visits + stored samples をcap比較するよう修正済み。n=1000、s=r=400、H=1100、空辺のSupportは solver880M・row visits176M・samples0.44M、計1e9超として拒否。巨大演算を実施していない。
- Auto推定条件（宣言源毎1 zero-delay impulse）でS×R×H=160Mとなる契約をDirectへ逃がす修正を確認。明示戦略は実際の問い合わせ項数が上限以内の場合に別途利用可能。
- 最終コードは source_lookup 二分探索、生成群のhash候補→全要素比較、Dense/Quotientの不要BFS除去を含む。publish=falseも設定済み。

判定: Rust API入力/契約・資源境界について、設定済み制約の範囲内で独立試験に合格。f64極端有限値による成功/拒否差、計算量単位上限と実時間の差、論理容量と実RAM/ピークの差、未観測内部状態やOSメモリ確保後の完全性非保証、信頼できるローカル研究入力専用の制約を説明に残すこと。未実施の実RAM上限保証や無信頼入力サービスの安全性、任意の有限入力の方式間同値性を認定しない。外部送信なし。
