#!/usr/bin/env python3
"""Independent VWS1 parser and persistent stencil replay; no Rust or candidate import.
No external data, writes only its own log, never changes source packet or pixels.
"""
from pathlib import Path
from dataclasses import dataclass
from struct import Struct,unpack_from,pack_into
from math import isfinite,floor
import hashlib,zlib
P=Path(__file__).resolve().parent.parent/'visual-encoding'/'results'
HEADER=Struct('<4s6HddB');EVENT=Struct('<HHh')
@dataclass(frozen=True)
class Clip:
    w:int;h:int;frames:int;fps:int;weight:float;scale:float;offset:int;sources:tuple;events:tuple

def parse(blob):
    if len(blob)<33:raise ValueError('short header')
    magic,w,h,t,fps,ns,ne,weight,scale,offset=HEADER.unpack_from(blob)
    if magic!=b'VWS1':raise ValueError('magic')
    if not(1<=w<=128 and 1<=h<=128 and 1<=t<=256 and 1<=fps<=60 and 1<=ns<=64 and ne<=4096):raise ValueError('bounds')
    if len(blob)!=HEADER.size+2*ns+EVENT.size*ne:raise ValueError('length')
    if not(isfinite(weight) and weight>0 and isfinite(scale) and scale>0):raise ValueError('parameters')
    ss=tuple(unpack_from('<H',blob,HEADER.size+2*i)[0] for i in range(ns))
    if len(set(ss))!=len(ss) or any(s>=w*h for s in ss):raise ValueError('source ids')
    es=tuple(EVENT.unpack_from(blob,HEADER.size+2*ns+EVENT.size*i) for i in range(ne))
    if any(s not in ss or d>=t for s,d,g in es):raise ValueError('event contract')
    # Core has a conservatively outward-rounded spectral bound. Our independent
    # parser uses a simple strict analytic bound sufficient for these fixtures.
    max_degree=min(2,w-1)+min(2,h-1)
    if not 2*max_degree*weight<4:raise ValueError('CFL')
    return Clip(w,h,t,fps,weight,scale,offset,ss,es)

def render(c):
    n=c.w*c.h;w=c.w
    # Explicit neighbors per row, no Rust graph or sharing. One full grid update/tick.
    neighbors=[]
    for i in range(n):
        x=i%w;y=i//w
        neighbors.append(tuple(j for ok,j in ((y>0,i-w),(x>0,i-1),(x+1<w,i+1),(y+1<c.h,i+w)) if ok))
    times=[[]for _ in range(c.frames)]
    for s,t,g in c.events:times[t].append((s,g/1024.))
    old=[0.]*n;u=[0.]*n;out=bytearray()
    for t in range(c.frames):
        nxt=[0.]*n
        for i in range(n):
            a=0.
            for j in neighbors[i]:a+=c.weight*(u[j]-u[i])
            nxt[i]=2*u[i]-old[i]+a
        for s,g in times[t]:nxt[s]+=g
        for v in nxt:
            x=c.offset+c.scale*v
            if not isfinite(v) or not isfinite(x):raise ValueError('nonfinite')
            out.append(max(0,min(255,floor(x+0.5))))
        old,u=u,nxt
    return bytes(out)

def mismatch(a,b):assert len(a)==len(b);return sum(x!=y for x,y in zip(a,b))
def sha(a):return hashlib.sha256(a).hexdigest()
def rejects(name,blob):
    try:parse(blob)
    except ValueError as e:print('PASS rejecting',name,':',e);return
    raise AssertionError(name+' unexpectedly accepted')
def mutate(blob,fmt,offset,value):
    b=bytearray(blob);pack_into(fmt,b,offset,value);return bytes(b)

def main():
    pkt=(P/'clip.vws').read_bytes();ref=(P/'reference.gray').read_bytes();shared=(P/'shared.gray').read_bytes();overlay=(P/'overlay.gray').read_bytes()
    assert HEADER.size==33 and EVENT.size==6; c=parse(pkt);assert len(pkt)==33+2*len(c.sources)+6*len(c.events)==95
    assert (c.w,c.h,c.frames,c.fps,len(c.sources),len(c.events))==(64,48,96,24,4,9)
    print('PASS header',HEADER.size,'bytes, sources',2*len(c.sources),'bytes, events',EVENT.size*len(c.events),'bytes:',len(pkt))
    out=render(c);assert out==ref==shared
    print('PASS independent persistent-stencil replay',len(out),'bytes, SHA256',sha(out))
    for (name,a) in [('reference',ref),('overlay',overlay)]:
        r=zlib.decompress((P/(name+'.event-residual.zlib')).read_bytes());assert len(r)==len(out)
        restored=bytes((x+y)&255 for x,y in zip(out,r));assert restored==a
        print('PASS exact independent residual restore',name,len(pkt)+(P/(name+'.event-residual.zlib')).stat().st_size,'bytes; mismatch before',mismatch(out,a))
    rejects('truncated',pkt[:-1]);rejects('extra appended byte',pkt+b'\0');rejects('unknown magic',b'VWS2'+pkt[4:]);rejects('fps zero',mutate(pkt,'<H',10,0));rejects('unknown source',mutate(pkt,'<H',41,0));rejects('delay=H',mutate(pkt,'<H',43,c.frames));rejects('duplicate source',mutate(pkt,'<H',35,c.sources[0]));rejects('NaN scale',mutate(pkt,'<d',24,float('nan')));rejects('unstable weight',mutate(pkt,'<d',16,4.))
    # Corruption can remain a syntactically valid VWS1 packet; no checksum.
    new_gain=mutate(pkt,'<h',45,c.events[0][2]+512);out2=render(parse(new_gain));n=mismatch(out,out2);assert n>0
    print('PASS negative: valid first gain mutation silently changes',n,'pixels, SHA256',sha(out2))
    new_fps=mutate(pkt,'<H',10,30);c2=parse(new_fps);out3=render(c2);assert out3==out and c2.fps!=c.fps
    print('PASS negative: fps mutation retains raster but changes duration',c.frames/c.fps,'->',c2.frames/c2.fps,'seconds')
    # External decoder/pixel-rule version is material to the bytes. Same packet
    # with a hypothetical decoder truncating instead of rounding is not the contract.
    # By changing the documented scale, a semantically valid packet causes a different clip.
    c3=parse(mutate(pkt,'<d',24,32.0));out4=render(c3);n=mismatch(out,out4);assert n>0
    print('PASS negative: model rendering parameter change affects',n,'pixels')
if __name__=='__main__':main()
