#!/usr/bin/env python3
import csv,math
from pathlib import Path
D=Path(__file__).resolve().parent/'results'
with (D/'frequency-response.tsv').open()as f: freq=list(csv.DictReader(f,delimiter='\t'))
with (D/'time-metrics.tsv').open()as f: tm={(r['signal'],r['method']):r for r in csv.DictReader(f,delimiter='\t')}
parts=['<svg xmlns="http://www.w3.org/2000/svg" width="1080" height="1080" viewBox="0 0 1080 1080"><rect width="1080" height="1080" fill="#fafafa"/>']
def text(x,y,s,sz=17,c='#263238',a='start',bold=False):
    parts.append(f'<text x="{x}" y="{y}" font-family="Arial,Hiragino Sans,sans-serif" font-size="{sz}" fill="{c}" font-weight="{"bold" if bold else "normal"}" text-anchor="{a}">{s}</text>')
def line(x1,y1,x2,y2,c='#d9dddd',w=1,dash=False):
    parts.append(f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{c}" stroke-width="{w}"'+(' stroke-dasharray="6 4"'if dash else '')+'/>')
text(30,42,'Audio correction under finite headroom',28,bold=True)
text(30,67,'Synthetic LTI response and test tones/noise; no measurement or listener test.',16)
text(30,110,'A. Frequency magnitude (same desired delay, target = 0 dB)',20,bold=True)
x0,y0=90,140;ww,hh=940,340
def X(f):return x0+ww*math.log(f/250)/math.log(8000/250)
def Y(v):return y0+hh*(5-v)/50
for f in [250,500,1000,1500,2000,4000,8000]:
    line(X(f),y0,X(f),y0+hh);text(X(f),y0+hh+20,str(f),13,a='middle')
for a in [-40,-30,-20,-10,0]:
    line(x0,Y(a),x0+ww,Y(a));text(x0-10,Y(a)+4,str(a),14,a='end')
text(x0,y0-7,'dB',13);text(x0+ww,y0+hh+39,'Hz',13,a='end')
series=[('uncorrected','uncorrected_combined_db','#7d8690'),('unlimited inverse','unlimited_combined_db','#bb5b51'),('regularized + boost cap','regularized_combined_db','#007f86')]
for i,(l,key,c) in enumerate(series):
    pts=' '.join(f"{X(float(r['frequency_Hz'])):.3f},{Y(float(r[key])):.3f}"for r in freq)
    parts.append(f'<polyline points="{pts}" fill="none" stroke="{c}" stroke-width="2.3"/>')
    xx=40+320*i;line(xx,540,xx+26,540,c,3);text(xx+35,546,l,14)
text(30,584,'B. Relative output error after amplifier clipping/headroom',20,bold=True)
labels=[('Uncorrected','uncorrected','#7d8690'),('Unlimited inverse (clipped)','unlimited-inverse','#bb5b51'),('Unlimited + headroom','unlimited-inverse+headroom','#b68038'),('Regularized + headroom','regularized+headroom','#007f86')]
for j,(sig,slab) in enumerate([('periodic-multitone','Multitone'),('seeded-band-noise','Band noise')]):
    xx=35+j*540
    text(xx,617,slab,17,bold=True)
    for i,(a,b,c)in enumerate(labels):
        y=650+i*52
        r=tm[sig,b];v=float(r['amp_clipped_target_relative_error'])
        text(xx,y,a,14)
        line(xx,y+15,xx+410,y+15,'#e0e3e5',12)
        line(xx,y+15,xx+410*v/1.6,y+15,c,12)
        text(xx+420,y+20,f'{v:.3f}',15,c,bold=True)
text(30,891,'C. The price of an exact inverse (synthetic normalized drive)',20,bold=True)
text(35,921,'Near-null needs +38.75 dB boost. Regularized boost is capped at +10 dB.',16)
text(35,949,'Unlimited inverse + headroom:  −20.9 dB level (tones), −12.5 dB (noise).',16,'#b68038')
text(35,977,'Regularized + headroom:  −0.43 dB level (tones), −3.58 dB (noise).',16,'#007f86')
text(30,1038,'Exact spectral nulls, device distortion, placement and acoustic limits require separate treatment.',14)
parts.append('</svg>')
(D/'diagnostic.svg').write_text(''.join(parts))
