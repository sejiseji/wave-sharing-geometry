# 実厳密・誤差保証ランタイム間の復帰ブリッジ（v0.9 実証）

v0.8 Runtime と native HybridRuntime をそのまま別分岐として使う。外部から縮約座標・証明トークン・履歴・初期値の変更を受け付けない。新しい物理波モデルや完全な性能最適化ではなく、正確・近似演算の実切替を同一論理run上で成立させる検証用の外部補助クレート。

## API と真正性
- `Bridge::start(a,b,c,x0,max_source_slots)`：不変Model/Timeline、真正なx0、native直接分岐を作成。
- `compile(at,suffix,strategy)`：不変の同一TimelineでコンパイルしたObservationPlanと宣言行列をprivateなContractに保持。別Timeline・未有効時刻のContractは拒否。
- `advance(input)`：時刻、入力次元、資源上限を先に確認し、使用中の分岐が正常にコミットしてからprivateの履歴へ記録。拒否時は履歴/時刻不変。
- `observe(c)`：直接分岐は任意の適形行列、bounded分岐は現契約の行列のみ。Observation（値と成分毎の絶対誤差上限）を返す。
- `enter_bounded(initial_contract, BoundMode)`：epoch0から有効な契約が必要。private x0と実コミット入力だけから新しいRuntimeをRetention::Replayで開始し、現在時刻まで実再生。現時刻の値が旧nativeの厳密観測と一致し絶対誤差0を確認してから、旧分岐と交換する。過去の契約の演算が数値的に表現不能なら拒否。
- `replace_bounded(contract, SwitchOptions)`：実Runtime::switchを1回同期実行。近似・継承誤差・従来の厳密再生の成立判定はRuntimeのまま。許容誤差を無視した強制切替はない。
- `enter_direct()`：現在のbounded分岐を触らず、private x0と実入力から新しいHybridRuntimeで全状態を再生。現契約のnative観測が旧boundedの成分毎絶対誤差区間内か検査。成功時のみ分岐を交換。新しい全状態は再生そのものから得られ、旧近似値を厳密と再ラベルしない。差分の有理数演算もチェックされ、検査が表現不能なら保守的に拒否。
- `receipt()`：同一runの単調generation（切替のみ増加）、時刻、履歴ステップ、分岐、rank、実保持源の論理スロット。内部分岐のgenerationが新しく始まっても外部runのgenerationは巻き戻らない。Receiptは診断であり、操作に渡せる認可トークンではない。

## 何を保持するか
外側は全x0と全commit済み入力ログを元のrun用に保持。bounded側のRuntimeにもReplay保持源の複製がある。外側の実保持源X、active Runtime側の実保持源Y、合計X+Yを個別に計上して上限以下にする。直接分岐でY=0、bounded分岐でY=X。retentionは変更できない。未来の入力サイズは不変Modelの次元から導出、実履歴とactiveの保持スロットは各操作前監査。単位は定常保持源Rat slotsのみであり、plan、観測行列、縮約状態、誤差配列、動力学、Vec容量、再生作業配列等を含まない。最大RSSや実時間、メモリ節約は主張しない。

## 反証検査・結果
1. 直接で1ステップ→bounded厳密開始→ApproxRebind→advance→BoundedRebind。t=2、旧観測 -2±14、実再生で全状態[1,12]、同観測12±0。Lazy/Eagerの両方。再切替してepoch/generation/履歴の巻き戻りなし。
2. capを超える直接→boundedまたはbounded advanceは拒否。拒否入力はログに入らない。
3. 観測対象外の成分がRat範囲を超える隠れ振幅例。boundedの古い観測・保持源が存在してもnative復帰は失敗し、旧分岐を保持。源存在≠復帰成功。
4. 直接・bounded各候補の数値エラー、誤った行列・timeline、許容誤差不足でも状態不変。
5. 80初期状態、480時刻観測の独立符号付き整数漸化式を比較。240実復帰、全件一致。

## 再現
Sibling `../runtime` にv0.8 frozen runtimeクレート配置。Rust標準のみ、`cargo test --offline --locked -- --nocapture` と `cargo test --offline --locked --release -- --nocapture`。6統合テストを双方合格。詳細ログdebug.log/release.log。

有限固定線形モデルに限定し、並行性、OS資源不足・プロセス停止、履歴圧縮、非線形や未知の環境更新、動的実観測の真値との対応はこの橋の保証外。誤差契約を満たしていても任意の復帰が成功するとは限らない。現在は全履歴再生であり、軽量化研究とは独立に安全な機能実証として扱う。
