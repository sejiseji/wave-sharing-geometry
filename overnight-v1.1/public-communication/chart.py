import csv
from pathlib import Path
from xml.sax.saxutils import escape
src=Path(__file__).resolve().parents[2]/'release-v1.0-candidate/wsg-water-benchmark/results/summary.csv'
rows=list(csv.DictReader(src.open()))
def select(case,query,strategy):
 for r in rows:
  if r['case']==case and int(r['expected_queries'])==query and r['requested_strategy']==strategy:
   return float(r['total_ms_median'])
 raise ValueError((case,query,strategy))
bay_direct=select('Bay',32,'Direct');bay_composed=select('Bay',32,'Composed')
full_direct=select('BayFull',8,'Direct');full_composed=select('BayFull',8,'Composed')
image=[]
def add(s):image.append(s)
def text(x,y,txt,size=24,fill="#d9e2ec",weight="400"):
 add(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" fill="{fill}">{escape(txt)}</text>')
def rect(x,y,w,h,fill,rx=3):add(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" fill="{fill}"/>')
def bar(x,y,ms,scale,fill,label):
 text(x,y-9,label,21)
 rect(x,y,ms*scale,40,fill)
 text(x+ms*scale+12,y+28,f"{ms:.2f} ms",24,"#f5f8fb","600")
add('<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="720" viewBox="0 0 1280 720">')
rect(0,0,1280,720,"#111b27",0)
add('<g font-family="Arial, Helvetica, sans-serif">')
text(56,66,"Wave-Sharing Geometry",44,"#f7f9fb","700")
text(56,104,"CQWS • artificial linear shallow-water benchmark",26,"#b7c7d8")
text(56,155,"Sparse observations",30,"#f7f9fb","700")
text(56,185,"16 sources × 4 receivers · 32 queries · 180 time steps",22,"#b7c7d8")
bar(60,225,bay_direct,40,"#677e96","Direct")
bar(60,321,bay_composed,40,"#38c6b4","Composed")
text(1050,310,f"{bay_direct/bay_composed:.1f}×",48,"#38c6b4","700")
text(1052,340,"faster here",21,"#b7c7d8")
add('<path d="M56 392 H1224" stroke="#34465a" stroke-width="1.5"/>')
text(56,434,"Full-field counterexample",30,"#f7f9fb","700")
text(56,466,"2 sources × 1,124 receivers · 8 queries",22,"#b7c7d8")
bar(60,503,full_direct,40,"#677e96","Direct")
bar(60,590,full_composed,40,"#d9a25d","Composed")
text(485,541,"Direct wins",29,"#d9a25d","700")
text(485,575,"Auto correctly selects direct calculation in this case.",22,"#d9e2ec")
text(56,680,"Median of six runs · Apple M4 Pro · prepare + queries · same discrete model",20,"#b7c7d8")
text(56,706,"Research prototype · not a hazard prediction or operational warning system",19,"#b7c7d8")
add('</g></svg>')
Path('WSG-benchmark-summary.svg').write_text('\n'.join(image))
print(bay_direct,bay_composed,full_direct,full_composed)
