# ゲーム内聴覚判定の小型デモ（WSG RollingRuntime）
実音圧、音響伝播の物理モデル、デシベル、人の聴覚、実ゲーム音声ではありません。5×5格子、50状態（二時刻）、14ステップの人工的な波動風線形更新。左側の音源が2回パルスを発生し、壁の開口を通って右側の仮想NPCへ応答が届く判定例。
 
各時刻に3候補集合×3観測点を宣言し、実際の候補IDは各シナリオに応じてその時刻にreveal。コンパイラは全候補のみ参照し実際の軌跡を受け取らない。Coordinate union縮約、時刻8でdirectへ返還、時刻10で再縮約、終端ではrank9→50へ同一実行履歴から4ステップ再生で復元。初期rank50なのでこの例から高速化は主張しない。

時刻ごとに |応答| が閾値3/16以上なら hears、未満なら not_heard。別列の量子化証明は厳密観測を幅1/8へ切り捨て、数学的に得る区間 [floor(8|応答|)/8, (floor(8|応答|)+1)/8] を使った例。区間全体が閾値以上なら hears、上端が閾値未満なら not_heard、それ以外は uncertain。これは低精度の観測値を消費するゲーム判定の例であり、近似波動計算による誤差保証の実証ではない。曖昧時は断定しない。

3シナリオ×15時刻×3点=135観測すべて独立密行列直接計算・native HybridRuntimeに厳密一致。量子化区間判定は hears61、not_heard55、uncertain19、確定判定は全件正確版に一致。各シナリオで競合・未来・候補外IDを試し9件拒否、時刻・世代・rank・既存の選択/観測が不変。

成果物: results/hearing.csv (有理数と表示用小数、正確な閾値、区間、判定), results/verification.txt, results/hearing-timeline.svg（scenario0, データから直接描画）, results/source-sha256.txt。

再現: パッケージのルートから cargo run -p wsg_room_hearing_demo --release --offline -- demo/results。python3 render.pyでSVG生成。音声はなし。評価サンプルをクリアしてもゲームの実機負荷や実環境の聴こえ方は保証しない。
