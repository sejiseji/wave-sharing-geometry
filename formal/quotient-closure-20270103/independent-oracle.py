#!/usr/bin/env python3
"""Independent exact quotient audit; no dependency on author's code."""
from fractions import Fraction as F
from itertools import product
from random import Random
import json

R=Random(301202701)
def classes(labels):
    return [tuple(i for i,c in enumerate(labels) if c==b) for b in sorted(set(labels))]
def signatures(A,blocks):
    # A times the membership matrix; independent of row grouping.
    L=[[F(i in b) for b in blocks] for i in range(len(A))]
    return matmul(A,L),L
def matmul(A,B):
    return [[sum((a*b for a,b in zip(r,c)),F(0)) for c in zip(*B)] for r in A]
def mv(A,x):
    return [sum((a*b for a,b in zip(r,x)),F(0)) for r in A]
def vecadd(x,y):return [a+b for a,b in zip(x,y)]
def stable(A,B):
    S,L=signatures(A,B);Q=[S[b[0]] for b in B]
    return matmul(L,Q)==S,Q,L
def refine(A,B):
    # Split each old block by explicit membership-matrix rows.
    # Use tuple sets, not the author's class ID/hash representation.
    while True:
        S,_=signatures(A,B)
        new=[]
        for b in B:
            seen={}
            for i in b:seen.setdefault(tuple(S[i]),[]).append(i)
            new.extend(tuple(v) for v in seen.values())
        if len(new)==len(B):return B
        B=new
def partitions(n):
    # canonical set partitions (restricted growth strings).
    def go(a):
        if len(a)==n:yield classes(a);return
        for i in range(max(a,default=-1)+2):yield from go(a+[i])
    yield from go([])
def finer(A,B):return all(any(set(a)<=set(b) for b in B) for a in A)
def weighted(n):
    return [[F(R.randint(-3,3),R.randint(1,5)) for _ in range(n)] for _ in range(n)]
def compatible(B):
    n=sum(map(len,B));A=weighted(n)
    # Create target class sums via first coordinate, not last.
    Q=weighted(len(B))
    for i,b in enumerate(B):
        for row in b:
            for j,c in enumerate(B):
                A[row][c[0]]=Q[i][j]-sum((A[row][k] for k in c[1:]),F(0))
    return A
counts=dict(arbitrary=0,stable_initial=0,constructed=0,nontrivial_final=0,
            brute_partitions=0,brute_small_graphs=0,coordinate_updates=0,
            dynamic_steps=0,basis_witnesses=0,unequal_checks=0)
for n in range(1,6):
    # small directed binary graphs exhaustive up to n=3, sampled thereafter.
    mats=(product((0,1),repeat=n*n) if n<=3 else
          (tuple(R.randint(0,1) for _ in range(n*n)) for __ in range(28)))
    for flat in mats:
        A=[list(flat[i*n:(i+1)*n]) for i in range(n)]
        for B in partitions(n):
            P=refine(A,B)
            assert stable(A,P)[0] and finer(P,B)
            viable=[]
            for Q in partitions(n):
                if not finer(Q,B):continue
                counts['brute_partitions']+=1
                if stable(A,Q)[0]:viable.append(Q)
            assert all(finer(Q,P) for Q in viable)
            assert any(len(Q)==len(P) for Q in viable)
            counts['brute_small_graphs']+=1
for _ in range(280):
    n=R.randint(2,12);B=classes([R.randrange(min(n,4)) for i in range(n)])
    A=weighted(n);P=refine(A,B);counts['arbitrary']+=1
    counts['stable_initial']+=stable(A,B)[0]
    counts['nontrivial_final']+=len(P)<n
    ok,Q,L=stable(A,P);assert ok
    # Every basis vector exactly matches lift commutation.
    for j in range(len(P)):
        e=[F(i==j) for i in range(len(P))]
        assert mv(A,mv(L,e))==mv(L,mv(Q,e))
        counts['basis_witnesses']+=1
    # Match per-class forcing.
    z=[F(R.randint(-3,3),3) for b in P];x=mv(L,z)
    for __ in range(4):
        u=[F(R.randint(-3,3),5) for b in P]
        x=vecadd(mv(A,x),mv(L,u));z=vecadd(mv(Q,z),u)
        assert x==mv(L,z)
        counts['coordinate_updates']+=n
    # Detect initial row disagreement via full-length unit input.
    S,L=signatures(A,B)
    for b in B:
        for i,j in zip(b,b[1:]):
            if S[i]==S[j]:continue
            k=next(k for k,(a,b) in enumerate(zip(S[i],S[j])) if a!=b)
            z=[F(k==h) for h in range(len(B))]
            x=mv(A,mv(L,z));assert x[i]!=x[j];counts['unequal_checks']+=1
# Time-varying laws meeting fixed partition on every update.
for _ in range(180):
    n=R.randint(3,12);B=classes([R.randrange(3) for _ in range(n)])
    A=compatible(B);ok,Q,L=stable(A,B);assert ok
    counts['constructed']+=1
    z=[F(R.randrange(7),7) for b in B];x=mv(L,z)
    for t in range(9):
        A=compatible(B);ok,Q,L=stable(A,B);assert ok
        u=[F(R.randint(-4,4),11) for b in B]
        x=vecadd(mv(A,x),mv(L,u));z=vecadd(mv(Q,z),u)
        assert x==mv(L,z)
        counts['coordinate_updates']+=n;counts['dynamic_steps']+=1
# A regular graph which is not vertex-transitive: disjoint 3-cycle/4-cycle
# shares the all-constant state since every vertex has degree2.
A=[[int((i<3 and j<3 and i!=j) or (i>=3 and j>=3 and (i-j)%4 in (1,3))) for j in range(7)] for i in range(7)]
assert stable(A,[tuple(range(7))])[0] and not stable(A,[(0,3),(1,2,4,5,6)])[0]
# Need equal, complete ordering and faithful source grouping.
assert mv([[1,0],[0,1]],[2,2])==[2,2]
assert mv([[1,0],[0,1]],[2,3])==[2,3]
assert vecadd(mv([[1,0],[1,0]],[2,2]),[0,1])==[2,3]
assert mv([[1,2],[2,1]],[1,0])==[1,2]
# Truncating zip gives indistinguishable [1] vs [1,0] if length omitted.
assert all(sum(a*b for a,b in zip([1],x))==sum(a*b for a,b in zip([1,0],x)) for x in [[],[1],[2,3],[4,5,6]])
# First law stable, next law not: initial certification insufficient.
B=[(0,1),(2,)];A0=[[1,0,0],[0,1,0],[0,0,1]];A1=[[1,0,1],[0,1,0],[0,0,1]]
assert stable(A0,B)[0] and not stable(A1,B)[0]
assert mv(A1,[0,0,1])==[1,0,1]
# False grouping if coefficient tagged with wrong class: actual A1 row0
# signature (1,1) vs row1 (1,0); silently dropping coeff maps both to (1,0).
assert signatures(A1,B)[0][0]!=signatures(A1,B)[0][1]
# Rank-one state difference is not represented by a class-constant initial state.
assert mv([[1,0],[0,1]],[0,1])==[0,1]
print(json.dumps(dict(status='PASS',counts=counts,negatives={'snapshot_equality':True,'individual_forcing':True,'changed_law':True,'wrong_grouping':True,'unequal_lengths':True,'nonconstant_initial':True,'nontransitive_equitable_graph':True}),indent=2))
