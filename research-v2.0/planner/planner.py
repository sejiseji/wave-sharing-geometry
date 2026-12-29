"""Exact finite scenario-tree minimax reference; no production runtime API."""
from dataclasses import dataclass
from functools import cache
from itertools import product

@dataclass(frozen=True)
class Node:
    name: str
    need: str  # Q: first coordinate; D: both
    deadline: int
    children: tuple = ()  # (actual input pair, child)

@dataclass(frozen=True)
class CP:
    prefix: tuple
    x: tuple

@dataclass(frozen=True)
class State:
    prefix: tuple
    rep: str
    value: tuple
    cp: CP | None = None
    log: tuple = ()

@dataclass(frozen=True)
class Costs:
    prepare_d: int=6
    prepare_q: int=1
    query_d: int=10
    query_q: int=2
    evolve_d: int=8
    evolve_q: int=1
    switching: int=1
    capture: int=2
    slot: int=1
    append: int=1
    replay_step: int=2
    exit_slot: int=1
    restore_base: int=1
    restore_per_step: int=1

@dataclass(frozen=True)
class Move:
    label: str
    cost: int
    successors: tuple
    terminal: bool

def plus(x,u): return tuple(a+b for a,b in zip(x,u))
def exact(prefix,x0):
    for u in prefix: x0=plus(x0,u)
    return x0

def valid(s,x0):
    if s.rep not in ('D','Q'): return False
    x=exact(s.prefix,x0)
    if s.value != (x if s.rep=='D' else x[:1]): return False
    if s.cp is None: return not s.log
    p=s.cp.prefix
    return (len(p)<=len(s.prefix) and p==s.prefix[:len(p)]
            and s.cp.x==exact(p,x0)
            and s.log==s.prefix[len(p):len(p)+len(s.log)])

def reconstruct(s):
    if s.cp is None or s.cp.prefix+s.log!=s.prefix: return None
    return exact(s.log,s.cp.x)

def moves(n,s,c,x0):
    assert valid(s,x0)
    for rep in ('D','Q'):
        if n.need=='D' and rep!='D': continue
        x=s.value if s.rep=='D' else reconstruct(s)
        latency=0
        if rep=='D' and s.rep=='Q':
            if x is None: continue
            latency=c.restore_base+c.restore_per_step*len(s.log)
            if latency>n.deadline: continue
        z=(x if rep=='D' else s.value[:1])
        assert z is not None
        base=(c.query_d if rep=='D' else c.query_q)
        if rep!=s.rep:
            base+=c.switching+(c.prepare_d if rep=='D' else c.prepare_q)
            base+=c.exit_slot*len(s.value)
        if rep=='D' and s.rep=='Q': base+=latency+c.replay_step*len(s.log)
        oldslots=0 if s.cp is None else 2+2*len(s.log)
        if not n.children:
            yield Move(rep+'/exit',base+c.exit_slot*(len(z)+oldslots),(),True)
            continue
        for keep in ('drop','stale','append','capture'):
            cp,log=s.cp,s.log
            if keep=='drop': cp,log=None,()
            elif keep in ('stale','append'):
                if cp is None: continue
                if keep=='append' and cp.prefix+log!=s.prefix: continue
            elif keep=='capture':
                # True full state only: incoming D or a successful, admitted D recovery.
                if s.rep!='D' and rep!='D': continue
                if x is None: continue
                cp,log=CP(s.prefix,x),()
            cost=base+(c.evolve_d if rep=='D' else c.evolve_q)
            if keep in ('drop','capture'): cost+=c.exit_slot*oldslots
            if keep=='capture': cost+=c.capture
            slots=len(z)+(0 if cp is None else 2+2*len(log))
            append=keep in ('append','capture')
            cost+=c.slot*(slots+(2 if append else 0))+(2*c.append if append else 0)
            successors=[]
            for u,child in n.children:
                v=plus(z,u if rep=='D' else u[:1])
                ss=State(s.prefix+(u,),rep,v,cp,log+(u,) if append else log)
                assert valid(ss,x0)
                successors.append((child,ss))
            yield Move(rep+'/'+keep,cost,tuple(successors),False)

def solve(root,start,c,x0):
    if any(v<0 for v in vars(c).values()): raise ValueError('negative cost')
    if not valid(start,x0): return None
    @cache
    def dp(n,s):
        candidates=[]
        for a in moves(n,s,c,x0):
            tails=[dp(q,t) for q,t in a.successors]
            if any(b is None for b in tails): continue
            worst=a.cost+max((b[0] for b in tails),default=0)
            candidates.append((worst,a.label,tuple(tails)))
        return min(candidates) if candidates else None
    return dp(root,start)

def brute(root,start,c,x0):
    # Explicit enumeration of complete contingent policies, not Bellman caching or pruning.
    # Enumerates Cartesian product of contingent subpolicies after each revealed branch.
    def enumerate_all(n,s):
        for a in moves(n,s,c,x0):
            if a.terminal:
                yield (a.cost,a.label,())
            else:
                for subs in product(*(list(enumerate_all(q,t)) for q,t in a.successors)):
                    yield (a.cost+max(v[0] for v in subs),a.label,subs)
    if not valid(start,x0): return None,0
    best=None; count=0
    for policy in enumerate_all(root,start):
        count+=1
        if best is None or policy<best: best=policy
    return best,count

def greedy(n,s,c,x0):
    """Myopic lowest immediate cost; refuses when later information cannot be restored."""
    a=min(moves(n,s,c,x0),key=lambda a:(a.cost,a.label),default=None)
    if a is None: return None
    tails=[greedy(q,t,c,x0) for q,t in a.successors]
    if any(b is None for b in tails): return None
    return a.cost+max((b[0] for b in tails),default=0),a.label,tuple(tails)

def independent_check(n,s,c,x0,policy):
    """Independent direct oracle for chosen policy, including actual history, deadline and query."""
    if policy is None: return 0
    cost,label,children=policy
    x=exact(s.prefix,x0)
    # Check selected query independently of move generator.
    rep=label.split('/')[0]
    if rep=='D':
        if s.rep=='Q':
            assert s.cp is not None
            assert s.cp.prefix+s.log==s.prefix
            assert c.restore_base+c.restore_per_step*len(s.log)<=n.deadline
            observed=exact(s.log,s.cp.x)
        else: observed=s.value
        assert observed==x
    else:
        assert n.need=='Q' and s.value[:1]==x[:1]
    a,= [a for a in moves(n,s,c,x0) if a.label==label]
    assert len(children)==len(a.successors)
    assert cost==a.cost+max((p[0] for p in children),default=0)
    return (2 if n.need=='D' else 1)+sum(independent_check(q,t,c,x0,p) for (q,t),p in zip(a.successors,children))
