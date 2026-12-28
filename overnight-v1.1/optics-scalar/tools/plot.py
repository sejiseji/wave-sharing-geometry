#!/usr/bin/env python3
"""Produce a diagnostic SVG from the measured scalar traces, with no dependencies."""
import csv, math
from pathlib import Path
base=Path(__file__).resolve().parents[1]
trace={}
with (base/'results/trace.tsv').open() as f:
    for r in csv.DictReader(f,delimiter='\t'):
        trace.setdefault((r['wall'],r['scenario'],r['receiver']),[]).append(float(r['amplitude']))
parts=['<svg xmlns="http://www.w3.org/2000/svg" width="1080" height="1080" viewBox="0 0 1080 1080"><rect width="1080" height="1080" fill="#fafafa"/>']
def line(x1,y1,x2,y2,stroke='#c6c9ca',width=1,dash=None):
    parts.append(f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{stroke}" stroke-width="{width}"'+(f' stroke-dasharray="{dash}"' if dash else '')+'/>')
def text(x,y,s,sz=15,color='#263238',anchor='start',weight='normal'):
    parts.append(f'<text x="{x}" y="{y}" font-size="{sz}" fill="{color}" text-anchor="{anchor}" font-weight="{weight}" font-family="Arial, Hiragino Sans, sans-serif">{s}</text>')
def circle(x,y,r,c):
    parts.append(f'<circle cx="{x}" cy="{y}" r="{r}" fill="{c}"/>')
text(35,36,'Artificial scalar-wave aperture / interference',25,weight='bold')
text(35,61,'Dimensionless finite graph; not a physical optical intensity measurement.',14)
# A: coordinate layout
x0,y0,d=48,102,12
text(35,92,'A. Fixed geometry (31 × 21 vertices)',16,weight='bold')
for x in range(31): line(x0+x*d,y0,x0+x*d,y0+20*d,'#e0e3e4')
for y in range(21): line(x0,y0+y*d,x0+30*d,y0+y*d,'#e0e3e4')
wx=x0+14.5*d
for y in list(range(9))+list(range(12,21)):
    line(wx,y0+(y-.4)*d,wx,y0+(y+.4)*d,'#30383c',4)
for x,y in [(6,5),(6,15)]:
    circle(x0+x*d,y0+y*d,5,'#b73539')
for x,y in [(23,10),(23,4),(23,16),(19,7),(19,13),(27,10),(17,10)]:circle(x0+x*d,y0+y*d,4,'#156f92')
text(48,373,'● Sources A and B',13,'#b73539');text(192,373,'● Receivers',13,'#156f92')
text(48,395,'Opening: three crossing edges at y = 9, 10, 11',12)
# B/C panels from actual numerical results
def plot(title,x,y,w,h,series):
    text(x,y-10,title,16,weight='bold')
    low=min(min(v) for _,v,_ in series); high=max(max(v) for _,v,_ in series)
    m=max(abs(low),abs(high))*1.1 or 1
    left=x+58; top=y+9; ww=w-69; hh=h-54
    def X(t):return left+(ww*t/109)
    def Y(v):return top+hh/2-hh*v/(2*m)
    for t in [0,25,50,75,100,109]:
        line(X(t),top,X(t),top+hh,'#e3e6e6')
        text(X(t),top+hh+17,str(t),11,anchor='middle')
    for val in [-m,0,m]:
        line(left,Y(val),left+ww,Y(val),'#aaa' if val==0 else '#e3e6e6')
        text(left-6,Y(val)+4,f'{val:.3f}',11,anchor='end')
    text(left+ww,top+hh+32,'tick',11,anchor='end')
    for i,(label,v,color) in enumerate(series):
        points=' '.join(f'{X(t):.2f},{Y(a):.2f}' for t,a in enumerate(v))
        parts.append(f'<polyline fill="none" stroke="{color}" stroke-width="2.0" points="{points}"/>')
        line(x+10+i*135,top+hh+44,x+28+i*135,top+hh+44,color,2)
        text(x+32+i*135,top+hh+48,label,11)
plot('B. Centre: finite sinusoidal burst',450,99,598,330,[
    ('in phase',trace[('slit','burst-in','centre')],'#156f92'),
    ('opposite sign',trace[('slit','burst-anti','centre')],'#b73539'),
    ('half-period delay',trace[('slit','burst-half-delay','centre')],'#d28c12')])
plot('C. Pulse: off-axis receiver above slit',35,475,510,355,[
    ('open slit',trace[('slit','pulse-A','off-axis top')],'#156f92'),
    ('closed wall',trace[('closed','pulse-A','off-axis top')],'#b73539')])
plot('D. Opposite sign: mirror antisymmetry',570,475,478,355,[
    ('top',trace[('slit','burst-anti','off-axis top')],'#156f92'),
    ('bottom',trace[('slit','burst-anti','off-axis bottom')],'#d28c12')])
# E intensity conceptual results numerically normalized by single source:
text(35,887,'E. Centre: squared scalar sample sum, normalized to one source',16,weight='bold')
for i,(lab,v,c) in enumerate([('A alone',1,'#789aa6'),('A²+B² (wrong for coherent sum)',2,'#9e9e9e'),('in phase',4,'#156f92'),('opposite sign',0,'#b73539')]):
    xx=35+i*263
    text(xx,909,lab,12)
    line(xx,938,xx+220,938,'#dedede',14)
    line(xx,938,xx+220*v/4,938,c,14)
    text(xx,968,f'{v}×',17,c,weight='bold')
text(35,1024,'B–D: measured real scalar amplitudes; E: diagnostic proxy, not optical irradiance.',12)
parts.append('</svg>')
(base/'results/diagnostic.svg').write_text(''.join(parts))
