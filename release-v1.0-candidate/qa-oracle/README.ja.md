# WSG Core 独立Fraction乱択オラクルQA

## 検査の意味

Python標準ライブラリ Fraction で保存形の重み付き無向グラフ行列Q=2I+L−βL²を構築し、有理数厳密算術で単位インパルスと直接イベント時系列の期待値を生成。有限の固定seed (20261229) 24グラフを、coreから独立して検査した。一般疎グラフ、複数非可換生成元、別連結成分、任意源/受信部分集合、分散/非分散、符号付きゲインを含む。

距離証明書は実経路＋全辺距離ラベル又は閉成分証明書で独立チェック。生成関係の代表・Cutoffの一致、理想係数数の分割非減少・制限非増加、1,882個の厳密零前置を確かめ、全4,283係数及び1,590要求係数をFractionで検査した。改竄距離ラベル・重複置換を拒否する負例も各グラフに含む。

そのfixturesから生成したRustテストは同じモデルをcore APIで実行し、混合誤差 |actual−expected|≤1e−12+1e−12 max(|actual|,|expected|) と有限性を検査する。有理数の辺重み・β・ゲインと期待値はcore入口でFloat64へ変換する。

- 380 time-majorイベント観測 × 7経路（Model.direct、Direct/Dense/Support/Quotient/Composed/Auto）。
- 1,590要求ペア単位インパルス全係数 × 4方式（Direct/Support/Quotient/Composed）。
- 因果境界前の値はFloat64の数値として厳密に0。Dense/Support/Quotient/Composedは代表ペア数・省略係数数も検査。Zeroの許可は全組が時間幅内に到達不能な場合に限ることをチェック。
- oracleは任意相反ON/OFFを数学側で検査する。coreは対称保存形限定で相反を許容するため、代表数・省略係数数は相反ONの場合の別の厳密計数を期待値にする。

24/24ケース合格。これは有限の再現可能な独立QAであり、Rust全実装の形式証明や一般実数・実物理の正しさではない。

## 再現

配布候補ルートから、既存のRust/Python標準実行環境で:

    cd lean/oracle
    python3 graph_oracle.py
    python3 generate_rust_test.py
    cd ../../qa-oracle
    cargo test --release --offline

任意のseed/ケース数で graph_oracle.py --seed N --cases M の再生成も可能（1≤M≤200）。既存の検査値を書き換えるため、別条件はコピー先で実行すること。fixtures.json は有理数文字列で重み、イベント、期待値、証明書を保持する。tests/generated.rs は決定論的生成物。外部crateは使用せず、検査対象は隣の ../wsg-core。結果ログは results/core-run.log。
