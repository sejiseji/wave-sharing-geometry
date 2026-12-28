#!/usr/bin/env python3
"""Conservative temporal dependency masks vs exact rational recurrence."""
from fractions import Fraction as F
from random import Random
from pathlib import Path
import json

def simulate(n,H,schedule,forcing):
    U=[];masks=[];union_masks=[];prev=[F(0)]*n;cur=[F(0)]*n
    old=set();mask=set();un_old=set();un_mask=set()
    union=set().union(*(set(e for e,w in tick.items() if w) for tick in schedule))
    for t in range(H):
        fs={i for i,v in enumerate(forcing[t]) if v}
        if t==0:
            new=forcing[t][:]
            nm=fs;un_new=fs
        else:
            weights=schedule[t-1]
            pairs=[e for e,w in weights.items() if w]
            def nbrs(pairs,m):
                return {a for a,b in pairs if b in m}|{b for a,b in pairs if a in m}
            nm=mask|old|nbrs(pairs,mask)|fs
            un_new=un_mask|un_old|nbrs(union,un_mask)|fs
            assert nm<=un_new
            # Direct difference formula independent of mask propagation
            new=[2*cur[i]-prev[i]+forcing[t][i] for i in range(n)]
            for (a,b),w in weights.items():
                g=w*(cur[b]-cur[a])
                new[a]+=g;new[b]-=g
        assert all(new[i]==0 for i in range(n) if i not in nm)
        assert mask<=nm
        U.append(new);masks.append(nm);union_masks.append(un_new)
        cur,prev=new,cur;old,mask=mask,nm;un_old,un_mask=un_mask,un_new
    return U,masks,union_masks

def case(i,rng):
    n=4+i%6;H=7+i%10
    edges=[(a,a+1) for a in range(n-1)]
    if i%3==1:edges.append((0,n-1))
    schedule=[]
    for t in range(H-1):
        weights={e:F(rng.choice([0,0,0,0,1,2,3]),16) for e in edges}
        schedule.append(weights)
    f=[[F(0)]*n for _ in range(H)]
    f[0][0]=F(1)
    for t in range(1,H):
        if (t+i)%4==0:f[t][rng.randrange(n)]=F(rng.choice([1,-1]),3)
    out,masks,union=simulate(n,H,schedule,f)
    return {'samples':H*n,'certified_zero':sum(n-len(m) for m in masks),
            'union_zero':sum(n-len(m) for m in union),
            'nonzero':sum(bool(v) for row in out for v in row),
            'conservative_but_zero':sum(out[t][r]==0 for t,m in enumerate(masks) for r in m)}

def negatives():
    n=3;H=4;f=[[F(0)]*n for _ in range(H)];f[0][0]=F(1)
    # Base topology empty: state arrives after opening successive links.
    open_in_order=[{(0,1):F(1,4)},{(1,2):F(1,4)},{}]
    out,m,u=simulate(n,H,open_in_order,f)
    assert 2 in m[2] and out[2][2]==F(1,16)
    # Union graph contains both edges, but the wrong temporal order
    # cannot carry the signal to vertex2 during this horizon.
    wrong_order=[{(1,2):F(1,4)},{(0,1):F(1,4)},{}]
    out2,m2,u2=simulate(n,H,wrong_order,f)
    assert 2 in u2[2] and 2 not in m2[2] and out2[2][2]==0
    # A cancellation: all-zero t1 at vertex0 despite structural membership.
    cancel=[[F(1),F(0)],[F(-2),F(0)]]
    z,mm,_=simulate(2,2,[{}],cancel)
    assert 0 in mm[1] and z[1][0]==0
    # beta>0: condition radius 1 invalid. Path 0--1--2, L^2[2,0]=w^2.
    L=[[F(-1,4),F(1,4),F(0)],[F(1,4),F(-1,2),F(1,4)],[F(0),F(1,4),F(-1,4)]]
    beta=F(1,4)
    q20=L[2][0]-beta*sum(L[2][j]*L[j][0] for j in range(n))
    assert q20==F(-1,64)
    return {'static_empty_wrong':{'t':2,'observed':'1/16'},
            'union_conservative':{'t':2,'union_includes':2,'temporal_excludes':2,'observed':'0'},
            'no_actual_arrival_guarantee':{'t':1,'mask_includes':0,'observed':'0'},
            'beta_nonlocal':{'t':1,'radius_1_excludes':2,'observed':'-1/64'}}

def main():
    rng=Random(20261229);rows=[case(i,rng) for i in range(48)];w=negatives()
    print('48 temporal-dependency cases passed')
    for k in rows[0]:print(k,sum(r[k] for r in rows))
    print('negative witnesses',json.dumps(w,sort_keys=True))
    Path('results/oracle.json').write_text(json.dumps({'cases':rows,'witness':w},indent=2)+'\n')
if __name__=='__main__':main()
