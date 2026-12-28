# TDCWS人工ゲーム観測独立査読（内部）

対象 ../tdcws-game-hearing-v0.1/src/main.rs、results/run{1,2}.csv・log・example-observations.csv。source SHA256 2c498af8b87ddaf40465267c826ef194aaefa8df3ac471eff70dc58978571ea0。原本変更なし。

## 契約・数値

384頂点24×16、28遷移/29観測、時刻付き固定人工ドア/壁変化、4観測者×4経路位相。各源事象gain/4を発生時刻に注入、Q行列分母4、絶対時刻tの状態分子scale 4^(t+1)。各unit bankはage分母4^(t−d)なので lookup分子×gain×4^d の合計は同scale。負ゲインや同時イベントも線形合成。各時刻Qは対称だが時変積は一般非可換、相反性・ageだけによる再利用を行わない。固定の有限人工スケールでchecked整数演算。任意入力のoverflowはpanic、復旧APIではない。各時刻の安定な対称行列から切替全体の安定性を保証しない。

hearing判定は |分子|×64 ≥ 4^(t+1) の厳密な1/64ゲーム閾値。臨床・実音圧・聴覚・方向感・音源特定とは異なる。実音声生成・実ゲーム描画/FPSなし。観測者は場とドアの変化に影響を与えないモデル。観測者の経路は人工ゴールと現時刻グラフから計算され、反応による経路変更は未モデル化。

## 独立検査結果

独立Python edge-flux scatter（行gatherでない）による厳密整数直接再帰、独立の現在グラフBFSルート生成で3変更版×32照会=96異なるセッション、11,136観測値を算出。旧base値も同じ実ルートから読んで閾値反転の負例を再現。図CSVは116位置・時刻・値（12e表示の丸め）・全閾値一致。全72測定行のnonzero/hearing/stale changed/flips、論理bytes式も一致。元Rustでは5方式の全出力を各実行で比較する（測定本体190,240観測位置×各方式、独立再現は96セッションである）。overlay更新統計自体の完全独立再計算はしておらず、changed≤recomputedとpatch bytesの会計を照合。

同age6で源106→106のlaunch0=1640、launch4=1560、age20同時刻の106→274=201121928、逆=201126632を独立再現。各時刻対称でも時変応答相反性なし。遅期ドア変更q18以前・観測t18までの値/経路前半不変。混合3版32照会の旧値誤用は3,164値相違、164閾値反転。新版識別は必須。

## onlineとoffline・版制約

rolling directの状態・観測は現時刻までのグラフ・位置・到着イベントのみで決まる。コードは全スケジュール・イベント・route配列を事前に組み立てて渡すが、計算は次の遷移に現グラフ、観測に現位置、注入にdue時刻だけを読む。経路BFSも現グラフだけ。実運用なら現状態とdue eventsだけのtick APIに分けられるが現在それは未実装。

reverse coneは全将来の予定観測を逆順にたどる。mask[t+1]の空間前像、mask[t+2]の記憶同地点を保持するため、既知スケジュール・経路のもと安全。これはオンライン未知未来の加速ではない。未来のドア・経路が変更される場合、古いmaskで既に捨てた状態を安全に復元する処理が必要で、未実装。

Overlay・fresh bankも全予定スケジュール、固定s/dキーの軌跡を準備。全場bankは同版・既知キーなら別位置読出し可能。ProjectedBankはそのスケジュールのArc同一性、選択phaseの4つの全経路一致、phase範囲、既知s/dを検査。不選択phaseが違っても影響しない。未知版・経路・キーを拒否する負例あり。Overlayのgetはモデル引数を取らないので実運用では呼出し側が版対応を管理する。updateのexpected_oldはArc identity検査。わざと旧baseから新版routeに読んだ負例はこの外側の取り違えを示す。unknown key→直接法は負例関数内で手動検証であり、一般の自動復旧APIではない。全過去履歴・スケジュールが分かった時点で切替できる見込みを示すだけ。計画変化直後のオンラインdeadline保証は未測定。

## 比較・保持量

2独立実行×4反復、方式順をrep別に回転。全方法同じイベント・観測、directはactive散布＋過去2状態の持続更新、coneは将来mask生成を時間区間に含む。layout生成/route生成/schedule serializationを区分し、direct loopは既にある人工raw graph/routeを使用。cache coldにはscheduleと全新bank、overlay coldには旧base準備も含む。実ゲームのイベント収集・描画・音声I/O、対話的ルート更新は測定外。

独立2ログ合わせmedian、混合3版32照会ではrolling direct4.8972ms、known-future cone4.7115ms、fresh cold7.4244ms、projected cold7.5160ms、overlay cold8.5024ms、旧base保持だが新schedule込みoverlay6.1735ms、旧base・新schedule準備済みoverlay2.7165ms。この条件のwarm更新＋読出しには利点があるが、新scheduleからの費用ではdirectに負ける。単版late32でもdirect1.5696 vs overlay warm0.5901/新schedule込み1.7514/cold4.0393ms。1/8/32測定全条件でcold bankはdirectより遅い。繰返し回数の損益推定を保証しない。Projectedはroute既知の別契約でデータと準備費が異なる。同じ既知経路での候補絞り込みであり、overlayと排他的ではない。

論理旧base4,055,040B。各fresh4,055,040B、混合3版合計12,165,120B。Overlayは旧base共有＋変化セルpayloadで混合6,180,032B、Projectedは混合814,656B、スケジュールは新3版9,873,360B、旧base schedule3,290,560B（graphと別表現）。いずれもVec容量・実RSS/peak・一時query/outputやmetadata等は別。Projectedの論理値は全4phase固定経路を保持する限定値。既知経路投影と任意観測全場bankを同じ一般機能とみなさない。直接法の3状態と履歴/入力管理は別。

tickピークは別診断、最後t=Hの観測/初期注入を含めた厳密wall deadlineではない。通常tickもOS待ちがあり真の上限ではない。エンドツーエンド性能や人間の感覚を保証しない。

結論：人工有限時変線形場で、既知スケジュール差分・少数の移動観測と固定閾値を数値検証した例として支持。ゲームの未知未来イベントや物理音響の予測・ゲームFPS・安全性・学術的新規性・一般高速化の主張は不可。

再現 python3 check.py。results/check.log。

最終README確認：prefix t≤18、overlay getの外部版管理、未知key手動fallback、known-future制約・各準備費・memory・direct優位を文書化済み。2ログの全summary中央値/min/max独立再計算一致。3版32の両予定準備済みwarm利得は強いknown-future direct比1.73倍（rolling比1.80倍）。最終README SHA256 d705804fbccf6208d7289f8dbf4417f75dbe4ed1f3c93b411af78e2588ab2f0f。
