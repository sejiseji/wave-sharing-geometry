"""Finite exact-rational oracle of the TECWS conditional bounds.
No floating point arithmetic in any checks. Not physical validation.
"""
from fractions import Fraction as F
from math import isqrt
from functools import lru_cache
from random import Random
import json

def zeros(n):return [F(0)]*n
def dot(x,y):return sum((a*b for a,b in zip(x,y)),F(0))
def mv(a,x):return [dot(r,x) for r in a]
def mm(a,b):return [[dot(r,c) for c in zip(*b)] for r in a]
def plus(x,y):return [a+b for a,b in zip(x,y)]
def sub(x,y):return [a-b for a,b in zip(x,y)]
def times(g,x):return [g*a for a in x]
def norm2(x):return dot(x,x)
def energy(a,x):
    n=len(a);u,v=x[:n],x[n:]
    return norm2(x)-dot(u,mv(a,v))
def lift(a,x):
    n=len(a);return sub(mv(a,x[:n]),x[n:])+x[:n]
def infnorm(a):return max(sum(map(abs,r)) for r in a)
def symmetric(a):return a==list(map(list,zip(*a)))
def delta(a,b):return infnorm([sub(x,y) for x,y in zip(a,b)])
def unit(n,s):return [F(i==s) for i in range(n)]
def prod(xs):
    q=F(1)
    for x in xs:q*=x
    return q
def sqrt_up(x,scale=1<<24):
    assert x>=0
    # ceil(sqrt(x)*scale) using exact integer arithmetic. Not IEEE proof.
    a=(x.numerator*scale*scale+x.denominator-1)//x.denominator
    y=isqrt(a)
    if y*y<a:y+=1
    z=F(y,scale);assert z*z>=x
    return z

def setup(q):
    assert q and all(symmetric(a) for a in q)
    ms=list(map(infnorm,q))
    if any(m>=2 for m in ms):raise ValueError("strict margin absent")
    al=[1-m/2 for m in ms];be=[1+m/2 for m in ms]
    c=[1+delta(q[j],q[j+1])/(2*al[j]) for j in range(len(q)-1)]
    raw=[min((1+m)**2,m*m+2) for m in ms] # rational squared lift bound
    return al,be,c,raw
def propagate(q,i,t,x):
    for a in q[i:t]:x=lift(a,x)
    return x

def forced(q,u0,prev,fs):
    out=[u0]
    for a,f in zip(q,fs):
        u1=plus(sub(mv(a,out[-1]),prev),f)
        prev=out[-1];out.append(u1)
    return out

def check(label,q,b,seed):
    n=len(q[0]);T=len(q);rng=Random(seed)
    al,be,c,raw=setup(q)
    def switch(i,t):return prod(c[i:t-1]) if t>i else F(1)
    def rb(i,t):return prod(raw[i:t])
    def gb(i,t):
        if i==t:return F(1)
        return be[i]*switch(i,t)/al[t-1]
    def jb(i,t):
        if i==t:return F(1)
        # Injection (r,0) has E_Q=||r||² under any Q.
        return switch(i,t)/al[t-1]
    def static(i,t):return i==t or all(a==q[i] for a in q[i:t])
    def jbest(i,t):
        vals=[jb(i,t),rb(i,t)]
        if static(i,t):vals.append(F((t-i+1)**2))
        return min(vals)
    def reach(i,t,s):
        cur={s};prev=set()
        for a in q[i:t]:
            nxt=cur|prev|{r for r in range(n) for x in cur if a[r][x]}
            prev,cur=cur,nxt
        return cur
    @lru_cache(None)
    def ps(i,t,s):return propagate(q,i,t,unit(n,s)+zeros(n))[:n]
    @lru_cache(None)
    def supp(i,t,s):return reach(i,t,s)
    energy_checks=0;squared_checks=0;zero_coeff=0;coeffs=0
    tighter_energy=0;tighter_raw=0;same=0;static_wins=0
    noncommuting=any(mm(a,d)!=mm(d,a) for a,d in zip(q,q[1:]))
    for i in range(T+1):
      for t in range(i,T+1):
        for s in range(n):
            # independent second-order recurrence vs lifted product.
            u=unit(n,s);v=zeros(n)
            for a in q[i:t]:v,u=u,sub(mv(a,u),v)
            p=ps(i,t,s);assert p==u
            assert norm2(p)<=min(jb(i,t),rb(i,t))
            if static(i,t):assert norm2(p)<=F((t-i+1)**2)
            for r,x in enumerate(p):
                if r not in supp(i,t,s):assert x==0;zero_coeff+=1
                coeffs+=1
        if t>i:
            if jb(i,t)<rb(i,t):tighter_energy+=1
            elif jb(i,t)>rb(i,t):tighter_raw+=1
            else:same+=1
            if static(i,t) and F((t-i+1)**2)<min(jb(i,t),rb(i,t)):static_wins+=1
        for k in range(2*n+2):
            x=unit(2*n,k) if k<2*n else [F(rng.randrange(-7,8),8) for _ in range(2*n)]
            if i<T:
                ex=energy(q[i],x)
                assert al[i]*norm2(x)<=ex<=be[i]*norm2(x)
                assert energy(q[i],lift(q[i],x))==ex;energy_checks+=1
                if i+1<T:assert energy(q[i+1],x)<=c[i]*ex;energy_checks+=1
            y=propagate(q,i,t,x)
            assert norm2(y)<=min(gb(i,t),rb(i,t))*norm2(x)
            if t>i:
                assert energy(q[t-1],y)<=energy(q[i],x)*switch(i,t)
            squared_checks+=1
    # Same signed delayed events on both independent models with arbitrary
    # initial mismatch. f_{j+1} enters the first component at time j+1.
    residual_observations=0;mask_improved=0;static_cert_improved=0
    global_accept=masked_accept=0;max_acc=F(0);max_error=F(0)
    eps=F(1,8)
    for k in range(8):
        initial=unit(n,rng.randrange(n)) if k%2 else zeros(n)
        prev=zeros(n)
        z0=plus(initial,times(F(1,64),unit(n,rng.randrange(n)))) if k%3==0 else initial
        zp=times(F(-1,64),unit(n,rng.randrange(n))) if k%4==0 else prev
        fs=[zeros(n) for _ in range(T)]
        for j in range(4):
            age=rng.randrange(T);s=rng.randrange(n);g=rng.choice([F(-2),F(-1,4),F(1),F(3,4)])
            fs[age][s]+=g
        u=forced(q,initial,prev,fs);z=forced(b,z0,zp,fs)
        rs=[sub(plus(sub(mv(a,z[j]),(zp if j==0 else z[j-1])),fs[j]),z[j+1]) for j,a in enumerate(q)]
        assert rs==[sub(mv(a,z[j]),mv(b[j],z[j])) for j,a in enumerate(q)]
        e0=sub(initial,z0);ep=sub(prev,zp);x0=e0+ep
        echeck=forced(q,e0,ep,rs)
        assert echeck==[sub(x,y) for x,y in zip(u,z)]
        for t in range(T+1):
            # Exact ordered Duhamel reconstruction, independent lifted terms.
            ey=propagate(q,0,t,x0)
            for j in range(t):ey=plus(ey,propagate(q,j+1,t,rs[j]+zeros(n)))
            assert ey[:n]==echeck[t]
            ub=sqrt_up(min(gb(0,t)*norm2(x0),rb(0,t)*norm2(x0)))
            if t>0:ub=min(ub,sqrt_up(energy(q[0],x0)*switch(0,t)/al[t-1]))
            if static(0,t):
                tighter=(t+1)*sqrt_up(norm2(e0))+t*sqrt_up(norm2(ep))
                if tighter<ub:static_cert_improved+=1
                ub=min(ub,tighter)
            gbnd=ub+sum((sqrt_up(jbest(j+1,t)*norm2(rs[j])) for j in range(t)),F(0))
            for r in range(n):
                # Exact support cone: only residual components that could
                # reach r under the true ordered Q sequence contribute.
                mbnd=ub
                masked_value=propagate(q,0,t,x0)[r]
                for j in range(t):
                    masked=[v if r in supp(j+1,t,s) else F(0) for s,v in enumerate(rs[j])]
                    mbnd+=sqrt_up(jbest(j+1,t)*norm2(masked))
                    masked_value+=propagate(q,j+1,t,masked+zeros(n))[r]
                err=abs(echeck[t][r]);assert masked_value==echeck[t][r]
                assert err<=mbnd<=gbnd
                assert abs(u[t][r]-z[t][r])<=mbnd
                max_error=max(max_error,err);residual_observations+=1
                if mbnd<gbnd:mask_improved+=1
                if gbnd<=eps:global_accept+=1
                if mbnd<=eps:masked_accept+=1;max_acc=max(max_acc,err)
                returned=z[t][r] if mbnd<=eps else u[t][r]
                assert abs(u[t][r]-returned)<=eps
    # Independently certify each signed, absolute-time impulse before
    # superposition. Different injection times are different kernels.
    event_cert_observations=0
    events=[(j%(T+1),j%n,g) for j,g in enumerate([F(2),F(-1),F(-1,2),F(3,4)])]
    def bp(i,t,s):return propagate(b,i,t,unit(n,s)+zeros(n))[:n]
    for t in range(T+1):
      for r in range(n):
        diff=F(0);bound=F(0)
        for i,s,g in events:
            if i>t:continue
            kernelerr=ps(i,t,s)[r]-bp(i,t,s)[r]
            ecap=F(0)
            for j in range(i,t):
                rr=sub(mv(q[j],bp(i,j,s)),mv(b[j],bp(i,j,s)))
                masked=[v if r in supp(j+1,t,x) else F(0) for x,v in enumerate(rr)]
                ecap+=sqrt_up(jbest(j+1,t)*norm2(masked))
            assert abs(kernelerr)<=ecap
            diff+=g*kernelerr;bound+=abs(g)*ecap
        assert abs(diff)<=bound;event_cert_observations+=1
    return dict(label=label,n=n,steps=T,noncommuting=noncommuting,energy_checks=energy_checks,
      squared_checks=squared_checks,coefficient_checks=coeffs,structural_zero_coefficients=zero_coeff,
      injection_energy_tighter=tighter_energy,injection_raw_tighter=tighter_raw,injection_equal=same,
      static_cheb_strictly_tighter=static_wins,static_initial_bound_improved=static_cert_improved,
      residual_observations=residual_observations,mask_tighter=mask_improved,
      signed_impulse_observations=event_cert_observations,
      global_accept=global_accept,mask_accept=masked_accept,exact_fallback=residual_observations-masked_accept,
      max_accepted_error=str(max_acc),max_actual_error=str(max_error),epsilon=str(eps))

def model(n,T,kind,seed):
    rng=Random(seed)
    def a(t):
        x=[[F(0)]*n for _ in range(n)]
        for i in range(n):
            if kind=="static":x[i][i]=F(1,2)
            elif kind=="slow":x[i][i]=F(1,2)+F((t+i)%4,32)
            elif kind=="switch":x[i][i]=F(3 if (t+i)%2==0 else -3,2)
            elif kind=="moving":x[i][i]=F(1,4)
        if kind!="switch":
            for i in range(n-1):
                if kind=="moving" and (i+t)%3==0:continue
                w=F(1+(i%2),8)
                x[i][i+1]=x[i+1][i]=w
        return x
    q=[a(t) for t in range(T)]
    b=[[r[:] for r in a] for a in q]
    # Deliberately perturb only a few coefficients and timesteps, exact.
    for t in range(T):
        if t%3==0:
            i=rng.randrange(n);b[t][i][i]+=F(1,64)
    return q,b

def negative():
    # Alternating strict stable scalars: 2-step lift has eigenvalues -4,-1/4.
    p=[[F(3,2)]];m=[[F(-3,2)]]
    x=[F(2),F(-1)];q=[p,m]*6;setup(q)
    assert propagate(q,0,2,x)==times(-4,x)
    assert propagate(q,0,12,x)==times(4**6,x)
    # Even zero margin case has semidefinite, not positive energy.
    endpoint=[[F(2)]]
    assert energy(endpoint,[F(1),F(1)])==0
    try:setup([endpoint])
    except ValueError:pass
    else:assert False
    # Time-dependent symmetric matrices are not reciprocal on same order.
    z=F(0);w=F(1,4)
    a=[[z,w,z],[w,z,z],[z,z,z]]
    b=[[z,z,z],[z,z,w],[z,w,z]]
    q2=[a,b];setup(q2)
    u=propagate(q2,0,2,unit(3,0)+zeros(3))[:3]
    v=propagate(q2,0,2,unit(3,2)+zeros(3))[:3]
    assert u[2]==w*w and v[0]==0
    # Fixed endpoint coefficient has linear growth; raw finite-product
    # bound is still possible without positive energy.
    assert propagate([endpoint]*4,0,4,[F(1),F(0)])[0]==5
    # A shifted source event need not have the same kernel at the same age.
    q3=[[[F(1,2)]],[[F(1)]]]
    assert propagate(q3,0,1,[F(1),F(0)])[0]!=propagate(q3,1,2,[F(1),F(0)])[0]
    # Positive edge weights, common constant eigenmode separated. The
    # difference-mode recurrence nonetheless grows under switching.
    ws=[F(1,8),F(1,8),F(7,8)]
    qs=[2-2*w for w in ws];assert all(abs(q)<2 for q in qs)
    m2=[[F(1),F(0)],[F(0),F(1)]]
    for q in qs:m2=mm([[q,F(-1)],[F(1),F(0)]],m2)
    tr=m2[0][0]+m2[1][1];det=m2[0][0]*m2[1][1]-m2[0][1]*m2[1][0]
    assert tr==F(-191,64) and det==1 and tr < -2
    return dict(positive_edge_period_trace=str(tr),positive_edge_period_det=str(det),shifted_kernel_counterexample=["1/2","1"],alternating_two_step_eigenvalue="-4",six_period_growth="4096",endpoint_energy_zero=True,
      same_order_reciprocity_counterexample=[str(u[2]),str(v[0])])
def main():
    cases=[]
    for k,kind in enumerate(["static","slow","switch","moving"]):
      for n,T in [(2,6),(3,8),(4,10)]:
        q,b=model(n,T,kind,17+n+10*k)
        cases.append(check(kind,q,b,31+n+10*k))
    q=[[[F(63,32),F(0)],[F(0),F(63,32)]] for _ in range(6)]
    b=[[r[:] for r in a] for a in q];b[0][0][0]+=F(1,64)
    cases.append(check("static_near_endpoint",q,b,99))
    print(json.dumps(dict(cases=cases,counterexamples=negative()),indent=2))
if __name__=="__main__":main()
