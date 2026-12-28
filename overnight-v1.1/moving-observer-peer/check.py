"""Independent graph, flux recurrence and aggregate-only verification."""
from pathlib import Path
from collections import deque
import csv, statistics, math, hashlib
from fractions import Fraction
base=Path(__file__).resolve().parent.parent/'moving-observer-game'
W,L,H=64,36,160
V=[(x,y) for y in range(L) for x in range(W)]
def room(p): return p[0]>=48 and p[1]<14
def linked(a,b):
    if room(a)!=room(b): return False
    if {a[0],b[0]}=={31,32} and a[1]==b[1]:
        return a[1] in (8,9,10,26,27,28)
    return True
A={p:[q for q in ((p[0]-1,p[1]),(p[0]+1,p[1]),(p[0],p[1]-1),(p[0],p[1]+1)) if (0<=q[0]<W and 0<=q[1]<L and linked(p,q))] for p in V}
def route(x,y,X,Y):
    return [(i,y) for i in range(x,X+1)]+[(X,j) for j in range(y+1,Y+1)]+[(i,Y) for i in range(X-1,x-1,-1)]+[(x,j) for j in range(Y-1,y,-1)]
routes=[route(*r) for r in [(8,8,20,13),(26,8,38,10),(35,23,46,30),(51,4,60,11)]]
S=[(x,10) for x in range(9,17)]+[(22,20),(39,26)]
R=set(sum(routes,[]))
assert len(V)==2304 and sum(map(len,A.values()))//2==4448 and len(R)==130
for r in routes: assert all(b in A[a] for a,b in zip(r,r[1:]+r[:1]))
def dist(s):
    d={s:0};todo=deque([s])
    while todo:
        p=todo.popleft()
        for q in A[p]:
            if q not in d: d[q]=d[p]+1;todo.append(q)
    return d
omitted=sum(min(H,ds.get(r,H)) for s in S for ds in [dist(s)] for r in R)
assert omitted==74828
assert all(not any(p in dist(s) for p in routes[3]) for s in S)
bank=(len(S)*len(R)*H-omitted)*8+len(S)*len(R)*16+2*len(V)*8
assert bank==1123040
print('independent graph',len(V),sum(map(len,A.values()))//2,'sources',len(S),'receivers',len(R),'omitted',omitted,'bank logical B',bank)
# Solve with edge flux scatter, not upstream adjacency fold or bank.
ids={p:i for i,p in enumerate(V)}
edges=[(ids[a],ids[b]) for a in V for b in A[a] if ids[a]<ids[b]]
def step(u,old):
    nxt=[2*x-y for x,y in zip(u,old)]
    for a,b in edges:
        f=(u[b]-u[a])/8
        nxt[a]+=f;nxt[b]-=f
    return nxt
rows=list(csv.DictReader(open(base/'results/observations.csv')))
assert len(rows)==H*4
old=[0.]*len(V);u=old[:];err=0.;shared_err=0.;hits=[0]*4;event_count=0
for t in range(H):
    if t:old,u=u,step(u,old)
    ev=[]
    if t%8==0:
        i=t//8%14;j=min(i,14-i);ev.append(((9+j,10),.7))
    if t in (5,62):ev.append(((22,20),1.))
    if t in (53,109):ev.append(((39,26),-.5))
    event_count+=len(ev)
    for p,g in ev:u[ids[p]]+=g
    for i,r in enumerate(routes):
        p=r[(t+3*i)%len(r)];row=rows[4*t+i]
        assert (int(row['tick']),int(row['npc']),int(row['x']),int(row['y']))==(t,i+1,*p)
        y=u[ids[p]];d=float(row['direct']);s=float(row['shared'])
        assert all(map(math.isfinite,(y,d,s)))
        err=max(err,abs(d-y));shared_err=max(shared_err,abs(s-y))
        assert abs(y-d)<1e-10 and abs(y-s)<1e-10
        hits[i]+=abs(y)>=.05
        if i==3: assert y==d==s==0
assert event_count==24 and hits==[138,100,57,0]
print('independent flux vs stored direct/shared, n',len(rows),'max abs',err,shared_err,'threshold hits',hits)
# Age 1 exact impulse coefficient is w for an edge, 0 for a nonedge (distinct).
def age1(s,r):
    assert s!=r
    return Fraction(1,8) if r in A[s] else Fraction()
assert age1((9,10),(8,10))==Fraction(1,8)
assert age1((9,10),(8,11))==age1((16,10),(8,10))==0
print('exact age1 false receiver/source relocation verified')
# Parse all timing rows and independently verify reported aggregate statistics.
print('source sha256',hashlib.sha256((base/'src/main.rs').read_bytes()).hexdigest())
data=[]
for log in ('run1.log','run2.log'):
    lines=(base/'results'/log).read_text().splitlines()
    assert 'CONTRACT,bad_tick=reject,bad_event_tick=reject,nonfinite_gain=reject,nonadjacent_jump=reject,both_paths=true' in lines
    idx=next(i for i,l in enumerate(lines) if l.startswith('case,rep,'))
    data+=list(csv.DictReader(lines[idx:]))
assert len(data)==20
assert sum(int(r['sessions'])*H*4 for r in data)==76800
for line in csv.DictReader(open(base/'results/summary.csv')):
    vals=[float(r[line['metric']]) for r in data if r['case']==line['case']]
    assert len(vals)==int(line['n'])==10
    for k,x in [('median',statistics.median(vals)),('min',min(vals)),('max',max(vals))]:assert math.isclose(float(line[k]),x,rel_tol=1e-12)
print('log aggregate metrics verified; scalar observations counted',76800)
for case in ('few','many'):
    q=[r for r in data if r['case']==case]
    d,s,p=[statistics.median(float(r[k]) for r in q) for k in ['direct_total_us','shared_total_us','prep_us']]
    print(case,'warm direct/shared',d/s,'optimistic estimated break-even sessions',math.ceil(p/(d-s)*int(q[0]['sessions'])))
print('PASS')
