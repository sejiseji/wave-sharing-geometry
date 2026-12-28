#!/usr/bin/env python3
"""Independent exact rational matrix inverse + recurrence and interval checks."""
from fractions import Fraction as F
from pathlib import Path
import csv, struct
N=24; H=12
# Solve a full exact inverse independently of cyclic Thomas/Sherman-Morrison.
L=[[F(2*(i==j)-(j==(i-1)%N)-(j==(i+1)%N)) for j in range(N)] for i in range(N)]
M=[[F(i==j)+F(2,5)*L[i][j] for j in range(N)] for i in range(N)]
aug=[row+[F(i==j) for j in range(N)] for i,row in enumerate(M)]
for j in range(N):
    p=next(k for k in range(j,N) if aug[k][j]);aug[j],aug[p]=aug[p],aug[j]
    aug[j]=[v/aug[j][j] for v in aug[j]]
    for k in range(N):
        if k!=j:
            a=aug[k][j];aug[k]=[v-a*u for v,u in zip(aug[k],aug[j])]
inv=[a[N:] for a in aug]
mul=lambda a,b:[[sum(a[i][k]*b[k][j] for k in range(N)) for j in range(N)] for i in range(N)]
assert mul(M,inv)==[[F(i==j) for j in range(N)] for i in range(N)]
Linv=mul(L,inv)
B0=[[L[i][j]/24+F(5,24)*Linv[i][j] for j in range(N)] for i in range(N)]
u=[1,-1]+[0]*(N-2)
B=[[B0[i][j]+F(u[i]*u[j],32) for j in range(N)] for i in range(N)]
assert B0[0][N//2]!=0 # strict nonlocality
assert all(sum(row)==0 for row in B)
ev=[(2,0,8),(6,3,-4),(14,5,2)]
old=[F(0)]*N; cur=old.copy();hist=[]
for t in range(H):
    if t>0:
        nex=[2*cur[i]-old[i]-sum(B[i][j]*cur[j] for j in range(N)) for i in range(N)]
        old,cur=cur,nex
    for x,d,g in ev:
        if d==t:cur[x]+=F(g,8)
    hist.append(cur.copy())
rows=list(csv.DictReader(open('results/nonlocal-small.csv')))
assert len(rows)==H*4
maxerr={};maxbound={};fallback=0
for row in rows:
    y=hist[int(row['t'])][int(row['receiver'])]
    for k in ['direct','actual','raw_proxy','hybrid']:
        # CSV writes 17 significant decimals, recover exact represented f64.
        x=F(float(row[k])); b=F(float(row[k+'_B']))
        e=abs(y-x);assert e<=b,(k,row,e,b)
        maxerr[k]=max(maxerr.get(k,F(0)),e);maxbound[k]=max(maxbound.get(k,F(0)),b)
        if k!='raw_proxy':assert b<=F(float(1e-3))
    fallback+=F(float(row['raw_proxy_B']))>F(float(1e-3))
print('strict_nonlocal_antipode_coefficient',B0[0][N//2])
print('Fraction exact inclusion',len(rows)*4,'returned/proxy values, fallback',fallback)
for k in maxerr:print(k,'max_exact_error',float(maxerr[k]),'max_certified_bound',float(maxbound[k]))
def decode(bits):return F(struct.unpack('>d',int(bits).to_bytes(8,'big'))[0])
n=0
for row in csv.DictReader(open('results/interval-fixtures.csv')):
    a=[decode(row['a_lo']),decode(row['a_hi'])]
    b=[decode(row['b_lo']),decode(row['b_hi'])]
    op={'add':lambda x,y:x+y,'sub':lambda x,y:x-y,'mul':lambda x,y:x*y}[row['op']]
    values=[op(x,y) for x in a for y in b]
    assert decode(row['lo'])<=min(values) and max(values)<=decode(row['hi'])
    n+=1
print('Fraction exact interval enclosure',n,'operations, subnormal/underflow included')
