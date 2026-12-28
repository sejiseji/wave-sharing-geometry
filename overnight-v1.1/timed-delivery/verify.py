"""Finite directed contact graph. Not routing on a real network, not a wave model."""
from collections import deque
from random import Random
from dataclasses import dataclass

@dataclass(frozen=True)
class Contact:
    departure: int
    source: int
    destination: int
    duration: int

def dynamic(n,h,seed,contacts):
    """Forward time sets: each contact exists at precisely its departure time."""
    states=[set() for _ in range(h+1)]
    states[seed[1]].add(seed[0])
    for t in range(seed[1],h+1):
        if t<h: states[t+1].update(states[t])
        for e in contacts:
            if e.departure==t and e.source in states[t] and t+e.duration<=h:
                states[t+e.duration].add(e.destination)
    return {(v,t) for t,vs in enumerate(states) for v in vs}

def expanded(n,h,seed,contacts):
    """Independent explicit directed graph, graph BFS with unit wait and timed contact arcs."""
    g={(v,t):[] for v in range(n) for t in range(h+1)}
    for v in range(n):
        for t in range(h):g[v,t].append((v,t+1))
    for e in contacts:
        if 0<=e.departure and e.departure+e.duration<=h:
            g[e.source,e.departure].append((e.destination,e.departure+e.duration))
    q=deque([seed]);seen={seed}
    while q:
        for dst in g[q.popleft()]:
            if dst not in seen:seen.add(dst);q.append(dst)
    return seen

def union(n,start,contacts):
    s={start}
    while True:
        new=s|{e.destination for e in contacts if e.source in s}
        if new==s:return s
        s=new

def paths(deadline,source,goal,contacts):
    """Enumerate feasible contact subsets for independent indivisible packets."""
    ways=[]
    def visit(v,t,used):
        if v==goal:
            ways.append(used);return
        if t>=deadline:return
        visit(v,t+1,used)
        for i,e in enumerate(contacts):
            if e.departure==t and e.source==v and t+e.duration<=deadline:
                visit(e.destination,t+e.duration,used|{i})
    visit(source,0,frozenset())
    return set(ways)

def main():
    rng=Random(6289);checked=0;zero=0;union_excess=0
    for _ in range(100):
        n,h=6,8
        es=[Contact(rng.randrange(h),rng.randrange(n),rng.randrange(n),rng.randrange(1,4)) for _ in range(46)]
        es=[e for e in es if e.source!=e.destination]
        seed=(rng.randrange(n),rng.randrange(3))
        a=dynamic(n,h,seed,es);b=expanded(n,h,seed,es);assert a==b
        checked+=n*(h+1);zero+=n*(h+1)-len(a)
        union_excess+=len(union(n,seed[0],es)-{v for v,t in a if t==h})
    print(f'100 schedules, {checked} vertex-time pairs, {zero} unreachable, static union false-possible terminal vertices {union_excess}')
    # Wrong temporal order: B->C departs before packet can arrive at B.
    es=[Contact(0,1,2,1),Contact(2,0,1,1)]
    assert 2 in union(3,0,es) and (2,4) not in dynamic(3,4,(0,0),es)
    print('PASS temporal order counterexample: static path A-B-C exists but packet cannot traverse it by H4')
    # Independent reachability is only necessary with finite capacity.
    # Two independent payloads A and B can reach router X, but only one fits X->D at t1.
    es=[Contact(0,0,2,1),Contact(0,1,2,1),Contact(1,2,3,1)]
    a,b=paths(2,0,3,es),paths(2,1,3,es)
    assert a and b and not any(not x&y for x in a for y in b)
    print('PASS capacity: both packets individually reachable at t2; no joint capacity-1 schedule')
    # With a second departure on the bottleneck, both deliveries fit a relaxed deadline.
    es.append(Contact(2,2,3,1))
    a,b=paths(3,0,3,es),paths(3,1,3,es)
    assert any(not x&y for x in a for y in b)
    print('PASS relaxed deadline and second bottleneck contact: jointly deliverable')
    print('No claim of actual latency, congestion control, link reliability, throughput or multicast coding superiority.')
if __name__=='__main__':main()
