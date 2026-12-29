# Static SVG directly derived from hearing.csv. Not a game render/audio.
import csv,html
from collections import defaultdict
rows=defaultdict(list)
for r in csv.DictReader(open('results/hearing.csv')):
 if r['scenario']=='0':rows[int(r['epoch'])].append(r)
def tx(x,y,s,size=12,color='#233244',weight='normal'):
 return f'<text x="{x}" y="{y}" font-family="sans-serif" font-size="{size}" fill="{color}" font-weight="{weight}">{html.escape(str(s))}</text>'
out=['<svg xmlns="http://www.w3.org/2000/svg" width="1050" height="760" viewBox="0 0 1050 760">','<rect width="1050" height="760" fill="#ffffff"/>',tx(24,31,'Hearing mechanic: declared receiver sets, revealed online',22,weight='bold'),tx(24,53,'Toy lattice. Blue source; green hears; gray not heard; amber ring = coarsened certificate uncertain.',13)]
for t,rs in sorted(rows.items()):
 ox=24+(t%5)*204;oy=75+(t//5)*216;cell=26
 out.append(tx(ox,oy+12,f'epoch {t:02} | set {rs[0]["candidate"]} | {rs[0]["mode"]}',12,weight='bold'))
 out.append(tx(ox,oy+28,f'rank {rs[0]["rank"]}',11))
 gx=ox;gy=oy+37
 for j in range(5):
  for i in range(5):
   out.append(f'<rect x="{gx+i*cell}" y="{gy+j*cell}" width="{cell}" height="{cell}" fill="#f7fafc" stroke="#dbe2ea"/>')
 for j in [0,1,3,4]:out.append(f'<path d="M{gx+2*cell} {gy+j*cell}v{cell}" stroke="#28384a" stroke-width="4"/>')
 out.append(f'<rect x="{gx+9}" y="{gy+2*cell+9}" width="8" height="8" fill="#2774be"/>')
 for r in rs:
  x=gx+int(r['x'])*cell+cell/2;y=gy+int(r['y'])*cell+cell/2;fill='#15803d' if r['exact_class']=='hears' else '#7b8796';stroke='#d97706' if r['quantized_class']=='uncertain' else '#ffffff'
  out.append(f'<circle cx="{x}" cy="{y}" r="8" fill="{fill}" stroke="{stroke}" stroke-width="3"/>')
  out.append(tx(x-3,y+4,str(rs.index(r)+1),10,'#fff',weight='bold'))
 for k,r in enumerate(rs):out.append(tx(ox,oy+178+k*13,f'{k+1} {r["npc"]}: {float(r["decimal_amplitude"]):.3f}',10))
out.extend([tx(24,735,'3 scenarios × 15 epochs × 3 observers = 135 exact comparisons. Threshold = 3/16 in arbitrary toy units.',12),'</svg>'])
open('results/hearing-timeline.svg','w').write('\n'.join(out))
