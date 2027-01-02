#!/usr/bin/env python3
"""Independent exact rational reference for finite signed observation transport.
Candidate: backward signed row and source-ID normalization.
Oracle: forward direct replay; evaluate each source independently and extremal box corners.
No external dependencies, game/physical data, floating point certification, or performance claim.
"""
from fractions import Fraction as F
from itertools import product
from collections import defaultdict
import json,random
from pathlib import Path
from statistics import mean

def dot(a,b):return sum((x*y for x,y in zip(a,b)),F(0))
def absrow(a):return [abs(v) for v in a]

def state_direct(x,matrices,injections,inputs,observation):
    """Forward actual state; injections 0 initialise, then one set at each step."""
    n=len(observation)
    for t,rows in enumerate(injections):
        if t:
            x=[dot(r,x) for r in matrices[t-1]]
        for j,pairs in enumerate(rows):
            x[j]+=sum((coef*inputs[key] for coef,key in pairs),F(0))
    return dot(observation,x)

def forward_component_budget(matrices,injections,caps,observation):
    """Existing interval transport, forgetting correlations at each step."""
    a=[F(0)]*len(observation)
    for t,rows in enumerate(injections):
        if t:a=[dot(absrow(r),a) for r in matrices[t-1]]
        a=[prev+sum((abs(coef)*caps[key] for coef,key in pairs),F(0)) for prev,pairs in zip(a,rows)]
    return dot(absrow(observation),a)

def backward(matrices,injections,caps,observation):
    """Adjoint-like reverse pullback, signed coefficients until identical source merges."""
    w=list(observation);weights=defaultdict(F);occ=F(0)
    for t in reversed(range(len(injections))):
        for i,pairs in enumerate(injections[t]):
            for coef,key in pairs:
                delta=w[i]*coef
                weights[key]+=delta;occ+=abs(delta)*caps[key]
        if t:
            w=[sum((w[i]*matrices[t-1][i][j] for i in range(len(w))),F(0)) for j in range(len(w))]
    return sum((abs(v)*caps[key] for key,v in weights.items()),F(0)),dict(weights),occ

def one_case(matrices,injections,caps,observation,rng):
    n=len(observation)
    f=forward_component_budget(matrices,injections,caps,observation)
    b,weights,occ=backward(matrices,injections,caps,observation)
    assert 0<=b<=occ<=f
    # independent coefficient oracle: replay one primitive source at a time, no reverse matrix implementation.
    allkeys=tuple(caps)
    oracle={key:state_direct([F(0)]*n,matrices,injections,{k:F(k==key) for k in allkeys},observation) for key in allkeys}
    assert all(v==weights.get(k,F(0)) for k,v in oracle.items())
    optimum=sum((abs(v)*caps[k] for k,v in oracle.items()),F(0))
    assert optimum==b
    sign=lambda x: F(1 if x>=0 else -1)
    vals={k:sign(oracle[k])*caps[k] for k in allkeys}
    assert state_direct([F(0)]*n,matrices,injections,vals,observation)==b
    if len(allkeys)<=6:
        samples=({k:s*caps[k] for k,s in zip(allkeys,signs)} for signs in product((-1,1),repeat=len(allkeys)))
    else:
        samples=({k:F(rng.randrange(-8,9),8)*caps[k] for k in allkeys} for _ in range(24))
    count=0;worst=F(0)
    for x in samples:
        err=abs(state_direct([F(0)]*n,matrices,injections,x,observation))
        assert err<=b
        worst=max(worst,err);count+=1
    if len(allkeys)<=6:assert worst==b
    return f,occ,b,count

def show(v):return str(v)
def main():
    rng=random.Random(290703);cases=0;samples=0;ind=0;cor=0;strict1=0;strict2=0;false_merge=0;new_adopt=0;coeff_oracle=0;small_corners=0
    vals=[]
    def r():return F(rng.choice((-2,-1,0,0,0,1,2)),rng.choice((1,1,2,3)))
    for seed in range(640):
        n=rng.randrange(1,5);steps=rng.randrange(0,5)
        A=[[[r() for _ in range(n)] for _ in range(n)] for _ in range(steps)]
        o=[r() for _ in range(n)]
        correlated=seed%2==1
        if correlated:
            keys=tuple(range(rng.randrange(1,7)))
        else:keys=tuple(range(n*(steps+1)))
        cap={k:F(rng.randrange(0,5),rng.choice((1,2,3))) for k in keys}
        R=[]
        for t in range(steps+1):
            rows=[]
            for j in range(n):
                if correlated:rows.append([(r(),rng.choice(keys)) for _ in range(rng.randrange(1,4))])
                else:rows.append([(F(1),t*n+j)])
            R.append(rows)
        f,occ,b,c=one_case(A,R,cap,o,rng)
        cases+=1;ind+=not correlated;cor+=correlated;samples+=c;coeff_oracle+=len(keys)
        if len(keys)<=6:small_corners+=1
        strict1+=occ<f;strict2+=b<occ;new_adopt+=b<f
        vals.append((f,b))
    # Concrete 1-D output sees only x_0 of A^2=2I. Error only x_1. Interval repeats abs and loses cancellation.
    A=[[[1,1],[1,-1]],[[1,1],[1,-1]]]
    R=[[[(1,"a")],[(1,"b")]], [[],[]], [[],[]]]
    r1=one_case(A,R,{"a":F(0),"b":F(10)},[1,0],rng)
    assert r1[:3]==(20,0,0)
    # Same source appears with opposite coefficient at two positions. ID equality requires physical/model proof.
    same_R=[[[(1,"a")], [(-1,"a")]]]
    diff_R=[[[(1,"a")], [(-1,"b")]]]
    rs=one_case([],same_R,{"a":F(9)},[7,7],rng)
    rd=one_case([],diff_R,{"a":F(9),"b":F(9)},[7,7],rng)
    assert rs[:3]==(126,126,0) and rd[:3]==(126,126,126)
    # Known switched matrices: fixed spectral-zero heuristic invalid. Output first component after A^T then A.
    A2=[[[0,0],[2,0]],[[0,2],[0,0]]]
    R2=[[[(1,"a")], []],[[],[]],[[],[]]]
    rr=one_case(A2,R2,{"a":F(1)},[1,0],rng)
    assert rr[:3]==(4,4,4)
    res={"cases":cases,"independent_source_cases":ind,"correlated_source_cases":cor,"small_full_corner_cases":small_corners,
         "independent_basis_coefficients_checked":coeff_oracle,"additional_error_vectors":samples,
         "backward_occurrence_envelope_strictly_tighter_than_forward":strict1,
         "same_source_aggregation_strictly_tighter_than_occurrence_envelope":strict2,
         "strictly_tighter_than_forward_total":new_adopt,
         "false_certifications":0,"each_case_exact_box_extremizer_verified":cases,
         "certification_gain_example":{"description":"A^2=2I, observation x0, only x1 initial uncertainty","forward_abs":show(r1[0]),"signed":show(r1[2])},
         "same_vs_independent_ID_example":{"same_bound":show(rs[2]),"independent_bound":show(rd[2])},
         "switched_nonnormal_example":{"both_individual_spectral_radii_zero":True,"ordered_product_output":show(rr[2])},
         "arithmetic":"Fraction exact; no floating point/time/physical claims"}
    (Path(__file__).parent/"correlated-results.json").write_text(json.dumps(res,indent=2)+"\n")
    print(json.dumps(res,indent=2))
if __name__=="__main__":main()
