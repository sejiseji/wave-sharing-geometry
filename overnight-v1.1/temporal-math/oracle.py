#!/usr/bin/env python3
"""Exact, independent direct-forcing vs template-cache finite graph checks."""
from fractions import Fraction as F
from collections import deque
import random
from pathlib import Path
import json

def operator(w,b):
    N=len(w)
    L=[[w[i][j]-F(i==j)*sum(w[i]) for j in range(N)] for i in range(N)]
    L2=[[sum(L[i][k]*L[k][j] for k in range(N)) for j in range(N)] for i in range(N)]
    lam=2*max(map(sum,w))
    assert lam+b*lam**2<4
    return [[2*F(i==j)+L[i][j]-b*L2[i][j] for j in range(N)] for i in range(N)]

def exact_force(Q,H,events):
    # Independent observation construction uses forcing time buckets and
    # matrix recurrence, no impulse response or representative lookups.
    N=len(Q)
    f=[[F(0)]*N for _ in range(H)]
    for s,d,g,h in events:
        for i,x in enumerate(h):
            if d+i<H: f[d+i][s]+=g*x
    prev,cur=[F(0)]*N,[F(0)]*N
    obs=[]
    for t in range(H):
        nxt=[sum(Q[i][j]*cur[j] for j in range(N))-prev[i]+f[t][i] for i in range(N)]
        obs.append(nxt)
        prev,cur=cur,nxt
    return obs

def dist(w,s,r):
    seen={s:0}; queue=deque([s])
    while queue:
        x=queue.popleft()
        if x==r:return seen[x]
        for y in range(len(w)):
            if w[x][y]>0 and y not in seen:
                seen[y]=seen[x]+1; queue.append(y)
    return None

def first(h):
    return next((i for i,x in enumerate(h) if x),len(h))

def run(case,rng):
    N=3+case%6
    H=6+case%11
    b=[F(0),F(1,4),F(1,2)][case%3]
    w=[[F(0)]*N for _ in range(N)]
    for i in range(N-1):
        if case%4==0 and i==N//2-1: continue # disconnected
        w[i][i+1]=w[i+1][i]=F(1+case%4,20)
    if case%4==1:
        w[0][-1]=w[-1][0]=F(1+case%4,20) # cycle
    Q=operator(w,b)
    rho=1 if not b else 2
    hs=[(F(0),F(0),F(3,4),F(-1,3),F(1,8)),
        (F(0),F(0),F(3,4),F(-1,3),F(1,7)), # same prefix, different actual waveform
        (F(0),)*H,
        (F(0),)*(H+1)+(F(1),),
        (F(1,2),F(-1,2)),
        (F(-7,9),)]
    events=[]
    for _ in range(11):
        events.append((rng.randrange(N),rng.randrange(H+2),
                       F(rng.randrange(-3,4),3),rng.choice(hs)))
    # Independent, identical templates, different starts and gains.
    events.extend([(0,0,F(1),hs[0]),(N-1,1,F(2,3),hs[0]),
                   (0,2,F(-1,4),hs[0]), (0,0,F(1),hs[1])])
    # Explicit exact cancellation, ensuring multiplicity isn't merged away.
    events.extend([(0,0,F(1),hs[4]),(0,0,F(-1),hs[4])])
    impulses=[exact_force(Q,H,[(s,0,F(1),(F(1),))]) for s in range(N)]
    templates={}
    checks=zeros=0
    def lookup(s,r,h):
        nonlocal checks,zeros
        # Symmetry of Q certified exactly: reciprocity is the only quotient
        # applied here. Distinct waveform values (not labels/shape category)
        # remain distinct despite same prefix or first nonzero offset.
        assert all(Q[i][j]==Q[j][i] for i in range(N) for j in range(N))
        p=tuple(sorted((s,r)))
        key=(p,h)
        if key not in templates:
            ss,rr=p
            K=[row[rr] for row in impulses[ss]]
            d=dist(w,ss,rr)
            a=H if d is None else min(H,(d+rho-1)//rho)
            assert all(x==0 for x in K[:a])
            hb=first(h) if any(h) else H
            cutoff=min(H,a+hb)
            v=[sum((h[j]*K[t-j] for j in range(min(len(h),t+1))),F(0))
               for t in range(H)]
            assert all(x==0 for x in v[:cutoff])
            # Exact zero-prefix cache, independent of cancellation after cutoff.
            suffix=v[cutoff:]
            assert len(suffix)==H-cutoff
            templates[key]=(cutoff,suffix)
            zeros+=cutoff
            checks+=H
        return templates[key]
    def cached(s,r,h,t):
        if t<0:return F(0)
        assert t<H
        a,suffix=lookup(s,r,h)
        return F(0) if t<a else suffix[t-a]
    out=exact_force(Q,H,events)
    for t in range(H):
        for r in range(N):
            assert out[t][r]==sum(g*cached(s,r,h,t-d) for s,d,g,h in events)
    # A shorter cache of H' cannot be read outside its own horizon. Prefix
    # equality and suppression of pulses at or past H' do hold inside H'.
    h2=H//2
    short=exact_force(Q,h2,[(s,d,g,h[:h2]) for s,d,g,h in events])
    assert short==out[:h2]
    # Negative key alias: same leading zeros and values through t=3, but
    # later response differs (self response includes K(0)=1).
    assert hs[0]!=hs[1]
    if H>4:
        assert cached(0,0,hs[0],4)!=cached(0,0,hs[1],4)
    # No source can be removed just because the shape is identical:
    # separate source/arrival and multiplicity are preserved.
    solo=exact_force(Q,H,[(0,0,F(1),(F(1),))])
    twice=exact_force(Q,H,[(0,0,F(1),(F(1),))]*2)
    assert all(twice[t][r]==2*solo[t][r] for t in range(H) for r in range(N))
    return dict(graph=N,horizon=H,beta=str(b),events=len(events),
                observation_checks=H*N,template_checks=checks,
                certified_zero_samples=zeros,cache_entries=len(templates),
                coefficient_payload=sum(len(v[1]) for v in templates.values()))

def main():
    rng=random.Random(20261229)
    rows=[run(i,rng) for i in range(36)]
    print('exact rational independent checks: 36 cases passed')
    for k in ['observation_checks','template_checks','certified_zero_samples','cache_entries','coefficient_payload']:
        print(k,sum(r[k] for r in rows))
    print('36 horizon truncation, waveform key distinction, and multiplicity cases passed')
    Path('results/oracle.json').write_text(json.dumps(rows,indent=2)+'\n')

if __name__=='__main__':main()
