"""Exact constant/mean-zero split for fixed-vertex time varying positive graphs.
The graph spectral enclosure is proved analytically in README and independently
checked on small rational compressed Gram matrices here. No physical model.
"""
from fractions import Fraction as F
from math import isqrt
from random import Random
import json

def zeros(n):return [F(0)]*n
def dot(x,y):return sum((a*b for a,b in zip(x,y)),F(0))
def mv(a,x):return [dot(r,x) for r in a]
def plus(x,y):return [a+b for a,b in zip(x,y)]
def sub(x,y):return [a-b for a,b in zip(x,y)]
def mul(g,x):return [g*a for a in x]
def mean(x):return sum(x,F(0))/len(x)
def proj(x):return sub(x,[mean(x)]*len(x))
def norm2(x):return dot(x,x)
def energy(q,x):
    n=len(q);return norm2(x)-dot(x[:n],mv(q,x[n:]))
def lift(q,x):
    n=len(q);return sub(mv(q,x[:n]),x[n:])+x[:n]
def prop(q,i,t,x):
    for a in q[i:t]:x=lift(a,x)
    return x
def infnorm(a):return max(sum(map(abs,r)) for r in a)
def prod(xs):
    p=F(1)
    for x in xs:p*=x
    return p
def sqrt_up(x,scale=1<<24):
    assert x>=0
    a=(x.numerator*scale*scale+x.denominator-1)//x.denominator
    y=isqrt(a)
    if y*y<a:y+=1
    z=F(y,scale);assert z*z>=x;return z
def mat(m,n):return [[F(i==j)*m for j in range(n)] for i in range(n)]

def lap(n,edges):
    a=mat(0,n)
    for i,j,w in edges:
        assert i!=j and 0<=i<n and 0<=j<n and w>0
        a[i][i]+=w;a[j][j]+=w;a[i][j]-=w;a[j][i]-=w
    return a

def q_from_l(l):
    return [sub(x,y) for x,y in zip(mat(2,len(l)),l)]

def psd(a):
    """Exact symmetric elimination; no eigenvalue float approximation."""
    a=[r[:] for r in a]
    assert a==list(map(list,zip(*a)))
    while a:
        n=len(a)
        if any(a[i][i]<0 for i in range(n)):return False
        p=next((i for i in range(n) if a[i][i]>0),None)
        if p is None:return all(x==0 for r in a for x in r)
        rem=[i for i in range(n) if i!=p]
        a=[[a[i][j]-a[i][p]*a[p][j]/a[p][p] for j in rem] for i in rem]
    return True

def gram_restrict(a):
    # Nonorthogonal mean-zero basis e_i-e_last; PSD is invariant under
    # full-rank congruence, not claiming these are eigenvalue coordinates.
    k=len(a)-1
    return [[a[i][j]-a[i][k]-a[k][j]+a[k][k] for j in range(k)] for i in range(k)]

def certificate(n,edges):
    if n<2 or not edges:raise ValueError("no nontrivial connected graph")
    # Fixed vertex IDs, positive weighted edges, valid undirected Laplacian.
    l=lap(n,edges)
    reached={0}
    while True:
        nxt=reached|{j for i,j,w in edges if i in reached}|{i for i,j,w in edges if j in reached}
        if nxt==reached:break
        reached=nxt
    if len(reached)!=n:raise ValueError("disconnected, no positive uniform mean-zero gap")
    # Conservative path inequality with wmin. Could improve using tree path
    # congestion, but this experiment fixes one simple defensible bound.
    ell=2*min(w for _,_,w in edges)/F((n-1)**2)
    U=2*max(l[i][i] for i in range(n))
    if U>=4:raise ValueError("strict upper Laplacian spectrum unproved")
    assert 0<ell<=U
    # Independent exact PSD tests on complement Gram.
    assert psd(gram_restrict([sub(r,s) for r,s in zip(l,mat(ell,n))]))
    assert psd(gram_restrict([sub(r,s) for r,s in zip(mat(U,n),l)]))
    m=max(abs(2-ell),abs(2-U))
    assert m<2
    return q_from_l(l),ell,U,m

def forced(q,u0,prev,fs):
    out=[u0]
    for a,f in zip(q,fs):
        nxt=plus(sub(mv(a,out[-1]),prev),f)
        prev=out[-1];out.append(nxt)
    return out

def check(n,T,seed):
    rng=Random(seed)
    es=[]
    for t in range(T):
        # New connected path order at each tick + optional chord. All weights
        # positive; relatively small maximum weighted degree by construction.
        order=list(range(n));rng.shuffle(order)
        edges=[(i,j,F(1+rng.randrange(3),16)) for i,j in zip(order,order[1:])]
        if n>=4 and t%2:edges.append((order[0],order[-1],F(1,16)))
        es.append(edges)
    cs=[certificate(n,e) for e in es]
    q=[x[0] for x in cs];ells=[x[1] for x in cs];us=[x[2] for x in cs];ms=[x[3] for x in cs]
    al=[1-m/2 for m in ms];be=[1+m/2 for m in ms]
    switch=[1+infnorm([sub(x,y) for x,y in zip(q[j],q[j+1])])/(2*al[j]) for j in range(T-1)]
    raw=[min((1+m)**2,m*m+2) for m in ms]
    # Difference lift bounds after projection into common invariant subspace.
    def C(i,t):return prod(switch[i:t-1])
    def L2(i,t):return prod(raw[i:t])
    def J2(i,t):return F(1) if i==t else min(C(i,t)/al[t-1],L2(i,t))
    def G2(i,t):return F(1) if i==t else min(be[i]*C(i,t)/al[t-1],L2(i,t))
    # Full-space strict margin impossible: Q1=2*1 at every step.
    assert all(mv(a,[F(1)]*n)==[F(2)]*n and infnorm(a)==2 for a in q)
    invariant_checks=energy_checks=0
    for i in range(T):
        for k in range(n+1):
            x=[F(rng.randrange(-9,10),8) for _ in range(n)] if k==n else [F(j==k) for j in range(n)]
            assert proj(mv(q[i],x))==mv(q[i],proj(x));invariant_checks+=1
            v=proj(x)+proj([F(rng.randrange(-7,8),8) for _ in range(n)])
            assert mean(v[:n])==mean(v[n:])==0
            assert al[i]*norm2(v)<=energy(q[i],v)<=be[i]*norm2(v)
            assert energy(q[i],lift(q[i],v))==energy(q[i],v)
            if i+1<T:assert energy(q[i+1],v)<=switch[i]*energy(q[i],v)
            for t in range(i,T+1):
                w=prop(q,i,t,v)
                assert mean(w[:n])==mean(w[n:])==0
                assert norm2(w)<=G2(i,t)*norm2(v);energy_checks+=1
                r=v[:n]
                inj=prop(q,i,t,r+zeros(n))[:n]
                assert norm2(inj)<=J2(i,t)*norm2(r)
    # Compare true and perturbed trajectories, allowing nonzero mean mismatch
    # from input/approximation error. B same constant eigenmode as A.
    obs=cert_plain=cert_correct=nonzero_mean=0;largest=F(0);max_accept=F(0);eps=F(1,8)
    for trial in range(6):
        u0=[F(rng.randrange(-3,4),16) for _ in range(n)];up=zeros(n)
        z0=plus(u0,[F(1,64)]*n) if trial%2==0 else u0[:]
        zp=plus(up,[F(-1,64)]*n) if trial%3==0 else up[:]
        fs=[[F(rng.randrange(-2,3),16) for _ in range(n)] for _ in range(T)]
        bs=[]
        for t,e in enumerate(es):
            e=[(i,j,w+F(1,128)) if k==0 and t%3==0 else (i,j,w) for k,(i,j,w) in enumerate(e)]
            bs.append(q_from_l(lap(n,e)))
        fz=[plus(f,[F(1,128)]*n) if (trial+t)%4==0 else f[:] for t,f in enumerate(fs)]
        u=forced(q,u0,up,fs);z=forced(bs,z0,zp,fz)
        e0=sub(u0,z0);ep=sub(up,zp)
        r=[sub(plus(sub(mv(q[j],z[j]),zp if j==0 else z[j-1]),fs[j]),z[j+1]) for j in range(T)]
        e=forced(q,e0,ep,r)
        assert e==[sub(x,y) for x,y in zip(u,z)]
        p0=proj(e0);pp=proj(ep);x0=p0+pp
        pr=list(map(proj,r));ec=forced(q,p0,pp,pr)
        for t in range(T+1):
            mu=(t+1)*mean(e0)-t*mean(ep)+sum((F(t-j)*mean(r[j]) for j in range(t)),F(0))
            assert mu==mean(e[t])
            assert ec[t]==proj(e[t])
            assert e[t]==plus(ec[t],[mu]*n)
            if mu:nonzero_mean+=1
            # Correct constant component exactly, no claim of local support
            # on dense projected residual. Raw/direct bound fallback if no gap.
            corrected=plus(z[t],[mu]*n)
            assert sub(u[t],corrected)==ec[t]
            bound=sqrt_up(G2(0,t)*norm2(x0))
            if t:bound=min(bound,sqrt_up(energy(q[0],x0)*C(0,t)/al[t-1]))
            bound+=sum((sqrt_up(J2(j+1,t)*norm2(pr[j])) for j in range(t)),F(0))
            for j in range(n):
                assert abs(e[t][j])<=abs(mu)+bound
                error=abs(u[t][j]-corrected[j]);assert error<=bound
                largest=max(largest,error);obs+=1
                if abs(mu)+bound<=eps:cert_plain+=1
                if bound<=eps:cert_correct+=1;max_accept=max(max_accept,error)
                returned=corrected[j] if bound<=eps else u[t][j]
                assert abs(returned-u[t][j])<=eps
    return dict(n=n,T=T,seed=seed,min_gap=str(min(ells)),max_upper=str(max(us)),
       min_alpha=str(min(al)),psd_spectral_checks=2*T,invariant_checks=invariant_checks,energy_growth_checks=energy_checks,
       nonzero_mean_times=nonzero_mean,observations=obs,uncorrected_accept=cert_plain,corrected_accept=cert_correct,
       fallback=obs-cert_correct,max_corrected_actual_error=str(largest),max_accepted_error=str(max_accept),epsilon=str(eps))

def negative():
    # Disconnected graph: extra endpoint mode in the common complement.
    e=[(0,1,F(1,4)),(2,3,F(1,4))]
    l=lap(4,e);q=q_from_l(l);v=[F(1),F(1),F(-1),F(-1)]
    assert mean(v)==0 and mv(q,v)==mul(F(2),v)
    assert energy(q,v+v)==0
    try:certificate(4,e)
    except ValueError: pass
    else:assert False
    # Connected but upper endpoint -2 (no α on complement).
    e2=[(0,1,F(2))];q2=q_from_l(lap(2,e2));w=[F(1),F(-1)]
    assert mv(q2,w)==mul(F(-2),w)
    assert energy(q2,w+mul(F(-1),w))==0
    try:certificate(2,e2)
    except ValueError:pass
    else:assert False
    # Projection densifies a local residual; applying a graph mask to the
    # projected vector without decomposing the original masked residual
    # can destroy the exact cancellation between both components.
    u=[F(1),F(0),F(0),F(0)]
    assert proj(u)==[F(3,4),F(-1,4),F(-1,4),F(-1,4)]
    assert u[3]==0 and proj(u)[3]+mean(u)==0
    return dict(disconnected_extra_endpoint=True,upper_endpoint=True,
       projected_local_residual=[str(x) for x in proj(u)],mean=str(mean(u)))

def main():
    cases=[check(n,T,s) for n,T in [(2,6),(3,8),(4,10),(6,10)] for s in [201,202,203]]
    print(json.dumps(dict(cases=cases,counterexamples=negative()),indent=2))
if __name__=="__main__":main()
