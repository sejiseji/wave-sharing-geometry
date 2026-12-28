#!/usr/bin/env python3
"""Visualize actual worst-change palette frames; no image assets or dependencies."""
import json,sys
from pathlib import Path
root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root))
from analyze import NX,NY,COLORS
D=root/'results'
summ=json.loads((D/'summary.json').read_text())
worst=json.loads((D/'worst-frame.json').read_text())
parts=['<svg xmlns="http://www.w3.org/2000/svg" width="1080" height="1080" viewBox="0 0 1080 1080"><rect width="1080" height="1080" fill="#fafafa"/>']
def text(x,y,s,sz=16,c='#263238',a='start',bold=False):
    parts.append(f'<text x="{x}" y="{y}" font-size="{sz}" font-family="Arial,Hiragino Sans,sans-serif" fill="{c}" text-anchor="{a}" font-weight="{"bold" if bold else "normal"}">{s}</text>')
def rgb(a):return '#%02x%02x%02x'%a
def image(x,y,data,colors,sc=3.75):
    # Run-length rows preserve exact pixel colours and avoid smoothing.
    parts.append(f'<g shape-rendering="crispEdges">')
    for yy in range(NY):
        j=0
        while j<NX:
            v=data[yy*NX+j];end=j+1
            while end<NX and data[yy*NX+end]==v:end+=1
            parts.append(f'<rect x="{x+j*sc}" y="{y+yy*sc}" width="{(end-j)*sc}" height="{sc}" fill="{colors[v]}"/>')
            j=end
    parts.append('</g>')
def line(x1,y1,x2,y2,c='#cbd2d3',w=1):
    parts.append(f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{c}" stroke-width="{w}"/>')
text(30,40,'Small wave-height error, visible palette changes',28,bold=True)
text(30,67,'Artificial periodic graph + synthetic specular shader. Not a game screenshot.',15)
xs=[30,290,550,810]
for j,lab in enumerate(['Reference','Approximation','Changed indices','Safe certificate']):
    text(xs[j],111,lab,18,bold=True)
for i,(s,w) in enumerate(zip(summ,worst)):
    y=150+i*247;title='Removed small spatial mode (rank-1)' if i==0 else 'Rounded height (step 2^-12)'
    text(30,y-5,title,19,bold=True)
    text(1050,y-5,f"worst frame {w['t']}, {w['changed']}/{NX*NY} changed",15,a='end')
    image(xs[0],y+10,w['reference'],[rgb(c)for c in COLORS])
    image(xs[1],y+10,w['approx'],[rgb(c)for c in COLORS])
    image(xs[2],y+10,w['different'],['#e5e7e7','#ce463e'])
    image(xs[3],y+10,w['certified'],['#d5d8d8','#11795c'])
    text(30,y+156,f"Max height error {s['height_max']:.6f}; max scalar shading error {s['intensity_max']:.3f}.",15)
    text(30,y+181,f"Across all 40 frames: {s['changed_pct']:.2f}% changed, {s['certified_interval_pct']:.2f}% certified; fallback mismatches 0.",15)
    line(30,y+202,1050,y+202)
text(550,650,'■ changed',13,'#ce463e')
text(810,650,'■ safe',13,'#11795c');text(896,650,'■ exact fallback',13,'#777f80')
text(30,697,'Temporal transition mismatches over 39 consecutive frame pairs',20,bold=True)
for j,(lab,key,col) in enumerate([('Added transitions','extra_transitions','#ce463e'),('Missing transitions','missing_transitions','#836c4d')]):
    text(30,720+j*99,lab,17,bold=True)
    for i,s in enumerate(summ):
        y=743+j*99+i*30;v=s[key]
        text(30,y+5,['rank-1','rounded'][i],14);line(155,y,805,y,'#e2e5e5',12)
        line(155,y,155+650*v/7000,y,col,12);text(830,y+5,str(v),16,col,bold=True)
text(30,962,'Palette certificates check whether the entire shading interval lies in one bin.',17)
text(30,988,'For other lighting, reflections, occlusion or pixel snapping, certify the corresponding boundaries.',14)
text(30,1039,'Worst frames shown above are diagnostic selections, not representative of every frame.',13)
parts.append('</svg>')
(D/'diagnostic.svg').write_text(''.join(parts))
