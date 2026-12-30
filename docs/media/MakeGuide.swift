import AppKit
import Foundation
import CoreGraphics
let dest=URL(fileURLWithPath:CommandLine.arguments[1])
let bg=NSColor(calibratedRed:0.947,green:0.960,blue:0.965,alpha:1)
let ink=NSColor(calibratedRed:0.087,green:0.16,blue:0.22,alpha:1)
let teal=NSColor(calibratedRed:0.08,green:0.38,blue:0.40,alpha:1)
let blue=NSColor(calibratedRed:0.12,green:0.32,blue:0.54,alpha:1)
let pale=NSColor(calibratedRed:0.86,green:0.92,blue:0.93,alpha:1)
let muted=NSColor(calibratedRed:0.28,green:0.36,blue:0.40,alpha:1)
let amber=NSColor(calibratedRed:0.65,green:0.25,blue:0.10,alpha:1)
let caution=NSColor(calibratedRed:0.97,green:0.91,blue:0.85,alpha:1)
let white=NSColor.white
let W=1440
var H=0
var canvas:NSBitmapImageRep!
func start(_ h:Int){H=h;canvas=NSBitmapImageRep(bitmapDataPlanes:nil,pixelsWide:W,pixelsHigh:H,bitsPerSample:8,samplesPerPixel:4,hasAlpha:true,isPlanar:false,colorSpaceName:.deviceRGB,bytesPerRow:W*4,bitsPerPixel:32)!;NSGraphicsContext.saveGraphicsState();NSGraphicsContext.current=NSGraphicsContext(bitmapImageRep:canvas)!;rect(0,0,W,H,bg)}
func rect(_ x:Int,_ y:Int,_ w:Int,_ h:Int,_ c:NSColor){c.setFill();NSBezierPath(rect:NSRect(x:x,y:H-y-h,width:w,height:h)).fill()}
func txt(_ s:String,_ x:Int,_ y:Int,_ w:Int,_ h:Int,_ size:CGFloat,_ c:NSColor=ink,_ wt:NSFont.Weight = .regular,_ align:NSTextAlignment = .left){
 let p=NSMutableParagraphStyle();p.alignment=align;p.lineBreakMode = .byWordWrapping
 (s as NSString).draw(in:NSRect(x:x,y:H-y-h,width:w,height:h),withAttributes:[.font:NSFont.systemFont(ofSize:size,weight:wt),.foregroundColor:c,.paragraphStyle:p])
}
func line(_ x:Int,_ y:Int,_ xx:Int,_ yy:Int,_ c:NSColor,_ width:CGFloat=4){let p=NSBezierPath();p.move(to:NSPoint(x:x,y:H-y));p.line(to:NSPoint(x:xx,y:H-yy));p.lineWidth=width;c.setStroke();p.stroke()}
func circle(_ x:Int,_ y:Int,_ r:Int,_ c:NSColor){c.setFill();NSBezierPath(ovalIn:NSRect(x:x-r,y:H-y-r,width:2*r,height:2*r)).fill()}
func head(_ title:String,_ sub:String){txt(title,60,42,1320,86,61,ink,.bold);txt(sub,60,136,1320,84,32,muted)}
func footer(_ s:String,_ y:Int){line(60,y,1380,y,muted,2);txt(s,60,y+18,1320,105,29,muted)}
func finish(_ file:String){NSGraphicsContext.restoreGraphicsState();let data=canvas.representation(using:.png,properties:[:])!;try! data.write(to:dest.appendingPathComponent(file+".png"));print(file,W,H,data.count)}
func pair(_ ja:Bool,_ a:String,_ b:String)->String{ja ? a:b}
func timeline(_ ja:Bool){
 start(1730)
 head(pair(ja,"波共有幾何の研究系統","Wave-Sharing Geometry roadmap"),pair(ja,"有限モデルの計算共有から、動的観測・誤差・費用の契約へ","From finite-wave reuse to dynamic observations, error and cost contracts"))
 let rows=[
 ("v1.0 RC1","main · tag v1.0-rc1",pair(ja,"固定モデルの代表化・因果支持","Fixed-model quotient and causal support"),"CQWS-001",pair(ja,"対称性／相反性を検査し、厳密な零を省略。","Verify symmetry/reciprocity and omit proven zeros.")),
 ("v1.1", "research/overnight-v1.1",pair(ja,"応答共有の独立拡張","Independent extensions"),"TFWS–MFWS • 002–010",pair(ja,"時間因子・局所補正・逐次観測、複素応答・基底など。","Temporal factors, local corrections, streaming, complex response and bases.")),
 ("v1.2","research/morning-v1.2",pair(ja,"差分・時変支持・誤差保証","Differences, time-varying support, error bounds"),"ECWS · DCWS · TDCWS · TAWS · TECWS",pair(ja,"変更の影響範囲を検査し、条件が崩れた場合は拒否。","Inspect the impact of changes; reject invalid conditions.")),
 ("v2.0 research","research/v2.0 · tag v2.0-research",pair(ja,"観測契約・保持・復元・選択","Observation contracts, retention, recovery, selection"),"OSWS · DOWS · COWS · AOWS · RCWS · ACWS · PMWS",pair(ja,"同じ真状態・実入力を対象に、厳密／誤差付き方式を選ぶ。","Select exact or bounded methods for the same true state and inputs."))
 ]
 line(104,278,104,1428,teal,6)
 for (i,r) in rows.enumerated(){
  let y=235+335*i;circle(104,y+42,17,teal);rect(145,y,1235,312,i==3 ? pale:white)
  txt(r.0,175,y+20,1160,68,45,teal,.bold)
  txt(r.1,175,y+92,1160,38,29,muted)
  txt(r.2,175,y+145,1160,54,39,ink,.semibold)
  txt(r.3,175,y+208,1160,45,28,blue,.medium)
  txt(r.4,175,y+251,1160,60,28,muted)
 }
 footer(pair(ja,"v1.1・v1.2は別の公開研究枝で、v1.0コアへの統合版ではない。v2.0も追加研究版。固定タグは保持。","v1.1 and v1.2 are separate published research branches, not integrated v1 updates. v2.0 is additive; fixed tags are preserved."),1600)
 finish(pair(ja,"01-roadmap-ja","01-roadmap-en"))
}
func finite(_ ja:Bool){
 start(1600)
 head(pair(ja,"同じ応答を共有する仕組み","Reuse equivalent wave responses"),pair(ja,"v1.0：固定された有限・線形の離散モデル。模式例","v1.0: fixed finite linear discrete model. Schematic example."))
 rect(60,230,1320,425,white)
 txt(pair(ja,"1  離散因果支持","1  Discrete causal support"),88,253,1260,55,41,teal,.semibold)
 let xs=[235,555,875,1195]
 for i in 0..<3{line(xs[i],399,xs[i+1],399,muted,7)}
 for i in 0..<4{circle(xs[i],399,37,(i==0 || i==3) ? teal:blue);txt(["s","a","b","r"][i],xs[i]-25,378,50,44,30,white,.bold,.center)}
 txt(pair(ja,"1ステップにつき最大1辺を伝播する局所モデル","Local model with at most one edge per step"),88,465,1260,55,33,muted)
 for i in 0..<6{let x=92+i*210;rect(x,535,190,75,i<3 ? pale:caution);txt(i<3 ? "t=\(i): 0":"t=\(i): ?",x,554,190,45,31,i<3 ? teal:amber,.semibold,.center)}
 txt(pair(ja,"t < 3 は厳密に零。t ≥ 3 が必ず非零になるとは限らない。","t < 3 is provably zero. t ≥ 3 need not be nonzero."),90,616,1260,36,27,muted)
 rect(60,692,1320,360,white)
 txt(pair(ja,"2  検査済みの同値性","2  Certified equivalence"),88,720,1260,52,41,teal,.semibold)
 txt("K(s,r,t) = K(Ms,Mr,t)",88,797,1260,65,44,ink,.bold)
 txt(pair(ja,"グラフ自己同型Mが辺と重みを保存する場合。\n相反性 K(s,r,t)=K(r,s,t) は自己随伴性等の対応条件が必要。","When graph automorphism M preserves edges and weights.\nReciprocity K(s,r,t)=K(r,s,t) requires self-adjointness and matching excitation/readout."),88,885,1260,137,34,muted)
 rect(60,1088,1320,350,pale)
 txt(pair(ja,"3  代表を保存し、必要な観測を復号","3  Store representatives; decode observations"),88,1118,1260,56,41,teal,.semibold)
 for i in 0..<3 {let x=90+i*415;rect(x,1210,370,100,white);txt([pair(ja,"応答代表","Response class"),pair(ja,"到達下界 + 係数","Support + samples"),pair(ja,"遅延・利得・線形和","Delay, gain, sum")][i],x+9,1230,352,70,33,ink,.semibold,.center)}
 for i in 0..<2{txt("→",465+415*i,1228,42,56,40,teal,.bold,.center)}
 txt(pair(ja,"線形固定モデルの観測を再現。独立波源の物理同期ではない。","Reconstruct observations of the fixed linear model—not synchronized physical sources."),88,1350,1260,70,30,muted)
 footer(pair(ja,"因果支持は離散モデルの厳密な零の保証。実物理の到達時刻・振幅しきい値ではない。非局所演算では成立しない場合がある。","Causal support certifies discrete-model zeros, not physical arrival time or amplitude thresholds. Nonlocal operators may invalidate it."),1480)
 finish(pair(ja,"02-finite-ja","02-finite-en"))
}
func contract(_ ja:Bool){
 start(1730)
 head(pair(ja,"観測契約で安全に切り替える","Safe switching with observation contracts"),pair(ja,"v2.0：同じ有限離散線形モデル・実入力履歴を対象にする","v2.0: same finite discrete linear model and committed input history"))
 rect(60,230,1320,260,white)
 txt("xₜ₊₁ = Aₜxₜ + Bₜuₜ       yₜ,ⱼ = Cₜ,ⱼxₜ",90,262,1260,72,45,ink,.bold,.center)
 txt(pair(ja,"真状態 x → 宣言した候補のうち観測 C を選ぶ","True state x → choose C from a declared observation family"),90,360,1260,55,36,teal,.semibold,.center)
 txt(pair(ja,"内部状態の全復元と、必要な観測の一致は別。","Matching required observations is not recovering the full state."),90,425,1260,55,30,muted,.regular,.center)
 rect(60,525,640,380,white);rect(740,525,640,380,caution)
 txt(pair(ja,"厳密再束縛","Exact rebinding"),88,550,580,72,42,teal,.bold)
 txt("z = a + b",88,650,580,70,49,ink,.bold)
 txt(pair(ja,"必要なのが a+b なら共有された値で答えられる。条件: 保持 R / 新観測 S で ker R ⊆ ker S。","If the observation is a+b, the retained sum suffices. Retained R / new S: ker R ⊆ ker S."),88,744,580,140,31,muted)
 txt(pair(ja,"失った情報","Lost information"),768,550,580,72,42,amber,.bold)
 txt("(a,b) = (1,0), (0,1)",768,650,580,62,39,ink,.bold)
 txt(pair(ja,"両者とも z=1。同じ値だけでは a を復元できない。","Both have z=1. The retained sum cannot recover a."),768,744,580,140,31,muted)
 let data=[
 (pair(ja,"近似","Bounded approximation"),pair(ja,"許容誤差内のみ採用","Admit only within error cap"),"|Sx − Mẑ| ≤ |M|e + |S−MR|b\n(|x| ≤ b, |Rx−ẑ| ≤ e)"),
 (pair(ja,"保持と復元","Retention and recovery"),pair(ja,"真正なチェックポイント＋実入力履歴","Authentic checkpoint + committed inputs"),pair(ja,"再計算成功時のみ厳密へ","Exact again only after successful replay")),
 (pair(ja,"方式選択","Method selection"),pair(ja,"準備・再計算・保存・照会の費用を比較","Compare setup, replay, storage and query"),pair(ja,"予測は費用のヒント。安全証明ではない。","Prediction helps cost, not correctness."))
 ]
 for (i,d) in data.enumerated(){
  let y=943+i*199;rect(60,y,1320,180,i==1 ? pale:white)
  txt(d.0,88,y+20,340,100,34,teal,.semibold)
  txt(d.1,445,y+19,910,70,34,ink,.semibold)
  txt(d.2,445,y+91,910,75,30,muted)
 }
 footer(pair(ja,"保証されない変更は拒否または真正な復帰を試みる。復帰不能もある。近似値からの厳密化・任意の閉ループ一致を自動保証しない。","Reject unsupported changes or attempt authentic recovery, which can fail. Approximate state does not automatically become exact; arbitrary closed-loop equivalence is not guaranteed."),1560)
 finish(pair(ja,"03-contract-ja","03-contract-en"))
}
func evidence(_ ja:Bool){
 start(1680)
 head(pair(ja,"実測と成立条件","Evidence and limits"),pair(ja,"人工離散モデルでの再現結果。物理実証や一般の高速化とは別。","Reproducible synthetic-model results—not empirical physics or universal speedup."))
 rect(60,230,1320,445,white)
 txt(pair(ja,"v1系：対称・少数観測の固定格子","v1 series: symmetric grid, sparse observations"),90,253,1260,55,38,teal,.semibold)
 txt("104 × 80 · 32 sources × 8 receivers · H=180",90,321,1260,50,33,muted)
 txt(pair(ja,"波動計算","Forward solves"),90,392,370,56,36,ink,.medium)
 txt("32 → 4",490,380,825,76,65,ink,.bold)
 txt(pair(ja,"前計算中央値","Median setup"),90,495,370,56,36,ink,.medium)
 txt("78.16 → 9.94 ms",490,482,825,74,60,blue,.bold)
 txt(pair(ja,"v0.4の測定：2プロセス×5回。全場では直接法が有利。","v0.4 measurement: 2 processes × 5 runs. Direct wins for full fields."),90,606,1260,50,30,muted)
 rect(60,713,1320,380,pale)
 txt(pair(ja,"v2.0：最終クリーン検証","v2.0: final clean verification"),90,735,1260,58,41,teal,.semibold)
 let labels=[pair(ja,"Lean定理宣言","Lean theorems"),pair(ja,"Rust debug/release 各","Rust debug/release each"),pair(ja,"独立照合","Independent scalars")]
 let nums=["322","201","1,960"]
 for i in 0..<3 {let x=90+i*420;txt(nums[i],x,820,400,90,72,ink,.bold,.center);txt(labels[i],x,925,400,60,30,muted,.medium,.center)}
 txt(pair(ja,"独立照合の756値は非厳密、すべて保証区間内。極限例7件は安全拒否。","756 non-exact scalars all within bounds. Seven boundary cases safely refused."),90,1021,1260,55,30,muted)
 rect(60,1125,1320,396,white)
 txt(pair(ja,"速さと物理妥当性は別々に検査","Speed and physical fidelity are separate"),90,1150,1260,60,38,teal,.semibold)
 txt(pair(ja,"局所観測の凍結比較：約1.69倍の例。候補が広い／復帰が必要／単発・全場では直接計算が勝つこともある。","Frozen comparison: ~1.69× in a local-observation case. Broad candidates, recovery, single queries or full fields may favor direct computation."),90,1227,1260,102,33,ink)
 txt(pair(ja,"先行研究：グラフ局所性・グリーン関数／相反性・状態縮約・チェックポイント・オンライン最適化。","Prior work: graph locality, Green's functions and reciprocity, model reduction, checkpointing and online optimization."),90,1345,1260,104,31,muted)
 txt(pair(ja,"実災害予測・実音響・実時間・一般性能は未保証。","No guarantee of disaster forecasting, real acoustics, real-time or universal performance."),90,1470,1260,55,29,amber,.semibold)
 footer(pair(ja,"出典：main README（v0.4記録）、research/v2.0 README・検証記録。Leanは限定抽象命題で、Rust全実装の形式証明ではない。","Sources: main README (v0.4), research/v2.0 README and verification logs. Lean covers abstract conditional statements, not the entire Rust implementation."),1560)
 finish(pair(ja,"04-evidence-ja","04-evidence-en"))
}
func load(_ name:String)->CGImage {
 let im=NSImage(contentsOf:dest.appendingPathComponent("sources/"+name))!
 var r=NSRect(origin:.zero,size:im.size)
 return im.cgImage(forProposedRect:&r,context:nil,hints:nil)!
}
func picture(_ im:CGImage,_ crop:CGRect,_ x:Int,_ y:Int,_ w:Int,_ h:Int){
 let c=NSGraphicsContext.current!.cgContext; c.interpolationQuality = .none
 c.draw(im.cropping(to:crop)!,in:CGRect(x:x,y:H-y-h,width:w,height:h))
}
func applications(_ ja:Bool){
 start(1600)
 head(pair(ja,"活用例と再現できた範囲","Applications and reproducible scope"),pair(ja,"公開済みの人工モデルによる実計算・実GPU描画の抜粋","Excerpts from published synthetic computations and actual GPU renders"))
 let df=load("diffraction.png"),rp=load("ripple-comparison.png"),he=load("hearing-explained.ja.png")
 // Narrow slit, B=0, t=80,125,179 (original top row)
 rect(60,230,1320,385,white)
 picture(df,CGRect(x:0,y:0,width:944,height:240),82,330,610,155)
 for (i,t) in [80,125,179].enumerated(){txt("t=\(t)",82+i*203,292,203,38,26,muted,.medium,.center)}
 txt(pair(ja,"赤／青：正／負振幅、黒：壁","Red/blue: signed amplitude; black: wall"),82,503,610,67,27,muted)
 txt(pair(ja,"回折・反射の有限格子","Finite-grid diffraction"),725,260,630,60,39,teal,.semibold)
 txt(pair(ja,"104×80格子・180 tick。\n狭い開口を通過する基準解。","104×80 grid, 180 ticks.\nReference solution through a narrow slit."),725,345,630,110,33,ink)
 txt(pair(ja,"物理実測の波ではない。","Not a measured physical wave."),725,515,630,64,29,amber,.medium)
 // Ripple last row t80; actual GPU figures columns direct/shared/absolute difference x16
 rect(60,650,1320,385,white)
 picture(rp,CGRect(x:0,y:768,width:768,height:256),82,750,610,203)
 for (i,t) in [pair(ja,"直接","Direct"),pair(ja,"共有","Shared"),pair(ja,"RGB差×16","RGB diff ×16")].enumerated(){txt(t,82+i*203,710,203,40,26,muted,.medium,.center)}
 txt(pair(ja,"t=80の実GPU描画（Metal）","Actual GPU render at t=80 (Metal)"),82,965,610,60,27,muted)
 txt(pair(ja,"波紋の応答アトラス","Ripple response atlas"),725,680,630,60,39,teal,.semibold)
 txt(pair(ja,"128×128周期格子・96時刻。\n応答表の論理容量42.34%減。","128×128 periodic grid, 96 times.\n42.34% less logical response-table storage."),725,765,630,130,33,ink)
 txt(pair(ja,"連続再生は直接計算が有利。","Direct is faster for sequential playback."),725,935,630,78,29,amber,.medium)
 // Actual original figure's three lattice maps, cropped without Japanese text
 rect(60,1070,1320,390,white)
 for (i,y) in [234,540,846].enumerated(){
  picture(he,CGRect(x:53,y:y,width:232,height:232),82+i*203,1170,195,195)
  txt("t=\([0,7,14][i])",82+i*203,1134,195,39,26,muted,.medium,.center)
 }
 txt(pair(ja,"青：音源、緑：到達判定、灰：未到達、橙：粗区間で未確定","Blue source, green heard, gray not heard, orange uncertain in coarse interval"),82,1380,610,68,24,muted)
 txt(pair(ja,"ゲーム内の聴覚判定デモ","Game hearing classification"),725,1100,630,65,39,teal,.semibold)
 txt(pair(ja,"5×5格子・14ステップ。\n3シナリオ×45観測 = 135件、直接計算に厳密一致。","5×5 grid, 14 steps.\n135 observations across 3 scenarios exactly match direct computation."),725,1186,630,150,33,ink)
 txt(pair(ja,"実音響・人の聴感・速度は未確認。","Real acoustics, hearing and speed not established."),725,1380,630,75,29,amber,.medium)
 footer(pair(ja,"各図は既存公開の人工例から切り出し・拡大。モデルと条件は個別に異なる。実災害予測・実ゲーム性能の検証ではない。","Cropped and enlarged from published original synthetic examples. Each has different assumptions. Not disaster prediction or real-game performance evidence."),1490)
 finish(pair(ja,"05-applications-ja","05-applications-en"))
}
for j in [true,false]{timeline(j);finite(j);contract(j);evidence(j);applications(j)}
