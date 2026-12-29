# v0.8：事前候補集合と逐次観測の厳密実行

既知で不変の有限線形ダイナミクスに対し、実際の観測選択だけが逐次明らかになる場合の厳密試作。未知の運動方程式・未知の候補行列・物理系の誤差保証を対象としない。過去の v0.6 Hybrid と v0.5 Runtime の API は変更しない。

## 候補集合
全時刻 t=0..H に、有限な観測行列の候補集合 C[t,j] を事前宣言する。各候補は時刻固有の状態次元に適合しなければならない。候補IDは時刻内の0始まり連番で、同一行列を異なるIDで宣言しても良い。候補が空の時刻は拒否するが、観測行数0の候補（観測なし）は認める。
- 各時刻候補数最大64、連結した合計観測行数最大64。
- A/B と連結観測行列の合計要素数が従来モデル上限以内。
- 同一 Timeline の Arc 同一性を確認。数値的に同じ別 Timeline は別物。
- 候補行列とその連結行列（union）を保持。候補と union の要素数は同じで、両方保存するため bank の有理数要素数は union_entries の2倍（A/Bやメタデータは別）。

実際にどの候補が選ばれるかは事前に入力しない。将来の候補集合全体を連結して厳密な観測契約として構成するため、どの候補に切り替わっても必要な情報を保持する。ただし候補集合の追加・差し替えはこの API では認めない。

## 実行
```rust
use wsg_dynamic_observation::rolling::{CandidateBank,RollingRuntime};
use wsg_dynamic_observation::{Strategy};
use wsg_dynamic_observation::hybrid::HybridRetention;
let bank=CandidateBank::new(timeline,families)?;
let mut run=RollingRuntime::start(bank,&x0)?;
let y=run.reveal(0,actual_candidate_id)?;
run.enter_reduced(Strategy::Coordinate,HybridRetention::Replay)?;
run.advance(&actual_input)?;
let y=run.reveal(1,next_actual_candidate_id)?;
run.enter_direct()?;
```

- Direct：全状態を実際に保持し、選ばれた現在の候補行列のみを直接観測する。
- Reduced：全候補の連結観測を満たす既存 Hybrid の厳密縮約座標。reveal は連結観測のうち指定された候補の行ブロックのみを返す。外部に未選択候補の値、任意観測、過去未来の観測を得るAPIはない。
- reveal は現在時刻のみ・1候補のみ。一度成功した同じIDは再度取得できるが、別IDへの変更は拒否。計算エラーでIDを確定させない。observe は成功済みの現在IDのみ。advance には現在の reveal が必要、成功した場合のみ時刻を進めて選択をクリア。
- enter_reduced は現在時刻からの union を既存の検証済み Plan としてコンパイルし、Hybrid の実際の射影・回復を使う。enter_direct は全階数検査または真正なチェックポイントと実入力履歴が必要。どちらも外部による縮約座標・チェックポイントの持込みなし。
- 切替成功時に現在の reveal を変えない。失敗時に状態、時刻、generation、reveal、履歴は変更しない。generation は表現切替の回数であって観測選択の回数とは異なる。

## 数値上の限界
既存の有理数算術には上限があり、Reduced の既存 Hybrid は次の時刻の union 全行が計算できるか保守的に検査する。そのため、実際には選ばれない候補の算術上限によっても厳密縮約の advance を拒否する例がある。真正な回復ができれば Direct に戻し選ばれた候補だけ評価できるが、情報が失われていれば回復は拒否する。この違いは明示的にテストした。

logical_slots は状態・チェックポイント・実入力履歴の有理数要素数のみ。bank、ダイナミクス、証明書、plan、作業領域、実メモリは含めない。連結観測の重複や候補数によっては縮約の利点がない。最速選択は主張しない。

## 署名された観測の真正性について
この実装は呼び出し側が与えた候補IDを現在時刻の実選択として確定し、別の候補IDへの変更を拒否する。現実世界でそのIDが真に観測されたか、外部ソースの真正性を認証する機能ではない。固定された有限候補集合に対する厳密な計算上の制約を提供する。

## 検査
10テスト、独立直接計算による1,152件のオンライン観測照合、3つの縮約方式、真正な回復と回復不能、異なる Timeline、未知の候補、行数・候補数・モデル規模の制限、ゼロ次元、可変次元、現在・未来の算術エラーと原子性。
