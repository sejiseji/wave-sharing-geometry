"""Deterministic arbitrary-precision Fraction reference; no Rust arithmetic used."""
from fractions import Fraction as Q
import random,pathlib,json
P=pathlib.Path(__file__).parent
r=random.Random(0x906172)
H=4
cases=[]
def add(label,A,B,x,u,c0,c1):
 A=list(map(Q,A));B=list(map(Q,B));x=list(map(Q,x));u=list(map(Q,u));c0=list(map(Q,c0));c1=list(map(Q,c1));
 def mv(a,nr,nc,y):return [sum((a[i*nc+j]*y[j] for j in range(nc)),Q(0)) for i in range(nr)]
 traj=[x];
 for z in u:traj.append([v+w for v,w in zip(mv(A,2,2,traj[-1]),mv(B,2,1,[z]))])
 cases.append(dict(label=label,A=A,B=B,x=x,u=u,c0=c0,c1=c1,observations={str(t):{'full':traj[t],'first':mv(c0,1,2,traj[t]),'second':mv(c1,2,2,traj[t])} for t in range(H+1)}))
def f(n=9):return Q(r.randrange(-n,n+1),r.choice((2,3,5,7,11)))
for j in range(128):
 # Diagonal dynamics retains a hidden state under first observation. Nonzero
 # output and input fractions span five denominators; no exact result injected.
 a=f();b=f();x=[f(),f()];B=[f(),f()];u=[f() for _ in range(H)];c0=[Q(1,2),0];c1=[0,Q(1,3),0,Q(-5,7)];add(f'ordinary-{j:03}',[a,0,0,b],B,x,u,c0,c1)
# Deliberately extreme finite-width inputs: admissible rational operands but
# arithmetic can become unrepresentable. Known exact truth remains Fraction.
D=2**62;N=2**110
add('den-limit-hidden',[1,0,0,Q(1,D)],[0,0],[Q(2,3),Q(1,D)],[0]*H,[1,0],[0,1,0,Q(1,2)])
add('numerator-limit-hidden',[1,0,0,2],[0,0],[Q(-3,7),N],[0]*H,[1,0],[0,1,0,Q(-1,2)])
add('near-den-boundary-cancel',[1,0,0,1],[Q(1,D),Q(1,D)],[Q(-1,D),Q(1,D)],[1,-1,1,-1],[1,0],[0,1,0,-1])
add('near-den-boundary-coprime',[1,0,0,1],[Q(1,D-1),Q(1,D-1)],[Q(1,D),Q(1,D)],[1,-1,1,-1],[1,0],[0,1,0,-1])
add('near-num-boundary-cancel',[1,0,0,1],[-1,1],[N-1,-N+1],[1,-1,1,-1],[1,0],[0,1,0,-1])
add('intermediate-cross-product',[1,0,0,1],[Q(N-1,D-1),Q(-N+1,D-1)],[Q(N-1,D),Q(-N+1,D)],[1,-1,1,-1],[1,0],[0,1,0,-1])
# Two hidden overflows are specifically achievable after entering bounded at t0.
add('hidden-overflow-after-entry',[1,0,0,2],[0,0],[Q(1,7),N//2],[0]*H,[1,0],[0,1,0,-1])
add('hidden-den-after-entry',[1,0,0,Q(1,2)],[0,0],[Q(-2,5),Q(1,D//2)],[0]*H,[1,0],[0,1,0,-1])

def fmt(x): return f'{x.numerator}/{x.denominator}'
with open(P/'fixtures.txt','w') as out:
 for c in cases:
  out.write(c['label']+' '+ ' '.join(fmt(v) for name in ('A','B','x','u','c0','c1') for v in c[name])+'\n')
with open(P/'truth.json','w') as out:json.dump({c['label']:{t:{k:list(map(fmt,v)) for k,v in x.items()} for t,x in c['observations'].items()} for c in cases},out,sort_keys=True,indent=2)
print(f'{len(cases)} independent arbitrary-precision fraction cases')
