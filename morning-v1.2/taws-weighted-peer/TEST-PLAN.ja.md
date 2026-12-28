# TAWS weighted prefix cut 独立査読計画

- 左端点(source,d)のprefix長 k_F はdからk_F遷移、右端点(receiver,t)のprefix長 k_B はtから逆向きk_B遷移。各要求age=t−d>0に対して k_F≥age または k_B≥age。age0は直接δ、d>t拒否。必ず時刻タグを含む。
- 左右各2～3群、prefix 0..maxAge、異なる非負増分（行列辺数/時間幅）を全部組合せ、全要求を覆うときの費用最小を総当たり。要求の重複・同時刻の定数・同点別時刻・零費用工程・極端な容量、不可能入力を含める。有限capacity総和+1が安全なINF（checked演算）、零有限容量・INFの同居、単位費用反例、両端選択された場合の実割付でprefixが短くできるかを確認。
- mincutとprefix長/割当の整合、cutで有限capのみ、接頭辞単調性、全要求coverage。実行値は独立密時変再帰（D4、記憶16）と全比較。Forward/Adjoint/UnitCoverとの費用または速度比較、weightedが計画費含め必ず高速とは主張しない。費用modelと実演算・実メモリ・実時間分離。
- 既存TAWSの2群48step対3群26step負例、複数源・複数観測の短長混合でprefix差を確認。計画費/実行費を同じ要求列・同じスケジュールで測る。ゼロsuffixを理論なしに省略しない。
