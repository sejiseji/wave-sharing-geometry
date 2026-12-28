#!/usr/bin/env python3
"""Exact rational variable-edge direct recurrence vs fixed reference correction sources."""
from fractions import Fraction as F
from random import Random
import json
from pathlib import Path

def qmat(W):
    return [[2*F(i==j)+W[i][j]-(sum(W[i]) if i==j else 0)
             for j in range(len(W))] for i in range(len(W))]

def next_state(Q,cur,prev,forcing):
    return [sum(a*b for a,b in zip(row,cur))-prev[i]+forcing[i] for i,row in enumerate(Q)]

def direct(W, schedule, f, H):
    n=len(W); prev=[F(0)]*n; cur=[F(0)]*n; out=[]
    for t in range(H):
        if t==0:nxt=f[t][:]
        else:
            w=[r[:] for r in W]
            for (a,b),dw in schedule[t-1].items():w[a][b]+=dw;w[b][a]+=dw
            assert all(x>=0 for row in w for x in row)
            assert 2*max(map(sum,w))<4
            nxt=next_state(qmat(w),cur,prev,f[t])
        out.append(nxt)
        prev,cur=cur,nxt
    return out

def correction(W,schedule,f,H,sources,readers,endpoints,mode='correct'):
    n=len(W); Q0=qmat(W)
    # Only cache read points: requested receivers plus all candidate
    # endpoints. Only physical forcing sources + candidate endpoints.
    src=sorted(set(sources)|set(endpoints)); read=sorted(set(readers)|set(endpoints))
    cache={}
    for s in src:
        impulse=[[F(i==s) if t==0 else F(0) for i in range(n)] for t in range(H)]
        ir=direct(W,[{} for _ in range(H)],impulse,H)
        for r in read:cache[s,r]=[row[r] for row in ir]
    history=[]; output=[]; modifications=0
    def sampled(t, r):
        return sum(g*cache[s,r][t-d] for s,d,g in history if d<=t)
    for t in range(H):
        for s in sources:
            if f[t][s]:history.append((s,t,f[t][s]))
        if t>0:
            changes=schedule[t-1].copy()
            if mode=='incremental' and t>1:
                # WRONG: previous-step changes instead of fixed-base changes.
                for e,w in schedule[t-2].items():changes[e]=changes.get(e,F(0))-w
            for (a,b),dw in changes.items():
                # WRONG modes used only for explicit negative witness.
                if mode=='early':
                    ub,ua=sampled(t,b),sampled(t,a)
                elif mode=='baseline':
                    ub=sum(f[d][s]*cache[s,b][t-1-d] for s in sources for d in range(t))
                    ua=sum(f[d][s]*cache[s,a][t-1-d] for s in sources for d in range(t))
                else:
                    # Reconstructed prior state, frozen while assembling all
                    # current correction sources. Newly appended time t
                    # events are excluded by d<=t-1.
                    ub,ua=sampled(t-1,b),sampled(t-1,a)
                g=dw*(ub-ua)
                if g:
                    history.append((a,t,g));history.append((b,t,-g));modifications+=2
        output.append([sampled(t,r) for r in readers])
    return output,len(cache)*H,modifications

def run(i,rng):
    n=4+i%5;H=8+i%8
    W=[[F(0)]*n for _ in range(n)]
    for a in range(n-1):
        if i%3==0 and a==n//2-1:continue # reference disconnected
        W[a][a+1]=W[a+1][a]=F(1,8)
    edges=[(n//2-1,n//2),(0,1),(n-2,n-1)]
    endpoints={x for e in edges for x in e}
    sources=[0,n-1]
    readers=[n-1,1]
    schedule=[]
    for t in range(H):
        row={}
        for j,(a,b) in enumerate(edges):
            if (i+j+t//(j+2))%3==0:row[a,b]=-W[a][b] # close
            elif (i+j+t//(j+2))%3==1:row[a,b]=F(1,12) # open or strengthen
        schedule.append(row)
    f=[[F(0)]*n for _ in range(H)]
    f[0][0]=F(1)
    for t in range(1,H):
        for s in sources:f[t][s]=F(rng.choice([0,0,1,-2]),7)
    d=direct(W,schedule,f,H)
    out,stored,mods=correction(W,schedule,f,H,sources,readers,endpoints)
    assert out==[[row[r] for r in readers] for row in d]
    # Full-field query must also agree, not just chosen probes.
    full,_,_=correction(W,schedule,f,H,sources,list(range(n)),endpoints)
    assert full==d
    return dict(n=n,H=H,probe_checks=H*len(readers),full_checks=H*n,
                cache_coefficients=stored,nonzero_corrections=mods)

def negatives():
    N=3; H=7
    W=[[F(0)]*N for _ in range(N)]
    W[0][1]=W[1][0]=F(1,4)
    # The 1--2 edge did not exist in the reference model: only dynamic
    # edge corrections transmit state into isolated reference component 2.
    schedule=[{(1,2):F(1,4)} for _ in range(H)]
    f=[[F(0)]*N for _ in range(H)]; f[0][0]=F(1)
    d=direct(W,schedule,f,H)
    correct,_,_=correction(W,schedule,f,H,[0],[2],{1,2})
    assert correct==[[row[2]] for row in d]
    assert correct[0]==[0] and correct[1]==[0] and correct[2]==[F(1,16)]
    # Changed edge persists, wrong incremental approach stops patching.
    # Baseline-only endpoint feedback and t+1-sampling also incorrect.
    witness={}
    for mode in ('incremental','baseline','early'):
        got,_,_=correction(W,schedule,f,H,[0],[2],{1,2},mode)
        bad=next(t for t in range(H) if got[t]!=correct[t])
        witness[mode]={'time':bad,'correct':str(correct[bad][0]),'wrong':str(got[bad][0])}
    # Ref component disconnection is not an exclusion for the dynamic
    # observation: dropping endpoints as correction sources gives a false zero.
    base=direct(W,[{}]*H,f,H)
    assert all(not row[2] for row in base) and any(row[2] for row in d)
    witness['ignore_dynamic_endpoints']={'time':2,'correct':str(d[2][2]),'wrong':'0'}
    # Time-varying response itself need not be reciprocal. First open
    # 0--1, then 1--2. Each frozen Q is symmetric nevertheless.
    W0=[[F(0)]*3 for _ in range(3)]
    sc=[{(0,1):F(1,4)},{(1,2):F(1,4)},{}]
    fwd=[[F(i==0) if t==0 else F(0) for i in range(3)] for t in range(3)]
    bwd=[[F(i==2) if t==0 else F(0) for i in range(3)] for t in range(3)]
    assert direct(W0,sc,fwd,3)[2][2]==F(1,16)
    assert direct(W0,sc,bwd,3)[2][0]==0
    witness['dynamic_reciprocity']={'forward':'1/16','reverse':'0'}
    # Stable eigenvalue bounds of frozen matrices do NOT imply stability of
    # arbitrary repeated switching. For difference mode of two vertices,
    # transition trace of period [q0,q1,q2] is q0*q1*q2-q0-q1-q2.
    q=[F(7,4),F(7,4),F(1,4)]
    trace=q[0]*q[1]*q[2]-sum(q)
    assert all(abs(x)<2 for x in q) and trace==F(-191,64) and abs(trace)>2
    witness['switched_stability']={'trace':str(trace),'determinant':'1'}
    return witness

def main():
    rng=Random(20261229);rows=[run(i,rng) for i in range(24)];w=negatives()
    print('24 variable-edge cases passed')
    for k in ('probe_checks','full_checks','cache_coefficients','nonzero_corrections'):
        print(k,sum(r[k] for r in rows))
    print('negative witnesses',json.dumps(w,sort_keys=True))
    Path('results/oracle.json').write_text(json.dumps({'cases':rows,'witness':w},indent=2)+'\n')
if __name__=='__main__':main()
