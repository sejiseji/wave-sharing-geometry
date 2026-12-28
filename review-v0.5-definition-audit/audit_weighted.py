"""Exact-arithmetic small graph, independent of production Rust and Lean.
Synthetic graph, not physical measurement. No external dependencies."""
from fractions import Fraction as F
from collections import deque
import json
from pathlib import Path
N=8
V=tuple(range(N))
# C6 alternating weights, plus a separate edge on vertices 6/7.
W=[[F(0) for _ in V] for _ in V]
for i in range(6):
    j=(i+1)%6
    W[i][j]=W[j][i]=F(1+i%2,10)
W[6][7]=W[7][6]=F(3,20)
rot=tuple((i+2)%6 if i<6 else i for i in V)
ref=tuple((1-i)%6 if i<6 else i for i in V)
swap67=tuple(13-i if i>=6 else i for i in V)
G=[rot,ref,swap67]
def perm_valid(p,w):
    return sorted(p)==list(V) and all(w[p[i]][p[j]]==w[i][j] for i in V for j in V)
assert all(perm_valid(p,W) for p in G)
assert any(rot[ref[i]]!=ref[rot[i]] for i in V)
def matmul(a,b):
    return [[sum((a[i][k]*b[k][j] for k in V),F(0)) for j in V] for i in V]
def matvec(a,v):
    return [sum((a[i][j]*v[j] for j in V),F(0)) for i in V]
def ident():
    return [[F(i==j) for j in V] for i in V]
def lap(w):
    return [[w[i][j]-(sum(w[i]) if i==j else 0) for j in V] for i in V]
def q_matrix(l,beta):
    l2=matmul(l,l)
    return [[2*F(i==j)+l[i][j]-beta*l2[i][j] for j in V] for i in V]
L=lap(W)
assert all(L[i][j]==L[j][i] for i in V for j in V)
D=max(sum(W[i]) for i in V)
lam=2*D
def neighbors(x):
    return [y for y in V if W[x][y]>0]
def bfs(s):
    dist={s:0}; pred={s:None}; q=deque([s])
    while q:
        x=q.popleft()
        for y in neighbors(x):
            if y not in dist:
                dist[y]=dist[x]+1; pred[y]=x; q.append(y)
    return dist,pred
certificates=[]
distances=[]
for s in V:
    d,pred=bfs(s); C=set(d)
    # Whole reachable component is closed under edges: proof of no path
    # to vertices not in C. For the labels of another component use zero;
    # the edge Lipschitz inequality must hold globally, including that component.
    assert all(y in C for x in C for y in neighbors(x))
    lab={i:d.get(i,0) for i in V}
    assert lab[s]==0
    assert all(lab[y] <= lab[x]+1 for x in V for y in neighbors(x))
    distances.append([d.get(r) for r in V])
    for r in V:
        if r not in C:
            certificates.append({"source":s,"receiver":r,"disconnected":True,"closed_component":sorted(C)})
        else:
            rev=[r]
            while rev[-1]!=s:rev.append(pred[rev[-1]])
            path=list(reversed(rev))
            assert len(path)-1==d[r]==lab[r] and path[0]==s and path[-1]==r
            assert all(W[a][b]>0 for a,b in zip(path,path[1:]))
            certificates.append({"source":s,"receiver":r,"distance":d[r],"path":path,"labels":[lab[i] for i in V]})
# Make complete orbit closures by repeated generators plus reciprocity swap;
# as permutations of finite sets, forward iterates include inverses.
def orbit(pair):
    seen={pair}; q=deque([pair])
    while q:
        s,r=q.popleft()
        for new in [(p[s],p[r]) for p in G]+[(r,s)]:
            if new not in seen:seen.add(new);q.append(new)
    return seen
rep={(s,r):min(orbit((s,r))) for s in V for r in V}
for p,q in rep.items():
    assert rep[q]==q
    assert distances[p[0]][p[1]]==distances[q[0]][q[1]]
    assert all(rep[x]==q for x in orbit(p))
def responses(Q,H):
    K={}
    for s in V:
        prev=[F(0)]*N
        cur=[F(i==s) for i in V] # u[-1]=0, u[0]=delta_s
        for t in range(H):
            for r in V: K[s,r,t]=cur[r]
            nxt=[x-y for x,y in zip(matvec(Q,cur),prev)]
            prev,cur=cur,nxt
    return K
def verify(beta,H):
    rho=1 if beta==0 else 2
    Q=q_matrix(L,beta)
    assert lam+beta*lam*lam<4
    assert all(Q[i][j]==Q[j][i] for i in V for j in V)
    assert all(Q[p[i]][p[j]]==Q[i][j] for p in G for i in V for j in V)
    K=responses(Q,H)
    a={}
    for s in V:
        for r in V:
            d=distances[s][r]
            cutoff=H if d is None else min(H,(d+rho-1)//rho)
            a[s,r]=cutoff
            for t in range(H):
                if t<cutoff:assert K[s,r,t]==0
                assert K[s,r,t]==K[rep[s,r][0],rep[s,r][1],t]
                assert K[s,r,t]==K[r,s,t]
                assert all(K[s,r,t]==K[p[s],p[r],t] for p in G)
    assert all(a[p]==a[q] for p,q in rep.items())
    stored={q:[K[q[0],q[1],t] for t in range(a[q],H)] for q in set(rep.values())}
    assert sum(len(v) for v in stored.values())==sum(max(0,H-a[q]) for q in set(rep.values()))
    def decode(s,r,t):
        if t<0: return F(0)
        assert t<H
        q=rep[s,r]
        return F(0) if t<a[(s,r)] else stored[q][t-a[q]]
    for s in V:
        for r in V:
            for t in range(H):assert decode(s,r,t)==K[s,r,t]
    ev=[("independent-a",0,0,F(3,2)),("independent-b",2,1,F(-1,3)),
        ("same-site-distinct-id",0,1,F(2,5)),("separate-component",6,H-1,F(4,7)),
        ("beyond-horizon",4,H,F(8,9))]
    ev=[e for e in ev if e[2]<H] # outside query horizon does not contribute
    old=[F(0)]*N; cur=[F(0)]*N
    for t in range(H):
        nxt=[x-y for x,y in zip(matvec(Q,cur),old)]
        for _,s,d,g in ev:
            if d==t:nxt[s]+=g
        for r in V:
            assert nxt[r]==sum((g*decode(s,r,t-d) for _,s,d,g in ev),F(0))
        old,cur=cur,nxt
    return {"H":H,"beta":str(beta),"rho":rho,"pairs":N*N,"unique_classes":len(stored),
      "direct_coefficients":N*N*H,"saved_coefficients":sum(map(len,stored.values())),
      "exact_zero_prefix_entries":sum(a.values()),"all_pair_time_checks":N*N*H,
      "all_event_observation_checks":N*H,"stability_margin":str(4-lam-beta*lam*lam)}
results=[verify(beta,H) for beta in [F(0),F(1,4)] for H in [2,10]]
# Break one edge weight while keeping it undirected: weighted symmetry fails;
# reciprocity still follows from a symmetric Q.
broken=[r[:] for r in W];broken[1][2]=broken[2][1]=F(7,20)
assert not perm_valid(rot,broken) and not perm_valid(ref,broken)
assert perm_valid(swap67,broken)
QB=q_matrix(lap(broken),F(1,4));KB=responses(QB,4)
assert all(KB[s,r,t]==KB[r,s,t] for s in V for r in V for t in range(4))
assert any(KB[s,r,t]!=KB[rot[s],rot[r],t] for s in V for r in V for t in range(4))
# Exact v0.4 uniform coefficient conversion A>0.
W0=[[F(W[i][j]>0) for j in V] for i in V]
L0=lap(W0);L02=matmul(L0,L0)
A=F(4,25);beta_old=F(1,40)
LW=[[A*L0[i][j] for j in V] for i in V]
beta_new=beta_old/(A*A)
Q_old=[[2*F(i==j)+A*L0[i][j]-beta_old*L02[i][j] for j in V] for i in V]
assert Q_old==q_matrix(LW,beta_new)
out={"vertices":N,"weights":[[str(x) for x in r] for r in W],"automorphisms":[list(p) for p in G],
    "D":str(D),"lambda_upper":str(lam),"distance_certificates":certificates,
    "bench":results,"coefficient_conversion":{"A":str(A),"beta_old":str(beta_old),"beta_new":str(beta_new),"exact_equal":True},
    "nonuniform_weight_gate":{"rot_rejected":True,"refl_rejected":True,"independent_swap67_allowed":True,"reciprocity_retained":True}}
Path("results/audit.json").write_text(json.dumps(out,indent=2)+"\n")
print("PASS 64 distance/closed-component certificates; 3 weighted automorphisms, noncommuting generators")
for r in results:print("PASS",r)
print(f"PASS exact uniform conversion A={A}, beta_old={beta_old}, beta_new={beta_new}")
print("PASS broken weight rejects rotation/reflection; untouched component swap and reciprocity remain valid")
