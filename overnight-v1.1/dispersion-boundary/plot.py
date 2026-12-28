#!/usr/bin/env python3
"""SVG diagnostic from the independently verified formulas and result TSV."""
import csv
from pathlib import Path
from check import exact,bouss,pade,core
D=Path(__file__).resolve().parent/'results'
parts=['<svg xmlns="http://www.w3.org/2000/svg" width="1080" height="1080" viewBox="0 0 1080 1080"><rect width="1080" height="1080" fill="#fafafa"/>']
def text(x,y,t,s=17,c='#263238',a='start',bold=False):
    parts.append(f'<text x="{x}" y="{y}" font-family="Arial,Hiragino Sans,sans-serif" font-size="{s}" fill="{c}" text-anchor="{a}" font-weight="{"bold" if bold else "normal"}">{t}</text>')
def line(x1,y1,x2,y2,c='#d5d9db',w=1,dash=False):
    parts.append(f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{c}" stroke-width="{w}"'+(' stroke-dasharray="6 5"' if dash else '')+'/>')
text(38,45,'Dispersion and certified zero support',29,bold=True)
text(38,72,'Artificial 1D periodic comparison. Not a real-water prediction.',16)
# Chart A
text(38,115,'A. Normalized phase speed versus depth × wavenumber',21,bold=True)
x0,y0=105,145;ww,hh=920,320
def X(q):return x0+ww*q/4
def Y(v):return y0+hh*(1.04-v)/.64
for q in [0,1,2,3,4]:
    line(X(q),y0,X(q),y0+hh);text(X(q),y0+hh+22,str(q),14,a='middle')
for v in [.4,.5,.6,.7,.8,.9,1.]:
    line(x0,Y(v),x0+ww,Y(v));text(x0-12,Y(v)+5,f'{v:.1f}',14,a='end')
line(X(1.8),y0,X(1.8),y0+hh,'#8a9297',1,True)
text(X(1.8),y0+hh+43,'kd = 1.8',14,a='middle')
text(x0+ww,y0+hh+43,'kd',14,a='end')
text(x0,y0-8,'c/√gd',14)
series=[('exact linear',exact,'#30373a',False),('shallow',lambda q:1.,'#808080',True),('Padé',pade,'#007b93',False),('classic rational',bouss,'#cf8c16',False),('v1.0 β=1/8',lambda q:core(q,.125,.5,.125),'#9b4164',True)]
for j,(label,fn,col,dash) in enumerate(series):
    pts=' '.join(f'{X(i/100):.3f},{Y(fn(i/100)):.3f}' for i in range(401))
    parts.append(f'<polyline points="{pts}" fill="none" stroke="{col}" stroke-width="2.5"'+(' stroke-dasharray="7 4"' if dash else '')+'/>')
    x=42+j*207;line(x,530,x+24,530,col,3,dash);text(x+31,535,label,14)
text(39,564,'v1.0 grid: Δx/d=1/8, Courant=.5. β=0 nearly overlaps its curve.',14)
# B: representative gap
text(38,611,'B. At kd = 1.8: phase-speed error versus exact theory',21,bold=True)
for j,(name,fn,col) in enumerate([('Shallow',lambda q:1.,'#808080'),('v1.0 β=0',lambda q:core(q,.125,.5,0),'#9b4164'),('v1.0 β=1/8',lambda q:core(q,.125,.5,.125),'#9b4164'),('Classic rational',bouss,'#cf8c16'),('Padé',pade,'#007b93')]):
    val=100*(fn(1.8)/exact(1.8)-1); y=644+j*37;xz=405
    text(40,y+6,name,16)
    line(310,y,980,y,'#e0e3e3',13)
    line(xz,y,xz+13.0*val,y,col,13)
    text(1040,y+6,f'{val:+.3f}%',16,col,'end',True)
line(405,631,405,805,'#485056',1)
# C: support counterexample
text(38,861,'C. One tick, graph distance 4: exact-zero compression fails',21,bold=True)
r=list(csv.DictReader((D/'support-counterexample.tsv').open(),delimiter='\t'))[4]
for j,(name,value,label,col) in enumerate([('Local v1.0',0.,'0 (exact)','#808080'),('Padé rational',float(r['pade_q_at_t1_float']),'50/25623 ≈ +0.001951','#007b93'),('Fourier gravity-wave mode',float(r['spectral_q_at_t1_float']),'-0.009319 (numeric)','#9b4164')]):
    y=902+j*38;text(40,y+6,name,15)
    line(305,y,800,y,'#e0e3e3',13);line(610,y,610+30000*value,y,col,13)
    text(1040,y+6,label,15,col,'end',True)
line(610,889,610,993,'#485056')
text(38,1050,'This is a discrete operator-support counterexample, not a statement about a physical wavefront.',14)
parts.append('</svg>')
(D/'diagnostic.svg').write_text(''.join(parts))
