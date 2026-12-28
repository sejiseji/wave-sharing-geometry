"""Independent exact game-fixture integer solver; no audio/network/simulation of real sound."""
from pathlib import Path
from collections import deque
import csv,math,statistics,itertools
base=Path(__file__).resolve().parent.parent/'tdcws-game-hearing-v0.1'
W,L,H=24,16,28;N=W*L
def v(x,y):return y*W+x
def open_door(name,t,y):
    windows={4:(8,18),11:(15,25)}
    ans=y in windows and windows[y][0]<=t<windows[y][1]
    if name=='late' and y==4 and 18<=t<24:return True
    if name=='early' and y==4 and 4<=t<8:return True
    if name=='mixed':
        if y==4 and 12<=t<18:return False
        if y==11 and 12<=t<20:return True
        if y==5 and 15<=t<23:return True
    return ans
def graph(name):
    steps=[]
    for t in range(H):
        edges=[]
        for a in range(N):
            x,y=a%W,a//W
            if x+1<W and (x!=11 or open_door(name,t,y)):edges.append((a,a+1))
            if y+1<L and (y!=7 or x in (4,5,18,19)):edges.append((a,a+W))
        adj=[[] for _ in range(N)]
        for a,b in edges:adj[a].append(b);adj[b].append(a)
        steps.append((edges,[sorted(x) for x in adj]))
    return steps
def routes(g):
    start=[v(8,4),v(15,4),v(8,11),v(15,11)]
    goals=[(v(16,4),v(8,4)),(v(8,4),v(15,4)),(v(16,11),v(8,11)),(v(8,11),v(15,11))]
    routes=[]
    # Current graph only; no future edge schedule in route choice.
    for ph,i in itertools.product(range(4),range(4)):
        p=start[i];r=[p]
        for t,(_,a) in enumerate(g):
            target=goals[i][(t+3*ph)%24>=16]
            dist={target:0};todo=deque([target])
            while todo:
                x=todo.popleft()
                for y in a[x]:
                    if y not in dist:dist[y]=dist[x]+1;todo.append(y)
            p=min((y for y in a[p] if dist.get(y,N+1)<dist.get(p,N+1)),key=lambda y:(dist[y],y),default=p)
            r.append(p)
        routes.append(r)
    return routes
sources=[v(10,4),v(13,4),v(10,11),v(13,11),v(3,3),v(20,13)]
times=[0,4,8,12,18,22]
def events(q):
    return [(sources[(3*q+5*k)%6],times[(2*q+k)%6],-2 if (q+k)%3==0 else 4) for k in range(6)]
def hist(g,ev):
    p=[0]*N;u=[0]*N;res=[]
    for t in range(H+1):
        if t:
            nxt=[8*x-16*y for x,y in zip(u,p)]
            for a,b in g[t-1][0]:
                flux=u[b]-u[a];nxt[a]+=flux;nxt[b]-=flux
            p,u=u,nxt
        for s,d,gain in ev:
            if d==t:u[s]+=gain*4**t
        res.append(u[:])
    return res
def take(h,route,q):return [h[t][route[(q%4)*4+i][t]] for t in range(H+1) for i in range(4)]
def hear(x,t):return abs(x)*64>=4**(t+1)
G={k:graph(k) for k in ('base','late','early','mixed')}
R={k:routes(g) for k,g in G.items()}
allstats={}
for q in range(32):
    old=hist(G['base'],events(q))
    for name in ('late','early','mixed'):
        now=hist(G[name],events(q));a=take(now,R[name],q);b=take(old,R[name],q)
        stats=(sum(x!=0 for x in a),sum(hear(x,i//4) for i,x in enumerate(a)),sum(x!=y for x,y in zip(a,b)),sum(hear(x,i//4)!=hear(y,i//4) for i,(x,y) in enumerate(zip(a,b))))
        allstats[name,q]=stats
        if name=='mixed' and q==0:
            rows=list(csv.DictReader(open(base/'results/example-observations.csv')))
            assert len(rows)==116
            for i,row in enumerate(rows):
                t,j=divmod(i,4);point=R[name][j][t]
                assert (int(row['tick']),int(row['npc']),int(row['x']),int(row['y']))==(t,j+1,point%W,point//W)
                assert math.isclose(float(row['field']),a[i]/4**(t+1),rel_tol=1e-12,abs_tol=1e-15)
                assert (row['hear']=='true')==hear(a[i],t)
        if name=='late' and q==2:
            assert take(old,R['base'],q)[:19*4]==a[:19*4]
# independent unit (scaled by absolute age since launch).
assert hist(G['base'],[(106,0,1)])[6][106]==1640
assert hist(G['base'],[(106,4,1)])[10][106]//4**4==1560
assert hist(G['base'],[(106,0,1)])[20][274]==201121928
assert hist(G['base'],[(274,0,1)])[20][106]==201126632
print('independent exact same-age and reciprocity counterexamples; prefix q<18 independence PASS; CSV exact threshold 116 rows')
data=[]
for fn in ('run1.csv','run2.csv'):
    rows=list(csv.DictReader(open(base/'results'/fn)));assert len(rows)==36
    data+=rows
    for row in rows:
        names=row['variants'].split('+');qc=int(row['queries'])
        stats=[sum(allstats[name,q][i] for name in names for q in range(qc)) for i in range(4)]
        assert stats==[int(row[k]) for k in ('nonzero_outputs','hearing_true','stale_changed_outputs','stale_threshold_flips')]
        slots=6*sum(H+1-d for d in times)*N
        assert int(row['base_B'])==slots*16
        assert int(row['fresh_B'])==slots*16*len(names)
        assert int(row['projected_B'])==(36*(H+1)*16*16+36*16+16*(H+1)*8)*len(names)
        assert int(row['overlay_B'])==int(row['base_B'])+int(row['changed_rows'])*32
        assert int(row['changed_rows'])<=int(row['recomputed_rows'])
for row in csv.DictReader(open(base/'results/summary.csv')):
    v=[float(r[row['metric']]) for r in data if r['variants']==row['variants'] and r['queries']==row['queries']]
    assert len(v)==int(row['n'])==8
    for k,x in [('median',statistics.median(v)),('min',min(v)),('max',max(v))]:assert math.isclose(float(row[k]),x,rel_tol=1e-12)
print('summary all median/min/max columns verified')
keys=['direct_ms','cone_ms','fresh_cold_ms','projected_cold_ms','overlay_cold_ms','overlay_warm_with_schedule_ms','overlay_warm_ms']
for names,qc in itertools.product(('late','early','late+early+mixed'),(1,8,32)):
    group=[r for r in data if r['variants']==names and int(r['queries'])==qc]
    print(names,qc,*[round(statistics.median(float(r[k]) for r in group),4) for k in keys], 'nonzero/true/stale/flips',[group[0][k] for k in ('nonzero_outputs','hearing_true','stale_changed_outputs','stale_threshold_flips')])
print('PASS 96 independent exact sessions /',96*116,'actual observations, matching stale values, all 72 log rows')
