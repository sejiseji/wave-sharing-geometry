from random import Random
from fractions import Fraction as Q
from itertools import product
import json
r=Random(2027010344)
def dot(a,b):return sum((x*y for x,y in zip(a,b)),Q())
def mv(A,x):return [dot(row,x) for row in A]
def rm(o,A):return [dot(o,col) for col in zip(*A)]
def add(a,b):return [x+y for x,y in zip(a,b)]
def mat(n,m):return [[Q(r.randint(-3,3),r.randint(1,4)) for _ in range(m)] for _ in range(n)]
N=0;cases=400;exactends=0;maxwidth=0
for _ in range(cases):
 n=r.randrange(1,5);m=r.randrange(1,5);T=r.randrange(0,6)
 A=[mat(n,n) for _ in range(T)];R=[mat(n,m) for _ in range(T+1)];o=mat(1,n)[0]
 w=o[:];a=rm(w,R[T])
 for t in reversed(range(T)):
  w=rm(w,A[t]);a=add(a,rm(w,R[t]))
 caps=[Q(r.randrange(1,7),r.randrange(1,5)) for _ in range(m)];bound=sum(abs(x)*c for x,c in zip(a,caps))
 maxerr=Q()
 for sign in product([-1,1],repeat=m):
  d=[c*s for c,s in zip(caps,sign)];e=mv(R[0],d)
  for t in range(T):e=add(mv(A[t],e),mv(R[t+1],d))
  z=dot(o,e);assert z==dot(a,d) and abs(z)<=bound
  maxerr=max(maxerr,abs(z));N+=1
 assert maxerr==bound;exactends+=1;maxwidth=max(maxwidth,m)
print(json.dumps({'seed':2027010344,'cases':cases,'endpoint_combinations':N,'attained_bounds':exactends,'max_source_dimension':maxwidth},indent=2))
