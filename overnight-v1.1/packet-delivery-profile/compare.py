#!/usr/bin/env python3
"""Synthetic fixed-path packet copy sharing; no socket, network or real data."""
from dataclasses import dataclass
from collections import defaultdict,deque,Counter
from random import Random
from pathlib import Path
from math import ceil
import csv,hashlib
PAYLOAD_BYTES=1024
HEADER_BYTES=32 # identical abstract frame overhead; not an IP standard
@dataclass(frozen=True)
class Link:
    cap:int # frames per slot
    delay:int # slots after transmit
@dataclass(frozen=True)
class Plan:
    revision:int
    root:int
    paths:tuple
    edges:tuple
    children:tuple
    def check(self,revision,links,dests):
        if self.revision!=revision or tuple(sorted(links.items()))!=self.edges or tuple(sorted(dests))!=tuple(d for d,_ in self.paths):
            raise ValueError("stale plan / changed membership")
    @property
    def members(self):return tuple(d for d,_ in self.paths)
def prepare(root,paths,links,revision=1,require_tree=True):
    if not paths or len(paths)>64 or len(links)>512:raise ValueError("size")
    parents={};children=defaultdict(set)
    for e,l in links.items():
        if len(e)!=2 or e[0]==e[1] or l.cap<=0 or l.delay<=0:raise ValueError("link")
    for d,p in paths.items():
        if not p or p[0]!=root or p[-1]!=d or d==root or len(set(p))!=len(p):raise ValueError("path")
        for a,b in zip(p,p[1:]):
            if (a,b) not in links:raise ValueError("edge")
            if require_tree and b in parents and parents[b]!=a:raise ValueError("reconvergent plan not tree")
            parents[b]=a;children[a].add(b)
    return Plan(revision,root,tuple(sorted((d,tuple(p)) for d,p in paths.items())),tuple(sorted(links.items())),tuple(sorted((p,tuple(sorted(v))) for p,v in children.items())))
@dataclass(frozen=True)
class Job:
    msg:int
    dest:int|None
    payload:bytes
    retry:int=0 # link-local retry count
def payload(m):
    # deterministic synthetic payload; even identical bytes in separate messages stay distinct
    return hashlib.sha256(str(m%2).encode()).digest()*(PAYLOAD_BYTES//32)
def simulate(name,mode,plan,links,releases,deadline,retries=0,retry_delay=3,loss=None,background=None,queue_limit=None):
    if mode not in ('unicast','shared'):raise ValueError("mode")
    if len(releases)>64 or not releases or min(releases)<0 or max(releases)>=128:raise ValueError("release")
    plan.check(plan.revision,links,plan.members)
    paths=dict(plan.paths);children=dict(plan.children);members=set(paths)
    if mode=='shared':prepare(plan.root,paths,links,plan.revision,True)
    loss=loss or {};background=background or {}
    queues={e:deque() for e in links}
    ingress=defaultdict(list);arrivals=defaultdict(list);delivered={};edge_attempts=Counter();edge_success=Counter()
    bg_count=lost=retry_count=queue_drops=0;max_queue=0;peak_total=0;peak_link=0
    # Background frames only use a designated single link, same release/cap/loss schedule under either mode.
    def enqueue(e,j):
        nonlocal queue_drops,max_queue
        if queue_limit is not None and len(queues[e])>=queue_limit:
            if j.msg>=0:queue_drops+=1
            return
        queues[e].append(j);max_queue=max(max_queue,len(queues[e]))
    for m,t in enumerate(releases):
        if mode=='unicast':
            for d in members:arrivals[t].append((plan.root,Job(m,d,payload(m))))
        else:arrivals[t].append((plan.root,Job(m,None,payload(m))))
    for t in range(512): # finite simulation; unsettled queues not accepted
        for e,n in sorted(background.get(t,{}).items()):
            for _ in range(n):enqueue(e,Job(-1,None,b'\0'*PAYLOAD_BYTES))
        for e,j in ingress.pop(t,[]):enqueue(e,j)
        for node,j in arrivals.pop(t,[]):
            if j.msg<0:continue
            if mode=='unicast':
                path=paths[j.dest];i=path.index(node)
                if i+1==len(path):
                    key=(j.msg,node);assert key not in delivered and j.payload==payload(j.msg)
                    delivered[key]=t
                else:enqueue((node,path[i+1]),Job(j.msg,j.dest,j.payload))
            else:
                if node in members:
                    key=(j.msg,node);assert key not in delivered and j.payload==payload(j.msg)
                    delivered[key]=t
                for k in children.get(node,()):enqueue((node,k),Job(j.msg,None,j.payload))
        peak_total=max(peak_total,sum(map(len,queues.values())))
        for e,l in sorted(links.items()):
            n=min(len(queues[e]),l.cap);peak_link=max(peak_link,n)
            for _ in range(n):
                j=queues[e].popleft()
                if j.msg>=0:edge_attempts[(j.msg,e)]+=1
                else:bg_count+=1
                if t in loss.get(e,set()):
                    if j.msg>=0:
                        lost+=1
                        if j.retry<retries:
                            ingress[t+retry_delay].append((e,Job(j.msg,j.dest,j.payload,j.retry+1)))
                            retry_count+=1
                else:
                    if j.msg>=0:
                        edge_success[(j.msg,e)]+=1
                        arrivals[t+l.delay].append((e[1],j))
        if not (any(queues.values()) or ingress or arrivals) and t>=max(max(releases),max(background,default=0)):
            break
    else:raise ValueError("simulation incomplete")
    expect={(m,d) for m in range(len(releases)) for d in members}
    assert set(delivered)<=expect
    lat=[t-releases[m] for (m,d),t in delivered.items()]
    for (m,d),t in delivered.items():
        assert t-releases[m]>=sum(links[e].delay for e in zip(paths[d],paths[d][1:]))
    if mode=='shared':
        assert max(edge_success.values(),default=0)<=1 # one accepted copy per message/link
    attempts=sum(edge_attempts.values());success=sum(edge_success.values())
    assert attempts==success+lost
    if not loss and queue_limit is None:
        assert expect==set(delivered)
        p_edges=[e for p in paths.values() for e in zip(p,p[1:])]
        expected=(len(set(p_edges)) if mode=='shared' else len(p_edges))*len(releases)
        assert attempts==expected
    def p95(v):return sorted(v)[max(0,ceil(.95*len(v))-1)] if v else None
    return dict(case=name,mode=mode,msgs=len(releases),receivers=len(members),planned=len(expect),
        delivered=len(delivered),on_time=sum(x<=deadline for x in lat),missed=len(expect)-sum(x<=deadline for x in lat),
        deadline_slots=deadline,attempts=attempts,success_link_frames=success,failed_link_attempts=lost,retries_scheduled=retry_count,
        queue_drops=queue_drops,payload_link_B=attempts*PAYLOAD_BYTES,frame_link_B=attempts*(PAYLOAD_BYTES+HEADER_BYTES),
        background_frames=bg_count,peak_link_queue=max_queue,peak_total_queue=peak_total,peak_frames_link_slot=peak_link,
        p95_latency_slots=p95(lat),max_latency_slots=max(lat,default=None),last_slot=t)
def trunk(cap=1):
    links={(0,1):Link(cap,1),(1,2):Link(cap,1)}
    dests=range(10,18)
    links.update({(2,d):Link(cap,1) for d in dests})
    return links,{d:(0,1,2,d) for d in dests}
def star():
    links={(0,d):Link(1,1) for d in range(10,18)}
    return links,{d:(0,d) for d in range(10,18)}
def cases():
    outputs=[]
    def pair(name,links,paths,releases,deadline,**kw):
        p=prepare(0,paths,links)
        for mode in ('unicast','shared'):outputs.append(simulate(name,mode,p,links,releases,deadline,**kw))
    pair('common_trunk_single',*trunk(),[0],8)
    pair('common_trunk_stream',*trunk(),[0,1,2,3],8)
    pair('common_trunk_cap4',*trunk(4),[0,1,2,3],8)
    pair('common_trunk_bg',*trunk(2),[0,1,2,3],8,background={0:{(0,1):4},1:{(0,1):2}})
    pair('common_loss_no_retry',*trunk(),[0],8,loss={(0,1):{0}},retries=0)
    pair('common_loss_retry',*trunk(),[0],5,loss={(0,1):{0}},retries=1)
    pair('common_queue_bound',*trunk(),[0,1,2,3],8,queue_limit=4)
    pair('disjoint_star',*star(),[0],2)
    # Different plans on same topology: sacrificing delay for fewer shared-edge sends.
    links={(0,1):Link(4,1),(1,2):Link(4,1),(2,3):Link(4,1)}
    short={};long={}
    for i,d in enumerate(range(10,18)):
        n=20+i;links[(0,n)]=Link(4,1);links[(n,d)]=Link(4,1);links[(3,d)]=Link(4,1)
        short[d]=(0,n,d);long[d]=(0,1,2,3,d)
    outputs.append(simulate('alternate_plan_detour','unicast',prepare(0,short,links),links,[0],3))
    outputs.append(simulate('alternate_plan_detour','shared',prepare(0,long,links),links,[0],3))
    return outputs
def verify():
    rng=Random(20261229)
    for k in range(50):
        n=5+k%12;parent={i:rng.randrange(i) for i in range(1,n)}
        links={(p,i):Link(4+rng.randrange(5),1+rng.randrange(3)) for i,p in parent.items()}
        ds=set(rng.sample(range(1,n),1+rng.randrange(n-1)))
        paths={}
        for d in ds:
            p=[d]
            while p[-1]!=0:p.append(parent[p[-1]])
            paths[d]=tuple(reversed(p))
        plan=prepare(0,paths,links)
        for mode in ('unicast','shared'):
            o=simulate('seeded',mode,plan,links,[0,1,3],128)
            assert o['delivered']==3*len(ds)
    links,paths=trunk();p=prepare(0,paths,links)
    for r,l,d in [(2,links,p.members),(1,links,p.members[:-1]),(1,{**links,(0,1):Link(2,1)},p.members)]:
        try:p.check(r,l,d)
        except ValueError:pass
        else:raise AssertionError("stale accepted")
    # A reconvergent union of simple paths is not a tree.
    links={(0,1):Link(1,1),(0,2):Link(1,1),(1,3):Link(1,1),(2,3):Link(1,1),(3,4):Link(1,1),(3,5):Link(1,1)}
    try:prepare(0,{4:(0,1,3,4),5:(0,2,3,5)},links)
    except ValueError:pass
    else:raise AssertionError("reconvergence accepted")
    print("50 seeded trees, 100 simulations; exact expected receiver/message bytes and union-vs-sum link counts; 3 stale + reconvergence rejected")
if __name__=='__main__':
    verify()
    rows=cases()
    with Path('results/comparison.csv').open('w') as f:
        w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
    for o in rows:
        print(o['case'],o['mode'],f"delivered {o['delivered']}/{o['planned']} on_time {o['on_time']} frames {o['attempts']} bytes {o['frame_link_B']} p95 {o['p95_latency_slots']} max {o['max_latency_slots']} maxqueue {o['peak_link_queue']} loss {o['failed_link_attempts']} retry {o['retries_scheduled']} drop {o['queue_drops']}")
