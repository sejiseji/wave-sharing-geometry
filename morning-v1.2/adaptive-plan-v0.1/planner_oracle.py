"""Integer work/byte *synthetic model*, not hardware measurement."""
from dataclasses import dataclass
from functools import lru_cache
from itertools import product
from fractions import Fraction as Q
import json

@dataclass(frozen=True)
class Mode:
    name: str
    prep: int
    step: int
    held: int
    work: int

# A bound-certified DCWS substitution can use the same B-bank as ECWS;
# the latter pays for certificates and actual direct fallback groups.
modes = [
    Mode("direct",    0, 100,  0, 16),
    Mode("support",  10,  60,  8, 18),
    Mode("A-bank",  200,  10, 80, 20),
    Mode("CQWS",    100,  15, 32, 20),
    Mode("B-bank",   60,  10, 20, 16),
]
D={m.name:m for m in modes}
# Each query is a single forced solve group. Rejected points share
# the same fallback solve; charge once iff any rejected observation.
# proof limits are synthetic explicit booleans rather than inferred from cost.
@dataclass(frozen=True)
class Query:
    key: str
    exact_support: bool
    cqws_valid: bool
    dcws_exact: bool
    errors: tuple    # pointwise certified total bounds for the B-bank, or None
    tolerance: Q
    points: int
    allow_exact_fallback: bool = True

def choices(q, state, cap):
    assert len(q.errors)==q.points
    out=[]
    for m in modes:
        if m.name=="support" and not q.exact_support: continue
        if m.name=="CQWS" and not q.cqws_valid: continue
        # Exact DCWS must independently establish equality for every
        # requested coefficient; here represented by an input assertion.
        misses=0
        if m.name=="B-bank" and not q.dcws_exact:
            misses=sum(e is None or e>q.tolerance for e in q.errors)
            if misses and not q.allow_exact_fallback: continue
        # This simple planner owns at most one cached mode/model key.
        # Evict old before prepare; count construction peak conservatively.
        reuse=(state==(m.name,q.key))
        # B bank includes per-observation certificate cost; for DCWS
        # all requested values have certified equality at input.
        cert=(0 if q.dcws_exact else q.points*2) if m.name=="B-bank" else 0
        fallback=100 if misses else 0
        peak=m.held+m.work+(16 if misses else 0)
        if peak>cap: continue
        next_state=(m.name,q.key) if m.held else None
        total=(0 if reuse else m.prep)+m.step+cert+fallback
        out.append((m.name,total,peak,misses,next_state))
    return out

def optimal(qs,cap):
    @lru_cache(None)
    def solve(i,state):
        if i==len(qs):return 0,()
        plans=[]
        for name,c,peak,miss,ns in choices(qs[i],state,cap):
            tail=solve(i+1,ns)
            if tail is not None:plans.append((c+tail[0],(name,)+tail[1]))
        return min(plans) if plans else None
    return solve(0,None)

def brute(qs,cap):
    results=[]
    for seq in product([m.name for m in modes],repeat=len(qs)):
        s=None;total=0
        for q,name in zip(qs,seq):
            found=[z for z in choices(q,s,cap) if z[0]==name]
            if not found: break
            _,c,_,_,s=found[0];total+=c
        else:results.append((total,seq))
    return min(results) if results else None

def greedy(qs,cap):
    s=None;cost=0;ns=[]
    for q in qs:
        opt=choices(q,s,cap)
        if not opt:return None
        name,c,_,_,s=min(opt,key=lambda x:(x[1],x[0]));cost+=c;ns.append(name)
    return cost,tuple(ns)

def main():
    a=Query('A',True,True,False,(Q(0),Q(1,32),None,Q(0)),Q(0),4)
    b=Query('A',True,False,True,(None,)*4,Q(0),4)
    c=Query('A',False,False,False,(Q(1,64),)*4,Q(1,64),4)
    d=Query('B',True,True,False,(Q(0),)*4,Q(0),4)
    cases=0
    for n in range(1,5):
        for seq in product([a,b,c,d],repeat=n):
            for cap in (15,16,36,52,100):
                assert optimal(seq,cap)==brute(seq,cap)
                cases+=1
    # Model key must change if operator, geometry, numerical representation,
    # horizon, etc., change. A new key cannot reuse previous prepared data.
    assert all(z[1]>=D[z[0]].prep+D[z[0]].step for z in choices(d,("CQWS","A"),100))
    # Synthetic rent-buy adversary: identical first query, unknown horizon.
    short=optimal([a],100)
    long=optimal([a]*12,100)
    myopic=greedy([a]*12,100)
    assert short[1][0]!=long[1][0] and long[0]<myopic[0]
    # Same false point count can mean different numbers of solve groups.
    small=Query('A',False,False,False,(Q(0),None,Q(0),Q(0)),Q(0),4)
    large=Query('A',False,False,False,(None,None,None,None),Q(0),4)
    x=lambda q:next(z for z in choices(q,("B-bank","A"),100) if z[0]=="B-bank")
    assert x(small)[1]==x(large)[1] and x(small)[3]!=x(large)[3]
    # Rejection and peak-memory limits are actual conditions, not scoring.
    reject=Query('X',False,False,False,(None,)*4,Q(0),4,False)
    assert all(z[0]!="B-bank" for z in choices(reject,None,100))
    assert optimal([reject],15) is None
    assert all(z[2]<=36 for z in choices(a,None,36))
    # A finite unknown-workload minimax/regret example. These are unitless
    # exact costs: rent 60, buy 100+15 per query. No actual speed claim.
    scenarios=(1,12)
    cost=lambda n,mode: n*60 if mode=="rent" else 100+n*15
    clairvoyant={n:min(cost(n,m) for m in ("rent","buy")) for n in scenarios}
    regret={m:{n:cost(n,m)-clairvoyant[n] for n in scenarios} for m in ("rent","buy")}
    assert all(any(v>0 for v in row.values()) for row in regret.values())
    print(json.dumps(dict(exhaustive_cases=cases,short=short,long=long,myopic=myopic,
        same_solve_different_miss_counts=[x(small)[1:4],x(large)[1:4]],
        static_reuse_regret=regret,known_dcws=optimal([b]*4,36),
        bounded_ecws=optimal([c]*4,36),no_feasible=optimal([reject],15)),indent=2))
if __name__=="__main__":main()
