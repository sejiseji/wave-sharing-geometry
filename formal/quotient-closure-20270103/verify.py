#!/usr/bin/env python3
"""Exact finite signed matrix quotient tests. Standard library only."""
from random import Random
from collections import defaultdict
import json
rng=Random(7010302)
def sig(row,cls,k):return tuple(sum(a for a,c in zip(row,cls) if c==b) for b in range(k))
def ids(keys):
    d={}
    return [d.setdefault(x,len(d)) for x in keys]
def refine(A,cls):
    iterations=0
    while True:
        k=len(set(cls))
        s=[sig(row,cls,k) for row in A]
        nxt=ids(zip(cls,s))
        if nxt==cls:return cls,iterations
        cls=nxt;iterations+=1
def direct(A,x,u):return [sum(a*y for a,y in zip(r,x))+v for r,v in zip(A,u)]
def test(A,cls,steps):
    k=len(set(cls));S=[sig(row,cls,k) for row in A];reps=[cls.index(c) for c in range(k)]
    Q=[S[i] for i in reps]
    assert all(s==Q[c] for c,s in zip(cls,S))
    q=[rng.randrange(-4,5) for _ in range(k)];x=[q[c] for c in cls]
    for _ in range(steps):
        qu=[rng.randrange(-3,4) for _ in range(k)]
        q=direct(Q,q,qu);x=direct(A,x,[qu[c] for c in cls])
        assert x==[q[c] for c in cls]
    return len(A)*steps
cases=nodes=refined=compressed=single=iters=0
for _ in range(600):
    n=rng.randrange(3,20)
    cls=ids(rng.randrange(0,rng.randrange(1,5)) for _ in range(n))
    A=[[rng.randrange(-3,4) for _ in range(n)] for i in range(n)]
    c,t=refine(A,cls)
    assert all(cls[i]==cls[j] for i in range(n) for j in range(n) if c[i]==c[j])
    nodes+=test(A,c,12);cases+=1;iters+=t;refined+=t>0;single+=len(set(c))==n
for _ in range(600):
    n=rng.randrange(3,24); cls=ids(rng.randrange(1,5) for _ in range(n));k=len(set(cls))
    T=[[rng.randrange(-4,5) for _ in range(k)] for i in range(k)]
    A=[]
    for i in range(n):
        row=[rng.randrange(-4,5) for _ in range(n)]
        for c in range(k):
            ids_c=[j for j,e in enumerate(cls) if e==c]
            row[ids_c[-1]]+=T[cls[i]][c]-sum(row[j] for j in ids_c)
        A.append(row)
    c,t=refine(A,cls);assert c==cls and t==0
    nodes+=test(A,c,20);cases+=1;compressed+=len(set(c))<n
# Basis vector witnesses every unequal signature under equal partition.
basis=0
for _ in range(2000):
    k=rng.randrange(1,12);a=[rng.randrange(-10,11) for _ in range(k)];b=[rng.randrange(-10,11) for _ in range(k)]
    if a==b:continue
    j=next(j for j in range(k) if a[j]!=b[j]);e=[int(j==i) for i in range(k)]
    assert direct([a],e,[0])!=direct([b],e,[0]);basis+=1
# Snapshot-equality trap: matched forcing within class [0,0,1], but rows differ by another block.
A=[[1,0,1],[0,1,0],[0,0,1]]
x=direct(A,[0,0,0],[0,0,1]);assert x==[0,0,1]
assert direct(A,x,[0,0,0])==[1,0,1]
# Endpoint snapshot, individual forcing, and full row not necessary.
assert direct([[1,0],[0,1]],[2,2],[0,0])==[2,2]
assert direct([[1,0],[0,1]],[2,3],[0,0])==[2,3]
assert direct([[1,0],[1,0]],[2,2],[0,1])==[2,3]
assert sig([1,2,3],[0,0,1],2)==sig([3,0,3],[0,0,1],2)
print(json.dumps(dict(cases=cases,exact_vertex_step_comparisons=nodes,nonstable_initial_partitions=refined,refinement_iterations=iters,unstructured_singleton_after_refinement=single,constructed_shared_cases=compressed,basis_witnesses=basis,scope="fixed exact integer linear coefficients, matched per-class forcing; no performance or physics claims"),indent=2))
