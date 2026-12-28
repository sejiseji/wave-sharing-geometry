"""Exact rational row-basis study, not a Rust speed or memory benchmark.
K(s,r,t) is a finite response tensor. Restrict to certified response
representatives, then factor their time traces with original rows as bases."""
from fractions import Fraction as F
import math, csv, collections
from pathlib import Path

def eye(n):return [[F(i==j) for j in range(n)] for i in range(n)]
def matmul(a,b):
 n=len(a);return [[sum(a[i][k]*b[k][j] for k in range(n) if a[i][k] and b[k][j]) for j in range(n)] for i in range(n)]
def responses(n,edges,H):
 q=[[F(2*(i==j)) for j in range(n)] for i in range(n)]
 nbr=[[] for i in range(n)]
 for a,b,w in edges:
  q[a][b]+=w;q[b][a]+=w;q[a][a]-=w;q[b][b]-=w
  nbr[a].append(b);nbr[b].append(a)
 mats=[eye(n)]
 if H>1:mats.append(q)
 for t in range(2,H):
  x=matmul(q,mats[-1]);mats.append([[x[i][j]-mats[-2][i][j] for j in range(n)] for i in range(n)])
 dists=[]
 for s in range(n):
  dist=[H]*n;dist[s]=0;walk=collections.deque([s])
  while walk:
   i=walk.popleft()
   for j in nbr[i]:
    if dist[j]==H and dist[i]+1<H:dist[j]=dist[i]+1;walk.append(j)
  dists.append(dist)
 return mats,dists
def factor(rows):
 es=[];basis=[];reps=[]
 for i,row in enumerate(rows):
  residual=list(row); c=[F(0)]*len(basis)
  for pivot,e,r in es:
   f=residual[pivot]
   if f:
    residual=[a-f*b for a,b in zip(residual,e)]
    for k,v in enumerate(r):c[k]+=f*v
  if not any(residual):
   reps.append(c);continue
  pivot=next(j for j,v in enumerate(residual) if v)
  val=residual[pivot]
  rep=[-x/val for x in c]+[1/val]
  es.append((pivot,[x/val for x in residual],rep))
  basis.append(i);reps.append([F(0)]*(len(basis)-1)+[F(1)])
 for c in reps:c.extend([F(0)]*(len(basis)-len(c)))
 return basis,reps
def fbits(x):
 return abs(x.numerator).bit_length()+x.denominator.bit_length()+1
def one(name,n,ed,perms,H):
 mats,d=responses(n,ed,H)
 pairs=sorted({min((p[i],p[j]) if p[i]<=p[j] else (p[j],p[i]) for p in perms) for i in range(n) for j in range(n)})
 rows=[[m[j][i] for m in mats] for i,j in pairs]
 starts=[min(H,d[i][j]) for i,j in pairs]
 for i in range(n):
  for j in range(n):
   rep=min(tuple(sorted((p[i],p[j]))) for p in perms)
   ri=pairs.index(rep)
   assert all(m[j][i]==x for m,x in zip(mats,rows[ri]))
   assert d[i][j]==starts[ri]  # H sentinel for beyond/disconnected
 for a,row in zip(starts,rows):assert all(x==0 for x in row[:a])
 b,coeff=factor(rows);B=[rows[i] for i in b]
 maxabs=0.;cancel=0.;nonfinite=0;falsezero=0
 for row,c in zip(rows,coeff):
  for t,truth in enumerate(row):
   vals=[x*y[t] for x,y in zip(c,B) if x]
   assert sum(vals)==truth
   fa=sum(float(x)*float(y[t]) for x,y in zip(c,B) if x)
   if not math.isfinite(fa):nonfinite+=1;continue
   maxabs=max(maxabs,abs(fa-float(truth)))
   if truth==0 and fa!=0:falsezero+=1
   if truth:cancel=max(cancel,float(sum(abs(x) for x in vals)/abs(truth)))
 basis_payload=sum(H-starts[i] for i in b)
 coeff_n=sum(1 for c in coeff for v in c if v)
 basis_bits=sum(fbits(x) for i in b for x in rows[i][starts[i]:])+sum(fbits(v) for c in coeff for v in c if v)
 orig_payload=sum(H-a for a in starts)
 orig_bits=sum(fbits(v) for a,row in zip(starts,rows) for v in row[a:])
 return [name,n,H,len(rows),len(b),orig_payload,basis_payload,coeff_n,basis_payload+coeff_n,orig_bits,basis_bits,maxabs,cancel,falsezero,nonfinite]
cases=[]
def path(n,weights,name):
 return (name,n,[(i,i+1,w) for i,w in enumerate(weights)],[list(range(n)),list(reversed(range(n)))] if weights==list(reversed(weights)) else [list(range(n))])
n=10
cases.append(path(n,[F(1,8)]*(n-1),'path_sym'))
cases.append(path(n,[F((i*3%7)+1,64) for i in range(n-1)],'path_asym'))
cases.append(path(n,[F(1,8)]*(n-2)+[F(1,2**24)],'weak_edge'))
n=12;cases.append(('ring',n,[(i,(i+1)%n,F(1,8)) for i in range(n)],[[ (i+k)%n for i in range(n)] for k in range(n)]))
n=9;cases.append(('grid3x3',n,[(i,i+1,F(1,8)) for i in range(n) if i%3<2]+[(i,i+3,F(1,8)) for i in range(n) if i//3<2],[[i for i in range(n)],[i//3*3+2-i%3 for i in range(n)],[ (2-i//3)*3+i%3 for i in range(n)],[8-i for i in range(n)]]))
fields=['case','n','H','representative_rows','rank','CQWS_suffix_scalars','basis_suffix_scalars','nonzero_mix_scalars','basis_total_scalars','CQWS_rational_payload_bits','basis_rational_payload_bits','f64_max_abs_error','worst_abs_term_cancellation_ratio','exact_zero_with_nonzero_f64','nonfinite_f64_count']
with open('results/basis.csv','w') as f:
 w=csv.writer(f);w.writerow(fields)
 for name,n,ed,perms in cases:
  for H in [12,32,64]:
   row=one(name,n,ed,perms,H);w.writerow(row);print(*row,sep='\t')
