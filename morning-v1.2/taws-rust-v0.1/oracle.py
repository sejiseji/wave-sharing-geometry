"""Independent Fraction dense lifted-matrix identity, no Rust dependency."""
from fractions import Fraction as F
from random import Random

def mv(m,x):
    return [sum(a*b for a,b in zip(row,x)) for row in m]

def transpose(m):
    return list(map(list,zip(*m)))

def lifted(m):
    n=len(m)
    return [list(row)+[-F(i==j) for j in range(n)] for i,row in enumerate(m)]+[[F(i==j) for j in range(n)]+[F(0)]*n for i in range(n)]

def basis(n,s):
    return [F(i==s) for i in range(n)]

def check(seq):
    n=len(seq[0]); h=len(seq)
    steps=list(map(lifted,seq))
    count=0
    for d in range(h+1):
        for t in range(d,h+1):
            for s in range(n):
                f=basis(2*n,s)
                for q in range(d,t): f=mv(steps[q],f)
                for r in range(n):
                    b=basis(2*n,r)
                    for q in range(t-1,d-1,-1): b=mv(transpose(steps[q]),b)
                    assert f[r]==b[s]
                    # Independently scaled integer reverse recurrence.
                    cur=[int(i==r) for i in range(n)];old=[0]*n
                    for q in range(t-1,d-1,-1):
                        nxt=[sum(int(seq[q][i][j]*4)*cur[i] for i in range(n))-16*old[j] for j in range(n)]
                        old,cur=cur,nxt
                    assert F(cur[s],4**(t-d))==f[r]
                    count+=1
    return count

rng=Random(20261229)
count=0
for k in range(36):
    n=2+k%3;h=2+k%3
    seq=[[[F(rng.choice([-2,-1,0,0,1,2]),4) for j in range(n)] for i in range(n)] for q in range(h)]
    count+=check(seq)
print(f'36 signed asymmetric schedules; {count} exact ordered lifted Fraction and scaled reverse comparisons PASS')
