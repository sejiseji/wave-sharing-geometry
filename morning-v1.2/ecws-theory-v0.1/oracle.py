"""Independent exact-rational oracle for ECWS-011 finite-model certificates.

No approximate floats enter the acceptance decisions. No physical model is
asserted. The Rust experiment is independent of this oracle.
"""
from fractions import Fraction as F
from math import comb
import json, random

def dot(a,b): return sum((x*y for x,y in zip(a,b)), F(0))
def matvec(A,x): return [dot(row,x) for row in A]
def matmul(A,B): return [[dot(a,b) for b in zip(*B)] for a in A]
def trans(A): return [list(x) for x in zip(*A)]
def add(A,B): return [[a+b for a,b in zip(x,y)] for x,y in zip(A,B)]
def sub(A,B): return [[a-b for a,b in zip(x,y)] for x,y in zip(A,B)]
def ident(n): return [[F(i==j) for j in range(n)] for i in range(n)]
def zero(n): return [[F(0) for _ in range(n)] for _ in range(n)]
def l1(x): return sum(map(abs,x), F(0))
def infnorm(A): return max(map(l1,A))
def stable(A): return A==trans(A) and infnorm(A)<=2
def edge(A,i,j,w):
    A[i][i]-=w; A[j][j]-=w; A[i][j]+=w; A[j][i]+=w
def ring(n,w):
    A=[[2*a for a in row] for row in ident(n)]
    for i in range(n): edge(A,i,(i+1)%n,w)
    return A
def responses(A,H):
    before=zero(len(A)); now=ident(len(A)); states=[now]
    for _ in range(H):
        after=sub(matmul(A,now),before)
        states.append(after);before,now=now,after
    return states
def check(A,B,H,seed,query_n=24):
    assert stable(A) and stable(B)
    n=len(A); E=sub(A,B); delta=infnorm(E)
    PA=responses(A,H); PB=responses(B,H)
    # Matrix telescoping identity uses separate dense matrix products.
    identities=0
    for t in range(H+1):
        rhs=zero(n)
        for j in range(t):
            rhs=add(rhs,matmul(matmul(PA[t-1-j],E),PB[j]))
        assert rhs==sub(PA[t],PB[t])
        identities+=n*n
    # Residuals are available from the surrogate trajectory; no A impulse
    # is needed to generate these certificates.
    residual_vectors=[trans(matmul(E,pb)) for pb in PB]
    residuals=[[l1(col) for col in rows] for rows in residual_vectors]
    # True A graph support, including even weak nonlocal edges; not B graph.
    def distances(M):
        inf=10**6
        ds=[[0 if i==j else 1 if M[i][j] else inf for j in range(n)] for i in range(n)]
        for k in range(n):
            for i in range(n):
                for j in range(n): ds[i][j]=min(ds[i][j],ds[i][k]+ds[k][j])
        return ds
    dist=distances(A);dist_b=distances(B)
    nz=[(x,y) for x in range(n) for y in range(n) if E[x][y]]
    cutoffs=[[min((dist_b[s][y]+1+dist[r][x] for x,y in nz),default=10**6) for r in range(n)] for s in range(n)]
    for age,pa in enumerate(PA):
        for i in range(n):
            for j in range(n):
                if dist[i][j]>age: assert pa[i][j]==0
    glob=[min(F(2*(t+1)),delta*comb(t+2,3)) for t in range(H+1)]
    local=[[min(glob[t], sum(((t-j)*residuals[j][s] for j in range(t)), F(0)))
              for s in range(n)] for t in range(H+1)]
    def cone(s,r,t):
        return sum(((t-j)*sum((abs(v) for x,v in enumerate(residual_vectors[j][s]) if dist[r][x]<=t-1-j),F(0)) for j in range(t)),F(0))
    pair=[[[min(local[t][s],local[t][r],cone(s,r,t),cone(r,s,t))
            for r in range(n)] for s in range(n)] for t in range(H+1)]
    observations=zero_bounds=zero_equal=cutoff_zeros=0
    maxratio=F(0); maxerror=F(0)
    for t in range(H+1):
        for s in range(n):
            if local[t][s]==0: zero_bounds+=1
            for r in range(n):
                err=abs(PA[t][r][s]-PB[t][r][s])
                assert err<=pair[t][s][r]<=min(local[t][s],local[t][r])<=glob[t]
                if t<cutoffs[s][r]: assert err==0; cutoff_zeros+=1
                if local[t][s]==0: assert err==0; zero_equal+=1
                if local[t][s]: maxratio=max(maxratio,err/local[t][s])
                maxerror=max(maxerror,err);observations+=1
    rng=random.Random(seed)
    # Fixed finite scenario: 3 events; signed gains, integer delays.
    # Query gate is separate at every time and receiver.
    eps=F(1,64)
    accepted_g=accepted_l=accepted_pair=accepted_cone=exact_fallback=outputs=0
    maxobserved=F(0); maxaccepted=F(0); max_pair_accepted=F(0); max_cone_accepted=F(0)
    for q in range(query_n):
        ev=[(rng.randrange(n),rng.randrange(4),rng.choice([F(-2),F(-1,2),F(1),F(2)])) for _ in range(3)]
        for t in range(H+1):
            true=[sum((g*PA[t-d][r][s] for s,d,g in ev if d<=t),F(0)) for r in range(n)]
            approx=[sum((g*PB[t-d][r][s] for s,d,g in ev if d<=t),F(0)) for r in range(n)]
            bg=sum((abs(g)*glob[t-d] for s,d,g in ev if d<=t),F(0))
            bl=sum((abs(g)*local[t-d][s] for s,d,g in ev if d<=t),F(0))
            ag=bg<=eps; al=bl<=eps
            for r,(x,y) in enumerate(zip(true,approx)):
                bp=sum((abs(g)*min(local[t-d][s],local[t-d][r]) for s,d,g in ev if d<=t),F(0))
                ap=bp<=eps
                bc=sum((abs(g)*pair[t-d][s][r] for s,d,g in ev if d<=t),F(0))
                ac=bc<=eps
                assert abs(x-y)<=bc<=bp<=bl<=bg
                # Select certified output or exact fallback.
                z=y if ac else x
                assert abs(x-z)<=eps
                if al: maxaccepted=max(maxaccepted,abs(x-y))
                maxobserved=max(maxobserved,abs(x-y))
                if ap: max_pair_accepted=max(max_pair_accepted,abs(x-y))
                if ac: max_cone_accepted=max(max_cone_accepted,abs(x-y))
                accepted_g+=ag;accepted_l+=al;accepted_pair+=ap;accepted_cone+=ac;exact_fallback+=not ac;outputs+=1
    return dict(n=n,horizon=H,identity_coefficients=identities,
                coefficient_bounds=observations,zero_source_ages=zero_bounds,
                zero_certified_coefficients=zero_equal,difference_cutoff_zeros=cutoff_zeros,
                max_actual=float(maxerror),max_certificate_utilization=float(maxratio),
                event_outputs=outputs,global_accept=accepted_g,local_accept=accepted_l,pair_accept=accepted_pair,cone_accept=accepted_cone,
                fallback=exact_fallback,max_event_error=float(maxobserved),
                max_accepted_error=float(maxaccepted),max_pair_accepted_error=float(max_pair_accepted),max_cone_accepted_error=float(max_cone_accepted),tolerance=str(eps))

def unstable_case():
    # Scalar symmetric but outside the stable spectrum; premise is essential.
    A=[[F(5,2)]];B=[[F(2)]]
    pa=responses(A,10);pb=responses(B,10)
    xs=[(t,abs(pa[t][0][0]-pb[t][0][0]),F(1,2)*comb(t+2,3)) for t in range(11)]
    out=[(t,str(a),str(b)) for t,a,b in xs if a>b]
    assert out
    return out[0]

def main():
    results=[]
    for n,H,weak,seed in [(12,8,F(1,1024),31),(16,8,F(1,1024),32),
                            (18,10,F(1,1024),33),(12,8,F(1,16),34)]:
        B=ring(n,F(1,4));A=[r[:] for r in B];edge(A,0,n//2,weak)
        row=check(A,B,H,seed);row.update(case='weak_nonlocal_edge',edge_delta=str(weak));results.append(row)
    # An actually identical model passes every case with zero bound.
    B=ring(12,F(1,4)); row=check(B,B,8,35);row.update(case='exact_symmetry',edge_delta='0');results.append(row)
    # Nontransitivity in a stable physical-style graph: 3 independent pairs.
    A=[[2*a for a in row] for row in ident(6)]
    for i,w in enumerate([F(1,4),F(7,16),F(5,8)]):edge(A,2*i,2*i+1,w)
    assert stable(A)
    p=responses(A,1)[1];x,y,z=p[1][0],p[3][2],p[5][4];eps=F(1,4)
    assert abs(x-y)<=eps and abs(y-z)<=eps and abs(x-z)>eps
    terms=[(4,5,4,1),(-4,5,6,1)]
    truth=sum(g*x for g,x,y,e in terms);apx=sum(g*y for g,x,y,e in terms);cap=sum(abs(g)*e for g,x,y,e in terms)
    assert truth==0 and apx==-8 and abs(truth-apx)==cap==8
    # Counterexample to using B graph for A propagation in the residual mask.
    B=[[2*a for a in row] for row in ident(5)]; A=[r[:] for r in B]
    edge(A,1,0,F(1,4));edge(A,0,4,F(1,4)); assert stable(A) and stable(B)
    PA=responses(A,2);PB=responses(B,2);E=sub(A,B)
    wrong_b_mask=sum((2-j)*abs(matmul(E,PB[j])[4][1]) for j in range(2))
    actual=abs(PA[2][4][1]-PB[2][4][1]);assert wrong_b_mask==0 and actual==F(1,16)
    negative={"wrong_surrogate_support":{"wrong_bound":str(wrong_b_mask),"actual_error":str(actual)}, "nontransitivity":[str(x),str(y),str(z),str(eps)],
              "unstable_scalar_first_violation":unstable_case(),
              "signed_cancellation":{"true":truth,"approx":apx,"bound":cap}}
    print(json.dumps({"cases":results,"counterexamples":negative},indent=2))
if __name__=='__main__': main()
