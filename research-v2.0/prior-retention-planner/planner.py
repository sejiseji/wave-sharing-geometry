"""Exact finite-horizon retention-aware planner reference (not a runtime dispatcher).

Known model/contract schedule and nominal nonnegative integer cost only.
Vertices enumerate representation *and* authenticated-source availability policy.
All arithmetic in work costs is Python arbitrary-precision integer.
"""
from dataclasses import dataclass, fields
from fractions import Fraction as Q
from functools import lru_cache
from typing import Optional

def mat(rows):
    return tuple(tuple(Q(v) for v in row) for row in rows)
def eye(n):
    return mat([[int(i==j) for j in range(n)] for i in range(n)])
def mul(a,b,n):
    # Each a row has len(b); n gives explicit result width even for empty b.
    return tuple(tuple(sum((a[i][k]*b[k][j] for k in range(len(b))),Q(0))
                       for j in range(n)) for i in range(len(a)))
def mv(a,x):
    return tuple(sum((v*y for v,y in zip(row,x)),Q(0)) for row in a)
def vecadd(a,b):
    assert len(a)==len(b)
    return tuple(x+y for x,y in zip(a,b))

@lru_cache(None)
def rank(rows,n):
    a=[list(r) for r in rows]; r=0
    for j in range(n):
        p=next((k for k in range(r,len(a)) if a[k][j]),None)
        if p is None: continue
        a[r],a[p]=a[p],a[r]
        pivot=a[r][j]; a[r]=[v/pivot for v in a[r]]
        for k in range(r+1,len(a)):
            v=a[k][j]
            if v: a[k]=[x-v*y for x,y in zip(a[k],a[r])]
        r+=1
    return r

@lru_cache(None)
def contained(target,basis,n):
    return rank(tuple(basis)+tuple(target),n)==rank(basis,n)

@dataclass(frozen=True)
class Rep:
    name:str
    rows:tuple
    prepare:int
    evolve:int
    query:int
    exit:int

@dataclass(frozen=True)
class Costs:
    switch:int=1
    capture:int=4
    storage_per_slot:int=1
    append_per_input_slot:int=1
    replay_per_step:int=4
    projection_per_row:int=1
    release_per_slot:int=0

@dataclass(frozen=True)
class Problem:
    run:str
    model:str
    epoch:int
    n:int
    m:int
    a:tuple
    b:tuple
    inputs:tuple
    observations:tuple
    queries:tuple
    reps:tuple
    costs:Costs=Costs()
    @property
    def h(self): return len(self.a)
    @property
    def key(self): return self.run,self.model,self.epoch
    def verify(self):
        def nat(v):
            if type(v) is not int or v<0: raise ValueError("cost/size must be nonnegative integer")
        nat(self.n);nat(self.m);nat(self.epoch)
        if not all(len(z)==self.h for z in (self.b,self.inputs)) or not all(len(z)==self.h+1 for z in (self.observations,self.queries)):
            raise ValueError("timeline lengths")
        if len(set(r.name for r in self.reps))!=len(self.reps): raise ValueError("ambiguous representation names")
        for t in range(self.h):
            if len(self.a[t])!=self.n or any(len(r)!=self.n for r in self.a[t]): raise ValueError("A shape")
            if len(self.b[t])!=self.n or any(len(r)!=self.m for r in self.b[t]): raise ValueError("B shape")
            if len(self.inputs[t])!=self.m: raise ValueError("input shape")
        for o,q in zip(self.observations,self.queries):
            if any(len(r)!=self.n for r in o): raise ValueError("observation shape")
            nat(q)
        for rep in self.reps:
            if any(len(r)!=self.n for r in rep.rows) or rank(rep.rows,self.n)!=len(rep.rows):
                raise ValueError("basis must be independent")
            for v in (rep.prepare,rep.evolve,rep.query,rep.exit): nat(v)
        for f in fields(self.costs): nat(getattr(self.costs,f.name))

@dataclass(frozen=True)
class Checkpoint:
    identity:tuple  # run, immutable model, model epoch
    at:int          # checkpoint time
@dataclass(frozen=True)
class State:
    at:int
    rep:int         # exact representation definition index, not a mode label
    cp:Optional[Checkpoint]
    log_end:Optional[int]  # contiguous actual input prefix [cp.at, log_end)

@dataclass(frozen=True)
class Charge:
    prepare:int=0
    evolve:int=0
    query:int=0
    capture:int=0
    log:int=0
    storage:int=0
    switch:int=0
    replay:int=0
    projection:int=0
    exit:int=0
    @property
    def total(self): return sum(getattr(self,f.name) for f in fields(self))
    def __add__(self,b):
        return Charge(**{f.name:getattr(self,f.name)+getattr(b,f.name) for f in fields(self)})

@dataclass(frozen=True)
class Edge:
    src:Optional[State]
    dst:Optional[State]
    route:str
    retention:str
    charge:Charge

def valid_state(p,s):
    if not(0<=s.at<=p.h and 0<=s.rep<len(p.reps)): return False
    if not contained(p.observations[s.at],p.reps[s.rep].rows,p.n): return False
    if s.cp is None: return s.log_end is None
    return (s.cp.identity==p.key and s.log_end is not None
            and 0<=s.cp.at<=s.log_end<=s.at)

def replay_available(p,s):
    return valid_state(p,s) and s.cp is not None and s.log_end==s.at

def retained_slots(p,s):
    if s.cp is None: return 0
    return p.n+p.m*(s.log_end-s.cp.at)

def initial(p,allow_checkpoint=True,only_rep=None):
    # Start from the known exact full state before choosing first representation.
    for i,r in enumerate(p.reps):
        if only_rep is not None and i!=only_rep: continue
        for keep in ((False,True) if allow_checkpoint else (False,)):
            cp=Checkpoint(p.key,0) if keep else None
            s=State(0,i,cp,0 if keep else None)
            if valid_state(p,s):
                yield Edge(None,s,"initial", "capture" if keep else "drop",
                    Charge(prepare=r.prepare,projection=len(r.rows)*p.costs.projection_per_row,
                           query=p.queries[0]*r.query,capture=p.costs.capture if keep else 0,
                           storage=(len(r.rows)+retained_slots(p,s))*p.costs.storage_per_slot))

def successors(p,s):
    if not valid_state(p,s): raise ValueError("invalid source state or lineage")
    if s.at==p.h: return
    t=s.at; t2=t+1; old=p.reps[s.rep]
    for i,new in enumerate(p.reps):
        if not contained(p.observations[t2],new.rows,p.n): continue
        target=mul(new.rows,p.a[t],p.n)
        local=contained(target,old.rows,p.n)
        replay=replay_available(p,s)
        route_charges=[]
        if local:
            route_charges.append(("factor",Charge(evolve=new.evolve)))
        if replay:
            # True checkpoint and all old inputs are available; u_t is supplied
            # now by the declared input stream before this transition.
            route_charges.append(("replay",Charge(replay=(t2-s.cp.at)*p.costs.replay_per_step,
                                                  projection=len(new.rows)*p.costs.projection_per_row)))
        if not route_charges: continue
        # Capture is permitted at exact full-state arrival (including any
        # full-rank quotient with proven inverse), not from lower rank estimates.
        retention=[("drop",None,None,0,0)]
        if s.cp is not None:
            retention.append(("retain_without_append",s.cp,s.log_end,0,0))
            if s.log_end==t: # Cannot later fill a missing historical input.
                retention.append(("retain_append",s.cp,t2,0,p.m*p.costs.append_per_input_slot))
        if contained(eye(p.n),new.rows,p.n):
            cost=p.costs.capture
            if new.rows!=eye(p.n):cost+=p.n*p.costs.projection_per_row
            retention.append(("capture",Checkpoint(p.key,t2),t2,cost,0))
        for route,route_cost in route_charges:
            for action,cp,log,capture,append in retention:
                dst=State(t2,i,cp,log)
                assert valid_state(p,dst)
                changed=i!=s.rep
                # Disposal costs are charged when leaving an active basis
                # and when dropping/replacing retained information.
                release=old.exit if changed else 0
                if s.cp is not None and cp!=s.cp:
                    release+=retained_slots(p,s)*p.costs.release_per_slot
                charge=Charge(prepare=new.prepare if changed else 0,
                    switch=p.costs.switch if changed else 0,
                    query=p.queries[t2]*new.query,capture=capture,log=append,
                    storage=(len(new.rows)+retained_slots(p,dst))*p.costs.storage_per_slot,
                    exit=release)
                yield Edge(s,dst,route,action,charge+route_cost)

def terminal(p,s):
    if not valid_state(p,s) or s.at!=p.h: raise ValueError("invalid terminal")
    return Edge(s,None,"exit","release",Charge(
        exit=p.reps[s.rep].exit+retained_slots(p,s)*p.costs.release_per_slot))

@dataclass
class Graph:
    problem:Problem
    starts:tuple
    layers:tuple
    outgoing:dict

def state_key(s):
    return (s.at,s.rep,s.cp.at if s.cp is not None else -1,
            s.log_end if s.log_end is not None else -1)

def build(p,allow_initial_checkpoint=True,only_initial_rep=None):
    p.verify()
    starts=tuple(initial(p,allow_initial_checkpoint,only_initial_rep))
    layers=[set(e.dst for e in starts)]
    outgoing={}
    for t in range(p.h):
        nxt=set()
        for s in sorted(layers[-1],key=state_key):
            es=tuple(successors(p,s));outgoing[s]=es
            nxt.update(e.dst for e in es)
        layers.append(nxt)
    for s in sorted(layers[-1],key=state_key):outgoing[s]=(terminal(p,s),)
    return Graph(p,starts,tuple(layers),outgoing)

def dynamic(g):
    # Each retained vertex has a future-relevant state. Bellman recursion
    # stores the least prefix total per vertex, not merely per representation.
    best={}
    def relax(e,prefix,path):
        val=prefix+e.charge.total
        old=best.get(e.dst)
        if old is None or val<old[0]:best[e.dst]=(val,path+(e,))
    for e in g.starts:relax(e,0,())
    for layer in g.layers:
        for state in sorted(layer,key=state_key):
            v,path=best[state]
            for e in g.outgoing[state]:relax(e,v,path)
    return best.get(None)

def exhaustive(g):
    # Independent enumerator: no DP, no per-state prefix pruning or optimal
    # substructure assumption. Visits every complete path and compares totals.
    count=0; optimum=None
    def visit(e,charges,path):
        nonlocal optimum,count
        charges=charges+(e.charge.total,);path=path+(e,)
        if e.dst is None:
            count+=1;v=sum(charges)
            if optimum is None or v<optimum[0]:optimum=(v,path)
        else:
            for x in g.outgoing[e.dst]:visit(x,charges,path)
    for e in g.starts:visit(e,(),())
    return optimum,count

def greedy(g):
    if not g.starts:return None,()
    e=min(g.starts,key=lambda x:x.charge.total);path=(e,)
    while e.dst is not None:
        choices=g.outgoing[e.dst]
        if not choices:return None,path
        e=min(choices,key=lambda x:x.charge.total);path+=e,
    return sum(e.charge.total for e in path),path

def charge_summary(path):
    c=Charge()
    for e in path:c=c+e.charge
    return {f.name:getattr(c,f.name) for f in fields(c)}|{"total":c.total}

def describe(g,path):
    return [{
        "time":e.dst.at if e.dst is not None else "exit",
        "representation":g.problem.reps[e.dst.rep].name if e.dst is not None else None,
        "checkpoint":e.dst.cp.at if e.dst is not None and e.dst.cp is not None else None,
        "log_end":e.dst.log_end if e.dst is not None else None,
        "route":e.route,"action":e.retention,"edge_cost":e.charge.total
    } for e in path]

def solve_factor(basis, target, n):
    # Independent exact linear-system solver: solve B^T coeff=target^T.
    # Unlike the planner's rank-stack test, this constructs coefficients and
    # explicitly checks every equation. Basis rows are independent.
    k=len(basis); rows=[]
    for tr in target:
        a=[[basis[j][i] for j in range(k)]+[tr[i]] for i in range(n)]
        r=0; pivots=[]
        for j in range(k):
            p=next((l for l in range(r,n) if a[l][j]),None)
            if p is None:raise AssertionError("basis not independent")
            a[r],a[p]=a[p],a[r]
            d=a[r][j];a[r]=[v/d for v in a[r]]
            for l in range(n):
                if l!=r:
                    d=a[l][j]
                    if d:a[l]=[x-d*y for x,y in zip(a[l],a[r])]
            pivots.append(r);r+=1
        if any(all(x==0 for x in line[:k]) and line[-1] for line in a):raise ValueError("no factor")
        coeff=tuple(a[i][-1] for i in pivots)
        assert all(sum((coeff[j]*basis[j][i] for j in range(k)),Q(0))==tr[i] for i in range(n))
        rows.append(coeff)
    return tuple(rows)

def execute_verify(p,path,x0):
    """Synthetic actual values: independently compute the full trajectory,
    execute each planned route and compare all selected observations exactly."""
    full=[tuple(Q(x) for x in x0)]
    for a,b,u in zip(p.a,p.b,p.inputs):
        full.append(vecadd(mv(a,full[-1]),mv(b,u)))
    state=None;z=None;cp_value=None;scalars=0
    for e in path:
        assert e.src==state
        if e.dst is None:break
        dst=e.dst;r=p.reps[dst.rep]
        if state is None:z=mv(r.rows,full[0])
        elif e.route=="factor":
            t=state.at; old=p.reps[state.rep].rows
            factor=solve_factor(old,mul(r.rows,p.a[t],p.n),p.n)
            z=vecadd(mv(factor,z),mv(r.rows,mv(p.b[t],p.inputs[t])))
        elif e.route=="replay":
            assert replay_available(p,state) and cp_value is not None
            x=cp_value
            for t in range(state.cp.at,dst.at):x=vecadd(mv(p.a[t],x),mv(p.b[t],p.inputs[t]))
            z=mv(r.rows,x)
        else:raise AssertionError("unknown route")
        assert z==mv(r.rows,full[dst.at])
        # Every requested observation can be decoded without the full value.
        obs=mv(solve_factor(r.rows,p.observations[dst.at],p.n),z)
        assert obs==mv(p.observations[dst.at],full[dst.at])
        scalars+=len(obs)
        if e.retention=="capture":
            # Full initial input is given; later full state must be derived
            # from the *actual* new exact, full-rank representation.
            cp_value=full[0] if state is None else mv(solve_factor(r.rows,eye(p.n),p.n),z)
        elif dst.cp is None:cp_value=None
        state=dst
    return scalars
