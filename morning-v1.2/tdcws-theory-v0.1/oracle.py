"""TDCWS finite exact oracle: Fraction arithmetic, no WSG core dependency."""
from fractions import Fraction as F
from random import Random
from itertools import product

def solve(seq,s,d,n):
    """Direct scalar second-order recurrence; old/current at injection are 0/e_s."""
    old=[F(0)]*n; cur=[F(i==s) for i in range(n)]
    out=[cur]
    for a in seq[d:]:
        old,cur=cur,[sum(a[i][j]*cur[j] for j in range(n))-old[i] for i in range(n)]
        out.append(cur)
    return out

def lift(a):
    n=len(a);z=F(0)
    return [[a[i][j] if i<n and j<n else
             -F(i==j-n) if i<n else F(i-n==j) if j<n else z
             for j in range(2*n)] for i in range(2*n)]

def mv(a,u):return [sum(x*y for x,y in zip(row,u)) for row in a]
def prop(seq,u):
    for a in seq:u=mv(a,u)
    return u
def sub(a,b):return [[x-y for x,y in zip(r,s)] for r,s in zip(a,b)]
def nxt(M,S):return {i for i,row in enumerate(M) if any(row[j] for j in S)}

def check(A,B,s,d,n):
    a,b=list(map(lift,A)),list(map(lift,B))
    z=[F(i==s) for i in range(2*n)]
    ua,ub=solve(A,s,d,n),solve(B,s,d,n)
    prefix={s};diff=set();good=potential=cancel=0
    for t in range(d,len(A)+1):
        j=t-d
        exact=[x-y for x,y in zip(ua[j],ub[j])]
        # Independent ordered matrix product telescope.
        summ=[F(0)]*(2*n)
        for q in range(d,t):
            term=prop(a[q+1:t],mv(sub(a[q],b[q]),prop(b[d:q],z)))
            summ=[x+y for x,y in zip(summ,term)]
        assert summ[:n]==exact
        # Backwards suffix-preimage criterion, separately checked.
        reverse=set()
        for r in range(n):
            possible=False;post={r}
            for q in range(t-1,d-1,-1):
                pre={s}
                for k in range(d,q):pre=nxt(b[k],pre)
                if any(a[q][i][j]!=b[q][i][j] for i in post for j in pre):possible=True
                post={j for j in range(2*n) if any(a[q][i][j] for i in post)}
            if possible:reverse.add(r)
        assert reverse==diff.intersection(range(n))
        for r,x in enumerate(exact):
            if r not in diff:assert x==0;good+=1
            else:
                potential+=1
                if not x:cancel+=1
        if t<len(A):diff=nxt(a[t],diff)|nxt(sub(a[t],b[t]),prefix);prefix=nxt(b[t],prefix)
    return good,potential,cancel

def graph(n,edges):
    m=[[F(2*(i==j)) for j in range(n)] for i in range(n)]
    for i,j,w in edges:
        m[i][i]-=w;m[j][j]-=w;m[i][j]+=w;m[j][i]+=w
    return m

e=F(1,4);I=graph(3,[])
a=graph(3,[(0,1,e)]);b=graph(3,[(1,2,e)])
# temporal direction, even though each individual matrix symmetric.
assert solve([a,b],0,0,3)[2][2]==F(1,16)
assert solve([a,b],2,0,3)[2][0]==0
assert solve([b,a],0,0,3)[2][2]==0
# New suffix dependency is essential: old operator would never deliver.
assert solve([a,b],0,0,3)[2][2]!=solve([I,I],0,0,3)[2][2]
assert check([a,b],[I,I],0,0,3)[1]>0
# one age, different launch time; same-age caching generally invalid
assert solve([a,b],0,0,3)[1][1]==e
assert solve([a,b],0,1,3)[1][1]==0
# recurrence memory channel: zero A still has a two-tick return.
zero=[[F(0)]]
assert solve([zero,zero],0,0,1)[2][0]==-1
# possible change paths cancel.
assert solve([[[F(1)]],[[F(2)]]],0,0,1)[2]==solve([[[F(2)]],[[F(1)]]],0,0,1)[2]
assert check([[[F(1)]],[[F(2)]]],[[[F(2)]],[[F(1)]]],0,0,1)[2]>=1
# model edited only before injection or after final observation leaves coefficient unchanged.
assert solve([a,b],0,1,3)==solve([I,b],0,1,3)
assert solve([a,b],0,0,3)[1]==solve([a,I],0,0,3)[1]
print('explicit counterexamples: ordering, no reciprocity, A suffix, launch time, memory, cancellation, causal invalidation PASS')

rng=Random(20261229)
G=P=C=0
for k in range(36):
    n=2+k%3;H=3+k%3
    # Deliberately asymmetric, signed, sparse matrices. No spectral claim.
    B=[[[F(rng.choice([0,0,0,-2,-1,1,2]),4) for j in range(n)]for i in range(n)]for t in range(H)]
    A=[[r[:] for r in m] for m in B]
    for _ in range(1+k%3):
        t,i,j=rng.randrange(H),rng.randrange(n),rng.randrange(n)
        A[t][i][j]+=F(rng.choice([-1,1]),4)
    for d,s in product(range(H+1),range(n)):
        g,p,c=check(A,B,s,d,n);G+=g;P+=p;C+=c
print('36 seeded asymmetric schedules; exact coefficient checks',G+P,'certified unchanged',G,'potentially changed',P,'cancelled potentials',C)
print('PASS')
