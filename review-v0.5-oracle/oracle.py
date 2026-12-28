"""Independent exact rational dense-matrix oracle, no Rust code reused.
For a tiny weighted graph: assemble L by row/column definitions, evaluate
matrix recurrence, compute shortest paths using Floyd-Warshall."""
import csv
from fractions import Fraction as F
from pathlib import Path
N=7;H=12
fixtures={
 "cycle":[(0,1,F(1,8)),(1,2,F(1,4)),(2,3,F(1,8)),(3,4,F(1,8)),(4,5,F(1,4)),(5,0,F(1,8))],
 "asym":[(0,1,F(1,8)),(1,2,F(1,4)),(1,3,F(1,16)),(3,4,F(1,8)),(4,5,F(1,4))]}
def mm(a,b):
 return [[sum(a[i][k]*b[k][j] for k in range(N)) for j in range(N)] for i in range(N)]
def sub(a,b):
 return [[a[i][j]-b[i][j] for j in range(N)] for i in range(N)]
def oracle(name,gamma):
 edges=fixtures[name]
 L=[[F(0) for j in range(N)] for i in range(N)]
 I=[[F(i==j) for j in range(N)] for i in range(N)]
 D=[[0 if i==j else N+1 for j in range(N)] for i in range(N)]
 for i,j,w in edges:
  L[i][j]+=w;L[j][i]+=w;L[i][i]-=w;L[j][j]-=w
  D[i][j]=D[j][i]=1
 for k in range(N):
  for i in range(N):
   for j in range(N): D[i][j]=min(D[i][j],D[i][k]+D[k][j])
 L2=mm(L,L)
 Q=[[2*I[i][j]+L[i][j]-gamma*L2[i][j] for j in range(N)] for i in range(N)]
 K=[I,Q]
 for t in range(2,H):K.append(sub(mm(Q,K[-1]),K[-2]))
 radius=2 if gamma else 1
 A=[[H if D[i][j]>N else min(H,(D[i][j]+radius-1)//radius) for j in range(N)] for i in range(N)]
 return K,A
cache={(case,g):oracle(case,g) for case in fixtures for g in (F(0),F(1,8))}
seen=set(); max_error=F(0);zeros=0;nonzeros=0
for row in csv.DictReader(open("results/rust.tsv"),delimiter="\t"):
 case=row["case"];g=F(row["gamma"]);s,r,t,a=map(int,(row["source"],row["receiver"],row["time"],row["start"]))
 key=(case,g,s,r,t);assert key not in seen;seen.add(key)
 K,A=cache[case,g]
 if s==7:
  expect=sum(gain*K[t-delay][r][src] for src,delay,gain in [(0,2,F(1,2)),(4,5,F(-3,4)),(6,0,F(1))] if t>=delay)
 else:
  expect=K[t][r][s]
  assert expect==K[t][s][r]
  assert a==A[s][r]
  if t<a:assert expect==0 and float(row["value"])==0;zeros+=1
 f=float(row["value"]);assert abs(f-float(expect))<1e-12
 max_error=max(max_error,abs(F(f)-expect));nonzeros+=expect!=0
assert len(seen)==2*2*8*7*12
print("PASS",len(seen),"rational oracle comparisons;",zeros,"strict prefix/disconnected zeros;",nonzeros,"nonzero values; exact-rational max error",float(max_error))
