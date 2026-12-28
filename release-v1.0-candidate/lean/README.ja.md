# WSG/CQWS v1.0候補の数理検証

## 何を検証するか

整数の厳密算術による条件付きの形式定理と、配布候補RustのFloat64実行を独立して照合する小規模有理数オラクルを用意した。任意の実数重みの全波動・Rust実装全体・実物理現象の形式検証を完了したという意味ではない。

GraphFoundations.lean、FiniteExample.lean はv0.5数学査読から変更せずコピー。GraphFoundationsで行ステンシル・局所性・因果下界・認証済み複数自己同型・相反条件付き応答合同・代表suffix復号を検証済み。FiniteExampleはFin4の例で、異なる2つの認証変換および不正な係数を検査する。

ReleaseContract.lean の追加範囲:

- 生成関係が反射・対称・推移を満たす同値関係であること。
- 固定モデルE,Q、時間幅H、実演算の局所半径、認証済み自己同型リスト・相反条件、許可ペア集合を型で揃えること。
- 代表化が同じ認証クラス内にあること、クラス同値なら共通代表を選ぶ契約、同じ代表なら元の二ペアも同値であること、支持Cutoffの一致。
- 有限Listとしてsuffixを格納し、添字t−aから読み出して理想応答と一致すること。既知の零はsome 0、未許可ペアや時間域外はnoneとして区別（負時刻はNatを使用、イベント遅延前は0）。
- 独立する各イベントの非負遅延・整数ゲインを保持した復号と有限和、空イベントも時間域外は拒否。イベントIDを省いた数学モデルでもリストの各イベントを保持し、由来が同じという理由で勝手に結合しない。
- 同一モデル・同一H・同じCutoffでクラスをk+1の別格納へ細分すると、保存係数数が非減少。逆の合成は非増加。モデルを固定した短い前置時間幅への制限・クラスの削除も係数数非増加。
- 係数のバイト幅を固定すれば係数本体のバイト数も同じ不等式を満たす。しかし参照表・アロケータ・実RAM・計算時間・総論理バイトまで単調と主張していない。

完全な代表軌道探索、BFS、Rust API、Float64丸め、重みを任意実数とする安定性、数値物理、計算時間をLeanで証明したわけではない。相反性の数理条件は別の自己随伴性定理（v0.3〜0.4の既存研究）から供給する仮定である。

## 再現

Lean 4.19.0、Stdのみ。

    lean -o GraphFoundations.olean GraphFoundations.lean
    LEAN_PATH=. lean FiniteExample.lean
    LEAN_PATH=. lean ReleaseContract.lean

results/lean.logに実行結果と主要定理への公理依存。GraphFoundations・FiniteExampleを元v0.5とバイト比較し同一であることを確認。

独立oracleは oracle/graph_oracle.py と oracle/fixtures.json。Rust coreとの比較は隣の qa-oracle/README.ja.md を参照。
