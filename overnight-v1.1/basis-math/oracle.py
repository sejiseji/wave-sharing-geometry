#!/usr/bin/env python3
"""Exact rational independent row basis and finite wave-event reconstruction."""
from fractions import Fraction as F
from random import Random
from pathlib import Path
import json

def factor(rows):
    H=len(rows[0])
    assert H and all(len(v)==H for v in rows)
    basis=[]; echelon=[]; reps=[]
    for k in rows:
        r=k[:]; coeff=[F(0)]*len(basis)
        for pivot,e,rep in echelon:
            c=r[pivot]
            if c:
                r=[a-c*b for a,b in zip(r,e)]
                coeff=[a+c*b for a,b in zip(coeff,rep)]
        p=next((i for i,x in enumerate(r) if x),None)
        if p is None:
            reps.append(coeff)
            continue
        scale=r[p]
        # Store the original row, not a numerically transformed one.
        basis.append(k[:])
        for _,_,rep in echelon:rep.append(F(0))
        for rep in reps:rep.append(F(0))
        echelon.append((p,[v/scale for v in r],[-v/scale for v in coeff]+[1/scale]))
        reps.append([F(0)]*(len(basis)-1)+[F(1)])
    assert len({p for p,_,_ in echelon})==len(basis)
    assert all([sum(c*b[t] for c,b in zip(rep,basis)) for t in range(H)]==k
               for rep,k in zip(reps,rows))
    return basis,reps

def qmatrix(W,beta):
    n=len(W)
    L=[[W[i][j]-F(i==j)*sum(W[i]) for j in range(n)] for i in range(n)]
    L2=[[sum(L[i][k]*L[k][j] for k in range(n)) for j in range(n)] for i in range(n)]
    return [[2*F(i==j)+L[i][j]-beta*L2[i][j] for j in range(n)] for i in range(n)]

def direct(Q,H,forcing):
    n=len(Q);prev=[F(0)]*n;cur=prev[:];out=[]
    for t in range(H):
        nxt=[sum(v*x for v,x in zip(Q[r],cur))-prev[r]+forcing[t][r] for r in range(n)]
        out.append(nxt);prev,cur=cur,nxt
    return out

def first(k):
    return next((i for i,x in enumerate(k) if x),len(k))

def run(i,rng):
    n=3+i%6; H=8+i%12
    W=[[F(0)]*n for _ in range(n)]
    for a in range(n-1):
        if i%3==0 and a==n//2-1: continue
        w=F(rng.randrange(1,5),32)
        W[a][a+1]=W[a+1][a]=w
    if i%3==1:W[-1][0]=W[0][-1]=F(1,8)
    beta=[F(0),F(1,4),F(1,2)][i%3]
    Q=qmatrix(W,beta)
    K=[]
    for s in range(n):
        F0=[[F(0)]*n for _ in range(H)];F0[0][s]=F(1)
        u=direct(Q,H,F0)
        K.extend([[u[t][r] for t in range(H)] for r in range(n)])
    # Deduplicate exact coefficient rows first, as original equivalence
    # sharing might do, then compare beyond equality with row-basis.
    unique=[]; idx=[]
    for k in K:
        if k not in unique:unique.append(k)
        idx.append(unique.index(k))
    basis,reps=factor(unique)
    zero_b=[first(k) for k in basis]
    zero_u=[first(k) for k in unique]
    coeffs=0;strict=0
    for k,rep in zip(unique,reps):
        a=min((x for x,c in zip(zero_b,rep) if c),default=H)
        assert first(k)>=a
        strict+=first(k)>a
        coeffs+=sum(bool(c) for c in rep)
        # Basis payloads retain their own prefixes, not output's cutoff.
        for t in range(H):
            assert k[t]==sum(c*(b[t] if t>=ab else F(0)) for c,b,ab in zip(rep,basis,zero_b))
    # Direct physical forcing in source/receiver space, versus exact
    # delayed basis-trace reconstruction on the same graph.
    events=[(rng.randrange(n),rng.randrange(H+2),F(rng.randrange(-5,6),5)) for _ in range(12)]
    events.extend([(0,0,F(1)),(0,0,F(1)),(n-1,1,F(-1,3))])
    forcing=[[F(0)]*n for _ in range(H)]
    for s,d,g in events:
        if d<H:forcing[d][s]+=g
    out=direct(Q,H,forcing)
    for t in range(H):
        for r in range(n):
            expect=sum(g*sum(c*b[t-d] for c,b in zip(reps[idx[s*n+r]],basis)) for s,d,g in events if t>=d)
            assert expect==out[t][r]
    # Coefficient slots only; rational values are not fixed-size floats.
    dense=sum(H-a for a in zero_u)
    base=sum(H-a for a in zero_b)
    return dict(n=n,H=H,pairs=n*n,unique=len(unique),basis=len(basis),
                pair_samples=len(K)*H,exact_unique_sample=len(unique)*H,
                observations=n*H,stronger_output_cutoff=strict,
                baseline_coefficients=dense,basis_samples=base,nonzero_mixing_coefficients=coeffs,
                basis_plus_coefficients=base+coeffs)

def negatives():
    # Distinct basis traces sharing nonzero first value; subtraction cancels.
    a=[F(1),F(2),F(3)];b=[F(1),F(0),F(1)]
    c=[x-y for x,y in zip(a,b)]
    basis,reps=factor([a,b,c])
    assert len(basis)==2 and first(a)==first(b)==0 and first(c)==1
    assert reps[-1]==[F(1),F(-1)]
    # Basis itself cannot be treated as zero prefix at every output's cutoff.
    assert a[0]!=0 and b[0]!=0 and c[0]==0
    # Equality on H=2 does not establish H+1.
    p=[F(1),F(2),F(3)];q=[F(1),F(2),F(4)]
    assert len(factor([p[:2],q[:2]])[0])==1 and len(factor([p,q])[0])==2
    # Near dependent exact-rational rows collapse under f64, or produce
    # ill-conditioned coefficients, proving why exact rank and float
    # rank/accuracy require separate contracts.
    eps=F(1,2**60)
    b1=[F(1),F(1)];b2=[F(1),F(1)+eps];target=[F(0),F(1)]
    basis,reps=factor([b1,b2,target])
    assert len(basis)==2 and reps[-1]==[-1/eps,1/eps]
    assert [float(x) for x in b1]==[float(x) for x in b2]
    reconstructed=[sum(float(c)*float(b[t]) for c,b in zip(reps[-1],basis)) for t in range(2)]
    assert reconstructed==[0.0,0.0] # target differs by 1 (even though exact relation valid)
    # Fraction denominator cannot be silently cast to Int.
    basis,reps=factor([[F(2),F(4)],[F(1),F(2)]])
    assert reps[-1]==[F(1,2)]
    I=[[F(1),F(0)],[F(0),F(1)]]
    ib,ir=factor(I)
    old=sum(len(k)-first(k) for k in I)
    new=sum(len(k)-first(k) for k in ib)+sum(bool(x) for r in ir for x in r)
    assert new>old
    return {'capacity_loss':{'baseline':old,'basis_plus_coefficients':new},
            'cancellation':{'basis_cutoff':0,'output_cutoff':1},
            'horizon':{'H2_rank':1,'H3_rank':2},
            'conditioning':{'epsilon':str(eps),'coefficients':['-2^60','2^60'],
                            'exact':[0,1],'float':reconstructed},
            'nonintegral_coefficient':'1/2'}

def main():
    rng=Random(20261229);rows=[run(i,rng) for i in range(24)];neg=negatives()
    print('24 fixed finite exact-rational wave cases passed')
    for k in ('pairs','unique','basis','pair_samples','exact_unique_sample','observations','stronger_output_cutoff','baseline_coefficients','basis_samples','nonzero_mixing_coefficients','basis_plus_coefficients'):
        print(k,sum(r[k] for r in rows))
    print('cases coefficient-count win/tie/loss',sum(r['basis_plus_coefficients']<r['baseline_coefficients'] for r in rows),sum(r['basis_plus_coefficients']==r['baseline_coefficients'] for r in rows),sum(r['basis_plus_coefficients']>r['baseline_coefficients'] for r in rows))
    print('negative witnesses',json.dumps(neg,sort_keys=True))
    Path('results/oracle.json').write_text(json.dumps({'cases':rows,'witness':neg},indent=2)+'\n')
if __name__=='__main__':main()
