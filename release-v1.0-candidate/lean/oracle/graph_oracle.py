#!/usr/bin/env python3
"""Independent exact-rational reference fixtures for fixed weighted graph CQWS.

No third party dependency. Not the wsg-core implementation. Generates
fixtures with exact expected outputs and certificate data for integration.
Default deterministic 24 small graphs. Runtime intentionally small.
"""
from __future__ import annotations
import argparse,json,random
from collections import deque
from fractions import Fraction as F
from pathlib import Path

def orbit(p,gens,swap=True):
    seen={p}; queue=deque([p])
    while queue:
        a,b=queue.popleft()
        nxt=[(g[a],g[b]) for g in gens]
        if swap:nxt.append((b,a))
        for q in nxt:
            if q not in seen:seen.add(q); queue.append(q)
    return seen

def edge_orbit(i,j,gens):
    return {tuple(sorted(p)) for p in orbit((i,j),gens,True)}

def valid_perm(p,w):
    n=len(w)
    return len(p)==n and sorted(p)==list(range(n)) and all(
        w[p[i]][p[j]]==w[i][j] for i in range(n) for j in range(n))

def make_graph(rng,n,mode):
    vertices=tuple(range(n)); I=tuple(vertices)
    if mode==0: # generic sparse weighted graph, identity only
        gens=[I]
    elif mode==1: # dihedral generators, typically non-commuting
        gens=[tuple((i+1)%n for i in vertices), tuple((-i)%n for i in vertices)]
    else: # two components, dihedral generators on the first, swap on the second
        k=n-2
        gens=[tuple((i+1)%k if i<k else i for i in vertices),
              tuple((-i)%k if i<k else i for i in vertices),
              tuple(2*k+1-i if i>=k else i for i in vertices)]
    W=[[F(0) for _ in vertices] for _ in vertices]
    assigned=set()
    for i in vertices:
        for j in range(i+1,n):
            if (i,j) in assigned:continue
            o=edge_orbit(i,j,gens)
            assigned.update(o)
            if mode==2 and ((i<n-2)!=(j<n-2)):
                v=F(0)
            else:
                v=F(rng.choice([0,0,0,1,2,3,4]),100)
            for a,b in o:W[a][b]=W[b][a]=v
    assert all(valid_perm(g,W) for g in gens)
    return W,gens

def distance_certificate(W,s):
    n=len(W); d={s:0}; pred={s:None}; q=deque([s])
    while q:
        x=q.popleft()
        for y in range(n):
            if W[x][y]>0 and y not in d:
                d[y]=d[x]+1; pred[y]=x; q.append(y)
    C=set(d)
    labels=[d.get(i,0) for i in range(n)]
    paths={}
    for r in C:
        rev=[r]
        while rev[-1]!=s:rev.append(pred[rev[-1]])
        paths[r]=list(reversed(rev))
    return {"labels":labels,"paths":paths,"component":sorted(C)}

def check_distance_certificate(W,s,cert):
    n=len(W)
    labels=cert["labels"];C=set(cert["component"]);paths=cert["paths"]
    assert len(labels)==n and all(isinstance(x,int) and x>=0 for x in labels)
    assert s in C and labels[s]==0 and set(paths)==C
    assert all(0<=x<n for x in C)
    for x in range(n):
        for y in range(n):
            if W[x][y]==0:continue
            # Global edge checks are independent of the particular BFS order.
            assert labels[y]<=labels[x]+1
            if x in C:assert y in C
    for r,p in paths.items():
        assert p and p[0]==s and p[-1]==r and len(p)-1==labels[r]
        assert all(x in C for x in p)
        assert all(W[x][y]>0 for x,y in zip(p,p[1:]))
    return [labels[r] if r in C else None for r in range(n)]

def mm(A,B):
    n=len(A)
    return [[sum((A[i][k]*B[k][j] for k in range(n)),F(0)) for j in range(n)] for i in range(n)]
def mv(A,u):
    return [sum((a*b for a,b in zip(row,u)),F(0)) for row in A]

def make_q(W,beta):
    n=len(W)
    L=[[W[i][j]-(sum(W[i]) if i==j else 0) for j in range(n)] for i in range(n)]
    L2=mm(L,L)
    Q=[[2*F(i==j)+L[i][j]-beta*L2[i][j] for j in range(n)] for i in range(n)]
    lam=2*max(sum(row) for row in W)
    assert lam+beta*lam*lam<4
    assert all(Q[i][j]==Q[j][i] for i in range(n) for j in range(n))
    return Q

def impulse(Q,H,s):
    n=len(Q);prev=[F(0)]*n;cur=[F(i==s) for i in range(n)];values=[]
    for t in range(H):
        values.append(cur)
        prev,cur=cur,[x-y for x,y in zip(mv(Q,cur),prev)]
    return values

def direct_events(Q,H,events):
    n=len(Q);prev=[F(0)]*n;cur=[F(0)]*n;values=[]
    for t in range(H):
        nxt=[x-y for x,y in zip(mv(Q,cur),prev)]
        # Each list element is a separate event; do not merge gains based
        # on representative/source class.
        for e in events:
            if e["delay"]==t:nxt[e["source"]]+=F(e["gain"])
        values.append(nxt)
        prev,cur=cur,nxt
    return values

def do_case(rng,case):
    mode=case%3; n=rng.randrange(4 if mode!=2 else 5,9);V=tuple(range(n))
    W,gens=make_graph(rng,n,mode)
    beta=rng.choice([F(0),F(1,4),F(1,2)])
    H=rng.randrange(1,11);rho=1 if beta==0 else 2
    recip=bool(case%2)
    Q=make_q(W,beta)
    certs=[distance_certificate(W,s) for s in V]
    distances=[check_distance_certificate(W,s,certs[s]) for s in V]
    for g in gens:
        assert all(Q[g[i]][g[j]]==Q[i][j] for i in V for j in V)
        assert all(distances[g[i]][g[j]]==distances[i][j] for i in V for j in V)
    K=[impulse(Q,H,s) for s in V]
    cut={(s,r):H if distances[s][r] is None else min(H,(distances[s][r]+rho-1)//rho) for s in V for r in V}
    reps={(s,r):min(orbit((s,r),gens,recip)) for s in V for r in V}
    for p,q in reps.items():
        assert reps[q]==q and cut[p]==cut[q]
        assert all(reps[x]==q for x in orbit(p,gens,recip))
        for t in range(H):
            assert K[p[0]][t][p[1]]==K[q[0]][t][q[1]]
            if t<cut[p]:assert K[p[0]][t][p[1]]==0
    # Non-closed requested point sets can occur; reference selects from
    # full allowed graph. A more conservative executable can decline sharing
    # and compute directly, but output must still match.
    S=sorted(rng.sample(list(V),rng.randrange(1,n+1)))
    R=sorted(rng.sample(list(V),rng.randrange(1,n+1)))
    pairs=[(s,r) for s in S for r in R];classes=sorted({reps[p] for p in pairs})
    stored={q:[K[q[0]][t][q[1]] for t in range(cut[q],H)] for q in classes}
    def decode(p,t):
        if p not in pairs or not 0<=t<H:raise ValueError("outside contract")
        q=reps[p]
        return F(0) if t<cut[p] else stored[q][t-cut[q]]
    for p in pairs:
        for t in range(H):assert decode(p,t)==K[p[0]][t][p[1]]
    ev=[{"id":f"e{i}","source":rng.choice(S),"delay":rng.randrange(H),
         "gain":str(F(rng.randrange(-3,4),rng.randrange(1,6)))}
        for i in range(rng.randrange(2,9))]
    # Known distinct IDs at one source; two separate gains.
    for i,g in enumerate([F(1,3),F(-1,5)]):
        ev.append({"id":f"independent{i}","source":S[0],"delay":0,"gain":str(g)})
    baseline=direct_events(Q,H,ev)
    outputs=[]
    for t in range(H):
        row=[]
        for r in R:
            value=sum((F(e["gain"])*decode((e["source"],r),t-e["delay"]) for e in ev if t>=e["delay"]),F(0))
            assert value==baseline[t][r]
            row.append(str(value))
        outputs.append(row)
    coeff=sum(map(len,stored.values()))
    # wsg-core v1.0's fixed symmetric saved-form model always permits
    # source/receiver exchange. The formal oracle also tests rec disabled,
    # so record matching core metrics independently from that switch.
    core_classes={min(orbit(p,gens,True)) for p in pairs}
    core_coeff=sum(H-cut[q] for q in core_classes)
    class_sizes={q:sum(reps[p]==q for p in pairs) for q in classes}
    copies={q:rng.randrange(1,class_sizes[q]+1) for q in classes}
    refined=sum(copies[q]*(H-cut[q]) for q in classes)
    H2=rng.randrange(1,H+1)
    restricted=sum(H2-min(H2,cut[q]) for q in classes)
    assert coeff<=refined and restricted<=coeff
    assert all(cut[p]==cut[reps[p]] for p in pairs)
    # Independent malformed-certificate and permutation rejection.
    corrupt=json.loads(json.dumps(certs[0]))
    corrupt["paths"]={int(k):v for k,v in corrupt["paths"].items()}
    corrupt["labels"][0]=1
    try:check_distance_certificate(W,0,corrupt)
    except AssertionError:pass
    else:raise AssertionError("invalid distance certificate accepted")
    malformed=list(range(n));malformed[0]=malformed[1]
    assert not valid_perm(malformed,W)
    return {"case":case,"n":n,"mode":mode,"H":H,"beta":str(beta),"rho":rho,
      "weights":[[str(x) for x in row] for row in W],"automorphisms":gens,
      "use_reciprocity":recip,"sources":S,"receivers":R,"events":ev,
      "distance_certificates":certs,"distances":distances,
      "expected_time_major":outputs,
      "ideal_stored_coefficients":coeff,"ideal_refined_coefficients":refined,
      "core_representative_count_reciprocal":len(core_classes),
      "core_stored_coefficients_reciprocal":core_coeff,
      "horizon_restriction_H":H2,"ideal_restricted_coefficients":restricted,
      "pairs":[{"source":s,"receiver":r,"cutoff":cut[s,r],"representative":reps[s,r],
                "expected_coefficients":[str(K[s][t][r]) for t in range(H)]} for s,r in pairs],
      "counts":{"all_pair_time_checks":n*n*H,"requested_pair_time_checks":len(pairs)*H,
                "event_observation_checks":len(R)*H,"zero_prefix_checks":sum(cut.values()),
                "distance_certificates":n*n,"representatives":len(classes)}}

def main():
    ap=argparse.ArgumentParser();ap.add_argument("--seed",type=int,default=20261229)
    ap.add_argument("--cases",type=int,default=24);ap.add_argument("--out",type=Path,default=Path("fixtures.json"))
    args=ap.parse_args()
    assert 1<=args.cases<=200,"small fixture guard"
    rng=random.Random(args.seed)
    tests=[do_case(rng,i) for i in range(args.cases)]
    root={"format":"wsg-exact-weighted-oracle-v1","seed":args.seed,"arithmetic":"fractions.Fraction",
      "layout":"time-major (array[t][receiver index])","tests":tests}
    args.out.write_text(json.dumps(root,indent=2)+"\n",encoding="utf-8")
    totals={key:sum(t["counts"][key] for t in tests) for key in tests[0]["counts"]}
    print(f"PASS seed={args.seed} graphs={len(tests)}",totals)
    print(f"PASS malformed distance certificate, duplicate permutation, split/merge and horizon counts: {len(tests)} each")
    print(f"PASS exact integer/rational arithmetic; no claim of Rust execution, Float64 bitwise identity, or physical fidelity")
    print(f"fixtures={args.out}")
if __name__=="__main__":main()
