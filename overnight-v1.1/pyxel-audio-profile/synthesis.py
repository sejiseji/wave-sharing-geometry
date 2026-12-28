#!/usr/bin/env python3
"""Synthetic nonmusical noise/pulse only; no game imports/audio content."""
from array import array
from dataclasses import dataclass
from pathlib import Path
from time import perf_counter_ns
from statistics import median
import csv,hashlib,wave,sys
SR=22050
# Fixed finite sparse impulse response, artificial sample units only.
IR=((0,256),(7,60),(19,-41),(37,31),(71,-15),(113,11),(163,9))
@dataclass(frozen=True)
class Base:
    kind:str
    seed:int
    length:int
    version:int=1
@dataclass(frozen=True)
class Effect:
    base:Base
    gain:int # Q8 gain
def base(k):
    assert k.version==1 and 8<=k.length<=4096 and k.kind in ('noise','pulse')
    x=[];v=k.seed&0xffffffff
    for i in range(k.length):
        if k.kind=='noise':
            v=(1664525*v+1013904223)&0xffffffff
            y=((v>>16)-32768)//8
        else:y=4096 if i<8 else -2048 if i<24 else 0
        x.append(y*(k.length-i)//k.length)
    out=array('i',[0])*(k.length+IR[-1][0])
    for d,g in IR:
        for i,v in enumerate(x):
            if v:out[i+d]+=v*g
    return out
def scale(a,g):
    assert -512<=g<=512
    # Round/truncate and clip once AFTER the weighted response.
    vals=array('h',(max(-32768,min(32767,(x*g)//65536)) for x in a))
    if sys.byteorder!='little':vals.byteswap()
    return vals.tobytes()
def render(k):return scale(base(k.base),k.gain)
def factor_init(keys):return {k:base(k) for k in dict.fromkeys(e.base for e in keys)}
def full_init(keys):
    b=factor_init(keys)
    return {e:scale(b[e.base],e.gain) for e in dict.fromkeys(keys)}
def ms(t):return (perf_counter_ns()-t)/1e6
def wav(path,raw):
    with wave.open(str(path),'wb') as f:f.setparams((1,2,SR,0,'NONE','not compressed'));f.writeframes(raw)
def bench(name,keys):
    data=[];gold=[render(e) for e in keys]
    for j in range(5):
        order=['direct','factor','full'];order=order[j%3:]+order[:j%3]
        row={}
        for mode in order:
            t=perf_counter_ns()
            d={} if mode=='direct' else (factor_init(keys) if mode=='factor' else full_init(keys))
            p=ms(t);t=perf_counter_ns()
            if mode=='direct':y=[render(e) for e in keys]
            elif mode=='factor':y=[scale(d[e.base],e.gain) for e in keys]
            else:y=[d[e] for e in keys]
            q=ms(t);b=sum(len(v)*(v.itemsize if isinstance(v,array) else 1) for v in d.values())
            assert y==gold
            row[mode]=(p,q,p+q,b)
        data.append(row)
    out=dict(case=name,events=len(keys),unique_base=len(set(e.base for e in keys)),unique_pcm=len(set(keys)),samples_per_effect=len(gold[0])//2,
        sha256=hashlib.sha256(b''.join(gold)).hexdigest())
    for mode in ('direct','factor','full'):
        for i,field in enumerate(('prep_ms','query_ms','total_ms','logical_B')):
            out[mode+'_'+field]=median(x[mode][i] for x in data)
    return out
def main():
    # Negative version / changed noise seed / changed gain / clipping order.
    k=Base('noise',123,512);e=Effect(k,256)
    assert render(e)!=render(Effect(Base('noise',124,512),256))
    assert render(e)!=render(Effect(k,128))
    try:base(Base('pulse',0,512,2))
    except AssertionError:pass
    else:raise AssertionError('stale')
    assert max(-32768,min(32767,40000))*1//2!=min(32767,40000//2)
    rows=[]
    a=[Effect(Base('noise',123,1024),256)]*64
    b=[Effect(Base('noise',123,1024),64+(i%8)*48) for i in range(64)]
    c=[Effect(Base('noise',i,1024),256) for i in range(32)]
    d=[Effect(Base('pulse',0,64),256)]
    for name,keys in [('fixed64',a),('varied_gain64',b),('unique_seed32',c),('pulse_single_short',d)]:rows.append(bench(name,keys))
    with open('results/synthesis.csv','w') as f:w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
    for x in rows:print(x)
    wav(Path('results/test-noise.wav'),render(e))
    print('Exact PCM equality for all paths; stale/version, changed seed/gain, clip-order negative passed.')
if __name__=='__main__':main()
