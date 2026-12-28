# ECWS 非局所Padé型・f64外向丸め独立査読（内部）

対象 ../dcws-physics-v0.1/src/bin/nonlocal.rs、exact_oracle.py、results/nonlocal-small.csv、interval-fixtures.csv、exact-oracle.log。source SHA256 404c52edae4dd66129155f0d8412565fdd3ff0cb62092c2afb5fb9c696086471。元ソースへ変更なし。本フォルダは対象sourceのprefixをそのまま保持した隔離複製に追加fixtureをappendしたもの。

## 証明前提と係数

有限周期格子の正確なモデル L=2I−S−Sᵀ、M=I+(2/5)L、B=L/24+(5/24)L M^-1。Lは対称PSD、Gershgorinと二次形式よりspec L⊂[0,4]。Mの固有値≥1、||M^-1||₂≤1。BはLの有理関数で対称PSD、f(λ)=λ/24+5λ/(24(1+2λ/5))は単調、f(4)=19/39。欠陥εvvᵀ（v=e0−e1）は0≤ε≤1/16でPSD・作用素norm2ε≤1/8。Q=2I−B−εvvᵀのspec⊂[2−19/39−1/8,2]⊂[-2,2]。端点2を含むためChebyshev U_nのnorm上界n+1、振幅一様有界・物理安定性の別主張とはしない。

このモデルは係数の実数としての1/24,5/24,9/5,2/5を定義し、floatで近似された三重対角solverの内部係数を真の値と見なさない。ε、各gain=i32/8はrepresented f64を厳密二進有理数と見なしモデルに入れる。ε上限1/16のもと2εはbinary64で厳密（最小subnormalでも）。forcingは同一時刻/点をchecked i32加算してから正確に除算。任意十進入力が意図した真の値や測定誤差は別の契約。任意のf64丸め環境やFTZは保証しない。

## 残差証明

近似状態z、および近似逆行列適用xのm=Mx−z、zを用いたstep residual r=2z−old−Lz/24−5Lx/24−defect(z)−next+forcing。真のM^-1zとの差はM^-1m、真のステップ残差Rとの差のnorm₂は(5/24)||L||₂||M^-1||₂||m||₂≤(5/6)||m||₂。||R||₂≤||r||₁+(5/6)||m||₁ なのでコードの絶対値合計＋外向積和に一致。5/6の計算は正しく丸められたf64のnext_upで厳密有理数5/6以上。初期注入と履歴の誤差が0なので Duhamel の上限 E_t≤Σ_{j=0}^{t−1}(t−j)||R_j||₂、acc累積→E累積はこの式。真の作用素が固定実対称・spec内という前提が必要。未知の時変・非対称作用素へ流用しない。

基準の1単位源応答を周期移動する際、残差は全状態ベクトル上で認証されており、基準行列の正確な回転/反射対称性がある。sym()が近似配列を平均化して丸める点は、その後のx/nextのrepresented値で残差を計測するためカバーする。対称組へ同じf64を代入しており、代表係数が同じrepresented値になる。欠陥後も真のQは対称なので源・受信交換による正確係数は等しい。局所欠陥の追加残差norm₂=√2 ε|p−q|≤2ε|p−q|、コードの2ε外向積は保守的。source側とreceiver側の証明上限のminは、両者が同一真係数と同一近似代表値に対する上限である場合のみ正当。本fixtureは満たす。非対称実測IR、時間変動、異なる近似代表のminへ外挿しない。

B非局所性：実際のN24反対点B[0,12]=−12800/718928929719（既存oracle・独立別式で確認）。従って一段後、厳密な有限グラフ距離支持を使えない。今回の省略は非零が小さいことを厳密零にするものではなく、残差による観測ごとの近似誤差認証。連続体水面・物理伝搬速度・Padéの物理近似妥当性は未検証。

## outward interval

I::p は実binary64値を点区間化。I::rat(p,q) は有限な正しく丸められた商の隣接下/上浮動小数点を取るため、represented p/qの正確な有理商を包含（本fixtureのp,qは厳密整数）。add/subは各端点の単調性、mulは4端点の積のmin/maxに次の外向値を使用。符号付き零、subnormal、underflowして零になっても隣接値が包含する。upadd/upmulは非負有限入力のnext_upで上界、真の零を厳密0のままにする必要はない。非有限値・逆転区間・overflowはassert panicで拒否。正確なMAX等でもoutward端がinfになるなら保守拒否。一般APIのResult/安全復旧・量子化はしていない。正しく丸められる通常IEEE 754 binary64、gradual underflowを前提にする。fast-math/FTZや非標準backendを使う場合は別認証が必要。

composeのΣ |g| bは三角不等式による応答誤差上限。represented近似係数と正確なgainの積・和の区間が真の近似合計を含むので、nominal出力との最大差I::p(nom).sub(interval).abs()は実行時丸め上界。符号相殺を誤差削減の根拠にしない。両側の前提が満たされる限り全誤差上限を得る。verifyは認証済みdirectとの両誤差上界を含めた比較であり、直solverを無誤差真値としていない。実測差と認証値は別列、認証判定はbound≤tol。

## fallbackの安全性と限界

patch_queryはbound>tolの座標だけをcertified direct結果で置換する。direct自体がtolを満たさない場合、返り値Out.unresolved>0を返す（Errではない）。run()/small-oracle mainはunresolved==0をassertして試験結果として失敗終了するため、未解決座標を合格としていない。一般利用者はunresolvedを必ず検査してreject/未確定応答を明示する必要がある。interval overflow panicからの復旧も未実装。独立fixtureでtol=0を与え、fallback1回後44値unresolvedの残留を確認。これは予算が達成できない場合の明示負例である。

## 独立検査結果

元192 Fraction値 / 24 interval操作 / 3拒否のソース・ログを照合。追加テストは別複製source（N24,H12）で行い、元solverと独立した厳密M逆1列を三角化/後退代入、周期シフト、LM^-1=(5/2)(I−M^-1)の別代数式で構成。4条件（ε=0、上限1/16、最小subnormal 2^-1074、同時±2^30大gainキャンセル、source=receiver/境界/末尾含む）のdirect/actual/raw proxy/hybrid、全768値をFractionの真値で比較し、誤差上限内に全数包含。tol=1e−12でactual未確定8/11/4/45値を正しく報告、hybridは全解決。さらに別256区間3演算=768 exact corner enclosure（広い指数、subnormal、符号・非点区間）全PASS。overflow、div0、逆転区間は保守拒否panic確認。Strict tol0の44未解決は上記どおり。

証明と試験は固定人工格子、固定対称、実binary64値、数値誤差の認証に限定される。ECWS予算を満たす知見として支持できるが、任意演算子・任意入力・真の水波物理・性能・音響・災害予測・新規性を保証しない。

再現: rustc --edition 2021 -O --test --cfg 'feature="small-oracle"' peer_fixture.rs -o /tmp/wsg-nonlocal-peer-test; /tmp/wsg-nonlocal-peer-test --nocapture --test-threads=1 > results/alternate-raw.log; python3 verify.py。結果 results/alternate-exact.log。
