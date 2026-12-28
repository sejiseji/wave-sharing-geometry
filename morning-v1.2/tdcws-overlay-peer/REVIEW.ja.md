# TDCWS Overlay 独立査読

2026-12-29 JST。開発元のソースは読み取りのみ。別スナップショットのlib SHA b4527223ce675d36351753c933bb6b1d405a4ee224b1b558a2e35245eaa9b9a0 は最終確認本体と一致。既存v1.0・開発本体を変更せず、公開なし。

## 結論
内部整数時変スケジュールの厳密値更新という限定範囲で合格。独立密再帰（生の行列を毎時刻構築、i128 checked、記憶項16、疎scatter/overlayなし）との一致を確認。物理的・一般性能・Rustの形式検証ではない。

- 独立の30 seed・7世代、明示materialize後、毎版の全源/launch/受信/観測時刻、旧親、observeを561,312成分照合。dirty→次世代で未編集→保持、同index上書き・0でマスク→非零復帰、枝分岐、no-op新revision、旧親の全値保存、depth=3で拒否→materialize→更新を検査。stats.actual changedを密oracleの差分件数と一致、累積patch数・非零数・値payloadと容量の整合。debug/release3/3。作者の7/7も確認。
- 明示反例：3セル、各時刻のQ=swap12,swap23は対称直交だが時系列積は相反ではない。Qnum=4Q、0→2時刻2の分子16/16=1、逆2→0は0。逆順の同一作用素集合では逆結果。update→materialize→元に復帰→materialize後も、全発生時刻d=0,1,2、全観測の密再帰照合合格。静的BRRの端点交換を時変へ持ち込まない。
- ProvenanceはArc::ptr_eq: 同内容でも別Arcは拒否、expected_oldを同時刻でも取り違えると拒否。深さ4/shape違いも拒否。immutable parent、不変基底、最新patchの二分探索（絶対index昇順）。Some(0)は値、Noneだけ旧値継承。候補集合での偶然一致は非零patch不要だが、統計の再利用数は候補外の保証済み値。候補のmemory dependencyの2時刻伝播が保たれる。
- 独立Lean4.19 lean/OverlayLookup.lean：抽象key→value mapに対して差分patchの正確な適用、Some上書き/None継承、Valid chainの帰納、空chainへmaterializeした結果の意味保存、base→finalのcoalesced patch一致を証明。sorryAxなし。関数同値ではpropext/Quot.sound標準公理。Rustの二分探索/配列/Arc/peakの形式証明ではない。

## 計時とメモリの独立照合

最終2 CSV（各6 workload、中央値7反復）を比較、時間列以外全一致。結果表の数値はREADMEと一致。準備済み更新＋queryのlate 64は29.417µs vs clone76.834/直接観測91.834（run2）。large4096は543.708 vs fresh182.125、少数4観測14.833 vs direct2.333。全12測定行でcold freshがcold overlayより速い。準備済みrepeat16もdense索引に勝たず。depth0→3で4096照会27.125→91.666µs（別run30.542→87.500）、rebase約53µs。フルキャッシュ構築・差分更新・直接観測は同じ要求列、すべて厳密に照合、実時間アプリや普遍速度の主張なし。

基底2,270,208B。旧新のclone値共存4,540,416B。late63 patch×32B=2016B追加、base+payload 2,272,224B、capacity 2,273,792B。overlay depth3は累計1241 patch、capacity76,288B。祖先同index重複を含むがbaseは1コピーで集計。枝の全体メモリは各pathの集計値を加えると共有ベースを重複計数する。逆に旧外部参照が残る明示compaction中は追加のbaseが実在するため、depth3ケースでは数値payloadだけで少なくとも2×2,270,208+1241×32=4,580,128B、patch capacity基準4,616,704Bの同時保持（他構造/一時配列除く）。compaction peakの実測は未確認。

別instrumented System allocatorバイナリのupdate high-water（要求サイズlive、realloc内一時coexist/RSS/allocator内部/stackは含まない）：late clone増2,273,928 B vs overlay23,944 B（約95倍）、large clone2,472,008 vs overlay1,023,048。旧外部参照drop後、overlayは祖先を保持しているためlate4,568,212 B、clone4,563,932 B。従ってピーク抑制と長期最終保持量は別。全履歴eviction・枝全体budget・並行commit・allocator失敗復旧なし。READMEはこの限定を記述。ベンチ全体で同時保持する複数方式の参照はlogicalの旧新pair値集計とは別で、計装値は分離プロセスなので混同しない。

最終本体lib/bench/memory/testのSHAは親へ報告。独立再現はこのdirで cargo test --offline --locked --test adversarial、cargo test --release --offline --locked --test adversarial。Lean実行ログ results/lean.log、独立試験ハッシュ results/snapshot.sha256。
