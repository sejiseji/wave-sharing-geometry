"""Build static bilingual WSG entry pages. All media is local original project output."""
from pathlib import Path
from html import escape
D=Path(__file__).parent
G="https://github.com/sejiseji/wave-sharing-geometry"
V1=G+"/blob/v1.0-rc1/"
V11=G+"/blob/c29d1784e57461d1fa54f350f7a83c3f31bd1129/overnight-v1.1/"
V12=G+"/blob/192017d7bef0f7805d0757f126df8b67405f7a03/morning-v1.2/"
V2=G+"/blob/v2.0-research/research-v2.0/"
ORIG=G+"/blob/d76c1a3d2d80ead1d705f8df81592ab9be6f580b/overnight-v1.1/"
def e(s):return escape(s,quote=True)
def L(url,label):return f'<a href="{e(url)}">{e(label)}</a>'
def tr(ja,a,b):return a if ja else b
def video(ja,filename,title,desc,source,detail,hero=False):
    w,h=(256,128) if hero else (64,48)
    base=filename[:-4]
    return f'''<article class="card" id="video-{base}">
    <h3>{e(title)}</h3>
    <video width="{w}" height="{h}" controls playsinline preload="metadata" poster="videos/{base}.png" aria-label="{e(title)}" style="aspect-ratio:{w}/{h};image-rendering:pixelated">
      <source src="videos/{filename}" type="video/mp4">
      {L("videos/"+filename,tr(ja,"動画ファイルを開く","Open video file"))}
    </video>
    <p class="video-error" hidden>{e(tr(ja,"プレイヤーで再生できない場合は、下のMP4を開いてください。","If inline playback is unavailable, open the MP4 below."))}</p>
    <p>{e(desc)}</p>
    <div class="links">{L("videos/"+filename,tr(ja,"MP4を開く","Open MP4"))} {L(source,tr(ja,"元公開ファイル","Published original"))} {L(detail,tr(ja,"実験詳細","Experiment details"))}</div>
    </article>'''
def page(ja):
    T=lambda a,b:tr(ja,a,b)
    lang='ja' if ja else 'en'
    title=T("波共有幾何（WSG）","Wave-Sharing Geometry (WSG)")
    v1=V1+"release-v1.0-candidate/"+("README.ja.md" if ja else "README.md")
    v11=V11+("README.ja.md" if ja else "README.en.md")
    v12=V12+("README.ja.md" if ja else "README.md")
    v2=V2+("README.ja.md" if ja else "README.md")
    nav=[('videos',T('実験動画','Experiment videos')),('guide',T('図解','Illustrated guide')),('versions',T('版・定義','Versions and definitions')),('evidence',T('検証と限界','Evidence and limits')),('reproduce',T('再現','Reproduce'))]
    navhtml=''.join(L("#"+x,y) for x,y in nav)
    ripple=video(ja,"ripple-direct-vs-shared.mp4",T("波紋描画：直接計算と共有","Ripple rendering: direct vs shared"),
                 T("左は直接、右は共有。128×128周期格子、96フレーム、Metal実描画、4秒・無音。順次再生は直接法が有利。","Left: direct; right: shared. A 128×128 periodic grid, 96 actual Metal-rendered frames, four seconds, silent. Direct wins for sequential playback."),
                 ORIG+"shader-wave/results/ripple-direct-vs-shared.mp4",V11+"shader-wave/README.ja.md",True)
    clips=[]
    for case in ('reference','overlay'):
        for bitrate in (64000,256000):
            f=f"{case}-h264-{bitrate}.mp4"
            kb=bitrate//1000
            n=T("波紋のみ","Ripple only") if case=="reference" else T("モデル外の模様付き","With out-of-model overlay")
            desc=T("既知の固定生成場のH.264比較用動画。","H.264 comparison clip from the known fixed generator.") if case=="reference" else T("共有イベントだけではチェック模様を復元できず、残差が必要。","The checkerboard cannot be recovered from shared events alone; a residual is required.")
            clips.append(video(ja,f,f"{n} / H.264 {kb} kbps",desc,ORIG+"visual-encoding/results/"+f,V11+"visual-encoding/REVIEW.ja.md"))
    guide_data=[
      ("01-roadmap",T("公開研究版の関係","Published research editions"),T("v1.0 RC1の固定コアと、追加公開されたv1.1/1.2/v2.0研究枝。","Fixed v1.0 RC1 core and additive research branches v1.1/1.2/v2.0.")),
      ("02-finite",T("有限波の応答共有","Finite wave response sharing"),T("検査済み同値性と、離散因果支持で厳密に零となる係数。","Certified equivalence and samples proved zero by discrete causal support.")),
      ("03-contract",T("観測契約・誤差・復元","Observation contracts, error and recovery"),T("必要な観測を保って状態を縮約する条件、近似上限、真正な再生。","Conditions for retaining required observations, bounded errors and authentic replay.")),
      ("04-evidence",T("実測と成立条件","Evidence and conditions"),T("有利な反復局所観測と直接法が勝つ条件を区分。","Separate favorable repeated local observations from cases where direct wins.")),
      ("05-applications",T("活用例と再現の範囲","Applications and reproducible scope"),T("回折・波紋・ゲーム内聴覚の公開実計算例。","Published synthetic diffraction, ripple and game-hearing computations.")),
    ]
    images=''.join(f'''<figure class="card"><a href="media/{name}-{lang}.png"><img src="media/{name}-{lang}.png" alt="{e(caption)}" loading="lazy" width="1440" height="{1730 if name in ['01-roadmap','03-contract'] else 1680 if name=='04-evidence' else 1600}"></a><figcaption><strong>{e(label)}</strong><br>{e(caption)}</figcaption></figure>''' for name,label,caption in guide_data)
    data=[
      (v1,T("v1.0 RC1 — 固定・線形・因果商共有","v1.0 RC1 — fixed linear causal-quotient sharing"),T("基礎公開候補・固定タグ。CQWS-001。","Base research release candidate, fixed tag. CQWS-001.")),
      (v11,T("v1.1 — 追加演算と応用","v1.1 — extensions and applications"),T("固定コア未統合の追加公開研究。","Separate published research, not integrated into the fixed core.")),
      (v12,T("v1.2 — 差分、時変、誤差保証","v1.2 — differences, time-varying support, bounds"),T("公開された午前研究枝。","Published morning research branch.")),
      (v2,T("v2.0 research — 動的観測契約","v2.0 research — dynamic observation contracts"),T("状態縮約・保持・復元・計算方式選択。固定タグ。","Reduction, retention, recovery and method selection. Fixed tag."))
    ]
    version=''.join(f'<article class="card"><h3>{L(url,label)}</h3><p>{e(desc)}</p></article>'for url,label,desc in data)
    defs=[
       (V1+"release-v1.0-candidate/docs/FORMAL-DEFINITION.ja.md",T("v1.0 形式定義","v1.0 formal definition (JA)")),
       (V1+"release-v1.0-candidate/docs/"+("METHOD-CATALOG.ja.md" if ja else "METHOD-CATALOG.md"),T("v1.0 個別手法カタログ","v1.0 method catalog")),
       (V11+"METHOD-CANDIDATES.ja.md",T("v1.1 演算候補","v1.1 method candidates (JA)")),
       (V11+"VALIDATION-LEVELS.ja.md",T("物理検証の段階","Physical-validation levels (JA)")),
       (V12+"README.ja.md",T("v1.2 追加演算の一覧","v1.2 extension catalog (JA)")),
       (V2+"docs/SEMANTIC-CONTRACTS.ja.md",T("v2 観測契約の詳細","v2 semantic contracts (JA)")),
       (V2+"docs/REFERENCES.md",T("先行研究","Prior research")),
       (V2+"demo/README.ja.md",T("ゲーム内聴覚判定デモ","Game hearing demo (JA)"))
    ]
    deflist=''.join(f'<li>{L(url,label)}</li>'for url,label in defs)
    verification=[
       (G+"/tree/v1.0-rc1/release-v1.0-candidate/results",T("v1 検証ログ","v1 verification records")),
       (V1+"release-v1.0-candidate/verify.py",T("v1 検証スクリプト","v1 verification script")),
       (G+"/tree/v2.0-research/research-v2.0/final-verification",T("v2 最終クリーン検証","v2 final clean verification")),
       (G+"/tree/v2.0-research/research-v2.0/comparison-v08",T("v2 性能比較と逆転例","v2 comparison and reversals")),
       (V2+"verify-v2.sh",T("v2 再現スクリプト","v2 reproduction script")),
       (V2+"docs/RELEASE-GATES.ja.md",T("公開判定","Release gates (JA)"))
    ]
    verifylist=''.join(f'<li>{L(url,label)}</li>'for url,label in verification)
    return f'''<!doctype html>
<html lang="{lang}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta name="description" content="{e(T("波共有幾何の公開研究、実験動画、図解・再現資料。","Published WSG research, experiment videos, illustrations and reproduction records."))}"><title>{e(title)}</title><link rel="stylesheet" href="site.css"><style>.hero-video video{{width:min(100%,740px);margin-inline:auto}}</style><script defer src="site.js"></script></head>
<body>
<header><div class="top">{L(G,"GitHub")} {L("index.en.html" if ja else "index.html","English" if ja else "日本語")}</div>
<h1>{e(title)}</h1><p class="subtitle">{e(T("同じ有限離散線形モデルの観測を、共有・保持・復元・近似誤差・計算費の観測契約で扱う研究枠組みです。v1.0 RC1と後続v2.0研究版を別々に公開しています。","A research framework for sharing, retaining, reconstructing and approximating observations of the same finite discrete linear model under explicit error and cost contracts. v1.0 RC1 and the additive v2.0 research edition remain separate."))}</p>
<nav aria-label="{e(T("ページ内目次","Page contents"))}">{navhtml}</nav></header>
<main>
<section id="videos"><h2>{e(T("実験動画","Experiment videos"))}</h2>
<div class="grid hero-video">{ripple}</div>
<h3 style="margin-top:20px">{e(T("固定生成映像の符号化比較","Fixed-generator encoding comparisons"))}</h3>
<p>{e(T("4秒・96フレーム・64×48、無音。64/256 kbpsはH.264エンコーダーの設定値。WSGの95Bイベントpacketは既知モデル・復号器が別に必要で、MP4のサイズや一般動画圧縮とは比較できません。","Four seconds, 96 frames, 64×48, silent. 64/256 kbps are H.264 encoder settings. WSG's 95-byte event packet requires a known model and decoder; it is not comparable to MP4 file size or general video compression."))}</p>
<div class="grid">{''.join(clips)}</div><p class="note">{e(T("実際の公開済み人工計算映像であり、海面の実写真・物理計測・実ゲーム実装ではありません。音声はありません。","These original published synthetic computations are not real water footage, empirical measurements or a game integration. No audio is present."))}</p></section>
<section id="guide"><h2>{e(T("図解：定義と適用範囲","Illustrated guide: definitions and scope"))}</h2><div class="grid">{images}</div><p class="links">{L("media/README.md",T("図の出典・再現手順","Figure sources and reproduction"))}</p></section>
<section id="versions"><h2>{e(T("公開版と定義","Published editions and definitions"))}</h2><div class="grid">{version}</div><h3 style="margin-top:18px">{e(T("詳細な定義へ直接","Direct links to detailed definitions"))}</h3><ul class="direct">{deflist}</ul></section>
<section id="evidence"><h2>{e(T("検証と限界","Evidence and limitations"))}</h2><div class="grid">
<article class="card"><h3>v1.0</h3><p>{e(T("固定コア：Lean 78命題宣言＋有限例3、Rust 55テスト・15工程。人工固定対称格子で計算回数32→4の例。全場・単発では逆転する場合があります。","Fixed core: 78 Lean theorem declarations + 3 finite examples; 55 Rust tests, 15 verification steps. A synthetic symmetric grid case reduces solves from 32 to 4. Full fields and single queries can reverse the advantage."))}</p></article>
<article class="card"><h3>v2.0</h3><p>{e(T("最終クリーン検証：Lean 322命題宣言、Rust debug/release各201テスト、独立有理数照合1,960値（非厳密756、全て保証内）、極限例7件安全拒否。","Final clean verification: 322 Lean theorem declarations, 201 Rust tests each in debug and release; 1,960 independent rational checks (756 non-exact, all enclosed); seven boundary-safe refusals."))}</p></article>
</div><p class="note">{e(T("新しい物理法則・一般的な高速化・災害予測・実音響・実時間性能を保証するものではありません。Leanは限定された抽象命題、独立査読はAI支援検査であり、専門家査読・機関保証ではありません。","No claim of a new physical law, universal acceleration, disaster forecasting, real acoustics or real-time performance. Lean checks limited abstract propositions. Independent reviews are AI-assisted, not external expert review or institutional endorsement."))}</p>
<ul class="direct">{verifylist}</ul></section>
<section id="reproduce"><h2>{e(T("再現手順と出典","Reproduction and attribution"))}</h2><p>{e(T("各公開版の手順に従い、Rust・Lean 4.19・Pythonで有限モデルを再現できます。Metal映像の再現はMac上の公開実験コードを参照。図解・動画は既存の成果物を使用し、性能を新規測定したものではありません。","Follow each published edition's procedures for finite-model reproduction with Rust, Lean 4.19 and Python. The original Metal experiment includes its macOS reproduction code. Figures and videos use recorded project artifacts, not newly measured performance."))}</p>
<div class="links">{L(V1+"release-v1.0-candidate/"+("README.ja.md" if ja else "README.md"),T("v1 再現","v1 reproduction"))} {L(V2+("README.ja.md" if ja else "README.md"),T("v2 再現","v2 reproduction"))} {L("videos/PROVENANCE.md",T("動画の出典・ハッシュ・形式","Video provenance, hashes and format"))} {L("videos/metadata.json",T("動画メタデータ","Video metadata"))} {L(G+"/blob/main/NOTICE.md",T("権利の範囲","License scope"))}</div></section>
</main><footer>{e(T("発案・方向付け：Sage (sejiseji) ／ AI支援の定式化・実装・検証。原著コード・文書・人工例はMIT、第三者資料は別途権利者の条件に従います。","Concept and direction: Sage (sejiseji). AI-assisted formulation, implementation and verification. Original code, documentation and synthetic examples are MIT licensed; third-party materials retain their respective rights."))} {L(G+"/blob/main/LICENSE","MIT")}</footer>
</body></html>'''
for ja,name in [(True,'index.html'),(False,'index.en.html')]:
    (D/name).write_text(page(ja))

# Presentation layer: preserve original figures, data and anchors.
from presentation import restyle_site
restyle_site(Path(__file__).resolve().parent)
