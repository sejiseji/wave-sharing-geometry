"""Independent exact rational audit of alternate compiled fixtures and interval corners."""
from fractions import Fraction as F
from pathlib import Path
import struct,collections,math,csv
base=Path(__file__).resolve().parent
def dec(s):return F(struct.unpack('>d',int(s).to_bytes(8,'big'))[0])
N=24;H=12
I=lambda i,j:F(i==j)
M=[[I(i,j)+F(2,5)*(2*I(i,j)-I((i-1)%N,j)-I((i+1)%N,j)) for j in range(N)]+[I(i,0)] for i in range(N)]
# Solve one exact column, using fraction elimination; derive others by periodic shift.
for i in range(N):
    pivot=next(j for j in range(i,N) if M[j][i])
    M[i],M[pivot]=M[pivot],M[i];den=M[i][i]
    M[i]=[a/den for a in M[i]]
    for j in range(i+1,N):
        a=M[j][i];M[j]=[x-a*y for x,y in zip(M[j],M[i])]
z=[F(0)]*N
for i in reversed(range(N)):z[i]=M[i][-1]-sum(M[i][j]*z[j] for j in range(i+1,N))
assert all(z[i]+F(2,5)*(2*z[i]-z[(i-1)%N]-z[(i+1)%N])==I(i,0) for i in range(N))
# LM^-1=(5/2)(I-M^-1), a different exact model algebra from original.
B=[[ (2*I(i,j)-I((i-1)%N,j)-I((i+1)%N,j))/24 + F(25,48)*(I(i,j)-z[(i-j)%N]) for j in range(N)] for i in range(N)]
assert B[0][12]!=0
assert all(sum(row)==0 for row in B)
s=[0,1,3,5,9,12,17,23]
cases=[
    (F(0),[(0,0,7),(1,0,-5),(0,0,2),(7,11,-3)]),
    (F(1,16),[(0,0,8),(1,0,-8),(7,2,3),(2,5,-2)]),
    (F(1,2**1074),[(0,0,8),(1,3,-4),(7,1,1)]),
    (F(1,32),[(0,0,1<<30),(0,0,-(1<<30)),(1,1,-1)])
]
solutions=[]
for eps,ev in cases:
    p=[F(0)]*N;u=p[:];hist=[]
    for t in range(H):
        if t:
            v=[2*u[i]-p[i]-sum(B[i][j]*u[j] for j in range(N)) for i in range(N)]
            d=eps*(u[0]-u[1]);v[0]-=d;v[1]+=d;p,u=u,v
        for i,d,g in ev:
            if d==t:u[s[i]]+=F(g,8)
        hist.append(u[:])
    solutions.append(hist)
err=collections.defaultdict(F);bounds=collections.defaultdict(F);count=collections.Counter();unresolved=collections.defaultdict(set);observed=collections.Counter();n=0
for line in (base/'results/alternate-raw.log').read_text().splitlines():
    if 'VAL,' in line:
        _,k,t,r,name,xb,bb,u=line[line.index('VAL,'):].split(',')
        k,t,r=map(int,[k,t,r]);x,b=dec(xb),dec(bb);key=(k,name)
        y=solutions[k][t][r]
        e=abs(x-y)
        assert e<=b,(k,t,r,name,float(e),float(b))
        err[key]=max(err[key],e);bounds[key]=max(bounds[key],b);count[key]+=1
        observed[key]+=b>F(float(1e-12));unresolved[key].add(int(u))
    if 'INT,' in line:
        _,op,*bits=line[line.index('INT,'):].split(',')
        a,b,c,d,lo,hi=map(dec,bits)
        fn={'add':lambda x,y:x+y,'sub':lambda x,y:x-y,'mul':lambda x,y:x*y}[op]
        vals=[fn(x,y) for x in (a,b) for y in (c,d)]
        assert lo<=min(vals)<=max(vals)<=hi
        n+=1
assert sum(count.values())==768 and n==768
for key in sorted(count):
    if key[1]!='raw':assert unresolved[key]=={observed[key]}
    print('case',key,'checks',count[key],'max_error',float(err[key]),'max_bound',float(bounds[key]),'exceeds_tol',observed[key])
print('exact alternate coefficient/output inclusion',sum(count.values()),'exact interval corner inclusion',n)
print('PASS')
