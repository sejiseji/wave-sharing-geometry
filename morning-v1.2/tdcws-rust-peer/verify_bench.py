"""Independent benchmark metadata and exact dirty/reuse accounting."""
from pathlib import Path
import csv,math
base=Path(__file__).resolve().parent.parent/'tdcws-rust-v0.1'
def graph(n,h):
    return [{(r,r):5+q%2 for r in range(n)}|{(r,(r+n-1)%n):1 for r in range(n)}|{(r,(r+1)%n):-1 if q%3==0 else 2 for r in range(n)} for q in range(h)]
def change(B,n,h,case):
    A=[m.copy() for m in B];r=n//2
    if 'late' in case:
        A[h-3].pop((r,(r+1)%n));A[h-3][r,r]-=1
    elif 'early' in case:A[1][r,0]=1
    else:
        for q,m in enumerate(A):
            for (r,c),w in list(m.items()):
                if r%2==q%2:m[r,c]=-1 if w==1 else (w-1 or 1)
    return A
def calculate(row):
    n,h,nk=map(int,(row['n'],row['h'],row['launches']))
    B=graph(n,h);A=change(B,n,h,row['case'])
    ds=[{k for k in a.keys()|b.keys() if a.get(k,0)!=b.get(k,0)} for a,b in zip(A,B)]
    tot=dirty=changed=rn=rz=0
    def step(m,u,p):
        v=[-16*x for x in p]
        for (r,c),w in m.items():v[r]+=w*u[c]
        return v
    for i in range(nk):
        s,d=(i*17)%n,i%5
        u=[int(r==s) for r in range(n)];v=u[:];p=[0]*n;q=p[:]
        D=set();prior=set()
        for t in range(d,h+1):
            for r in range(n):
                tot+=1;dirty+=r in D;changed+=u[r]!=v[r]
                if r not in D:
                    assert u[r]==v[r];rn+=u[r]!=0;rz+=u[r]==0
            if t<h:
                nxt={r for r,c in A[t] if c in D}|prior|{r for r,c in ds[t] if u[c]}
                prior,D=D,nxt
                p,u=u,step(B[t],u,p)
                q,v=v,step(A[t],v,q)
    return dict(cache_bytes=16*tot,reused_nonzero=rn,reused_zero=rz,possible_changed=dirty,changed=changed,delta_entries=sum(map(len,ds)),queries=2*nk if row['case'].endswith('sparse') else tot)
for row in csv.DictReader(open(base/'results/bench.csv')):
    expected=calculate(row)
    for k,v in expected.items():assert int(row[k])==v,(row['case'],k,row[k],v)
    print(row['case'],row['launches'],expected)
repeat=list(csv.DictReader(open(base/'results/bench-repeat.csv')))
first=list(csv.DictReader(open(base/'results/bench.csv')))
for a,b in zip(first,repeat):
    assert all(a[k]==b[k] for k in a if not k.endswith('_us'))
    assert all(math.isfinite(float(b[k])) and float(b[k])>=0 for k in b if k.endswith('_us'))
print('PASS exact six benchmark workloads, all non-time metrics match repeated process')
