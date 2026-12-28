# TAWS prefix-stage weighted mincut 独立査読

2026-12-29 JST。開発元は読み取りのみ。独立コピー最終src/lib SHA cea522f32b75abb46e1765144784613da49df7644e68d091d2becf6916722a05。権利・公開・既存v1.0に変更なし。

## 数学と敵対テスト

各左端点(s,d)と右端点(r,t)のprefix長について、要求ageまで進む左又は右を選ぶ。前段prefix費用は正の増分であり、Planの整数proxyは各遷移の疎行列非零成分数＋3n。左stageはsink側選択、右stageはsource側選択。source→left／right→sinkの有限capが選択費。無限arcは有限合計+1（checked）のINFで、左前段→後段、右後段→前段の弧によりprefix単調性、要求left-age→right-age弧により少なくとも片側達成。全左を選ぶ有限cutが存在するので最小cutがINF弧を切らない。costを決定する選択prefixに実割当して長さが短縮された場合、全stage正費用なので最適cutの最小性に反する。従って実割当work_upperとcutの等式はこのmodel内で妥当。

初期Edmonds-Karpと最終iterative Dinicの独立debug/release3/3両方PASS。最終DinicはBFS level graphと非再帰blocking flow、正残量・level+1を維持しdead-endを除く。reverse容量と合計flowをchecked加算、64Mのscan上限。上限は壁時計/実メモリ保証ではなく、超過で明示拒否。

- 898 prefix graph（256列挙、640seed、2空）に対して左・右の全prefix組合せを独立総当たり。重複要求追加再検査。返却prefix範囲、全辺達成、最小費用、費用再合計一致。任意両側age・異なる増分費用の例を含む。
- 180seedのPlan実要求を独立dense時変係数と4方式比較。要求ごとの全2^m forward/backward割当から最小prefix費用を求め、weighted_cut_costとwork_upper一致。unit-span反例、age0直接δ・空要求、旧Arc拒否。不正低レベルage0、零cost、不正端点、容量加算overflow、stage上限拒否。INF=sum+1=u64::MAXがちょうど可能な例では正しい有限cost2を取得。
- 低レベルzero-stage costは仕様上拒否（Planの費用式では3n>0）。計算の整数演算失敗・不正入力時は拒否。時変の同点別時刻、非相反・非可換を静的共有へ読み替えない。TAWS-014先行監査と同じ実行機構。

## 計時の独立照合

最終作者debug/release8/8、2CSV各28行、非時間列全一致、合計37,856返却値、weighted_cost==work_upper全行。7条件のplan+executeはすべて最強のForward/Adjoint/UnitCoverに敗北。Dinicでmatchingの計画費11.6ms→0.66msになっても総約1007.8µs vs 最強約331µs。run2:
- unit-span反例 UnitCover48→weighted26遷移、proxy55296→29952、plan+execute11.541→30.834µs、Adjoint7.625より遅い。
- multispan 48→27遷移、55296→31104、数値実行10.917→5.708µs、計画込16.084→149.958で逆に遅い。真値非零3/56であり自然な稠密応答の一般例ではない。
- mixed/全場/多源/独立ペア/重複要求は既存対照が計画込みで優れる。最小proxy/work≠最速性能。

追加holdout（n96,H20、時刻ごとの非零数変化、2つ分断成分）8行×2CSV非時間全一致。同一固定schedule Arc/同一完全一致query列を構築した一Planで、実行だけ1/16/64回繰り返し。新しい係数や新しい観測、モデル更新ではない。64回のplan+実行総時間run2: 疎成分weighted393.708 vs UnitCover549.083µs（約1.39倍）、別成分599.958 vs986.875µs（約1.64倍）。run1も改善方向、16回ではweighted敗北。数値同値・model proxy最適・再実行の償却が確認できるだけ。

重要な比較欠落：完全同一のモデル・同一要求・同一計算なら結果も同一であり、最も簡単な別手段は出力memoization（50個i128=800B、64個=1024B純payload、必要なら返却copy）である。これとの速度・割当・peak/RSSを計測していない。Planは結果cacheではなく各回に出力/3state/活性索引を作る。holdoutは同じ計算を意図的に再実行する方法同士だけの比較。温モデル下の計画費償却と、実際の動的再利用や結果cacheの有用性は区別する。

独立コード tests/adversarial.rs、最終結果 results/adversarial-debug.log / release.log、source.sha256。pre-dinic結果も保存。本体無変更。
