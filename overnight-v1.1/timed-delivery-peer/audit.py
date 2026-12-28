#!/usr/bin/env python3
"""Independent route-enumeration and joint-state oracle for finite delivery contracts."""
from itertools import product,combinations
from functools import lru_cache
from random import Random
from pathlib import Path
import runpy,json
orig=runpy.run_path('../timed-delivery/verify.py')
Contact=orig['Contact']; dynamic=orig['dynamic']; expanded=orig['expanded']; paths=orig['paths']; union=orig['union']

def route_reach(n,H,seed,es):
    """Implicit waiting, enumerate only sequences of contacts.
       No forward set propagation or explicit time-expanded BFS."""
    @lru_cache(None)
    def visit(v,t):
        out={(v,k) for k in range(t,H+1)}
        for e in es:
            end=e.departure+e.duration
            if e.source==v and t<=e.departure and end<=H:
                out|=visit(e.destination,end)
        return out
    assert all(0<=e.source<n and 0<=e.destination<n and e.duration>0 for e in es)
    return visit(*seed)

def joint(n,H,starts,goal,contacts):
    """Each packet state is (vertex after arrival, earliest next departure).
       Explicit tick DP, contact chosen at most once per departure tick
       across packets. In-flight packets cannot use new contact. Different
       contact records are distinct resources (even same physical link).
    """
    states={tuple((v,0) for v in starts)}
    for t in range(H):
        nxt=set()
        for state in states:
            opts=[]
            for v,arr in state:
                opts.append([(v,arr,None)] if arr>t or v==goal else
                    [(v,t+1,None)]+[(e.destination,t+e.duration,j)
                     for j,e in enumerate(contacts)
                     if e.departure==t and e.source==v and t+e.duration<=H])
            for choices in product(*opts):
                picks=[j for _,_,j in choices if j is not None]
                if len(set(picks))!=len(picks):continue
                nxt.add(tuple((v,arr) for v,arr,_ in choices))
        states=nxt
    return any(all(v==goal and arr<=H for v,arr in row) for row in states)
def check_joint(H,es):
    a=paths(H,0,2,es);b=paths(H,1,2,es)
    expected=any(not p&q for p in a for q in b)
    return joint(3,H,[0,1],2,es)==expected
def main():
    rng=Random(20261229);cases=vertices=0
    # Exhaust all subsets of 9 contacts, with several delay values.
    contacts=[Contact(0,0,1,1),Contact(0,1,2,2),Contact(1,0,2,1),
              Contact(1,1,2,1),Contact(1,2,0,2),Contact(2,0,1,2),
              Contact(2,1,2,1),Contact(3,2,1,1),Contact(3,1,0,1)]
    for flags in product((0,1),repeat=len(contacts)):
        es=[e for e,f in zip(contacts,flags) if f]
        for seed in [(0,0),(1,1),(2,2)]:
            truth=route_reach(3,4,seed,es)
            assert truth==dynamic(3,4,seed,es)==expanded(3,4,seed,es)
            cases+=1;vertices+=3*5
        assert check_joint(4,es)
    # Random durations1..4, starts later than 0, exact horizon equality.
    for _ in range(100):
        n=5;H=8;es=[Contact(rng.randrange(H),rng.randrange(n),rng.randrange(n),rng.randrange(1,5)) for _ in range(35)]
        seed=(rng.randrange(n),rng.randrange(H+1))
        assert route_reach(n,H,seed,es)==dynamic(n,H,seed,es)==expanded(n,H,seed,es)
        cases+=1;vertices+=n*(H+1)
    # Explicit capacity bottleneck; relaxed deadline alone does not help
    # when missing second departure. Second contact with deadline does.
    es=[Contact(0,0,3,1),Contact(0,1,3,1),Contact(1,3,2,1)]
    assert not joint(4,2,[0,1],2,es) and not joint(4,3,[0,1],2,es)
    assert (2,2) in route_reach(4,2,(0,0),es) and (2,2) in route_reach(4,2,(1,0),es)
    es.append(Contact(2,3,2,1))
    assert joint(4,3,[0,1],2,es)
    # Capacity per contact ID differs from capacity of shared physical
    # channel while in flight: overlapping transmissions on same pair
    # permitted by this contract because contact departures differ.
    es2=[Contact(0,0,3,1),Contact(0,1,3,1),Contact(1,3,2,3),Contact(2,3,2,3)]
    assert joint(4,5,[0,1],2,es2)
    # Positive durations essential. Zero-duration edges in reverse list
    # order invalidate single forward pass. Out of scope, reject before use.
    invalid=[Contact(0,1,2,0),Contact(0,0,1,0)]
    assert dynamic(3,1,(0,0),invalid)!=expanded(3,1,(0,0),invalid)
    res={'single_cases':cases,'vertex_time_pairs':vertices,'joint_schedules':512,
         'deadline_alone_insufficient':True,'second_departure_relaxed_deadline_success':True,
         'overlapping_physical_resource_not_covered':True,'zero_duration_invalid_counterexample':True}
    Path('results/audit.json').write_text(json.dumps(res,indent=2)+'\n')
    print(json.dumps(res,sort_keys=True))
if __name__=='__main__':main()
