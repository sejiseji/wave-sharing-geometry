from dataclasses import replace
from planner import *
import json
import random

def simple():
    H=3;n=2
    return Problem("synthetic-run","identity-model",1,n,1,
        (eye(n),)*H,(mat([[1],[2]]),)*H,((Q(1),),(Q(-2),),(Q(3),)),
        (mat([[1,0]]),)*H+(eye(n),),(5,5,5,1),
        (Rep("Direct",eye(n),5,12,15,1),Rep("Q",mat([[1,0]]),2,1,1,1)),
        Costs(switch=1,capture=4,storage_per_slot=1,append_per_input_slot=1,
              replay_per_step=4,projection_per_row=1,release_per_slot=1))

def gstat(g):
    return {"vertices":sum(map(len,g.layers)),
            "edges":len(g.starts)+sum(map(len,g.outgoing.values()))}

def direct_only_cost(p,path):
    # Alternative baseline with a single predetermined Direct representation.
    g=build(replace(p,reps=(p.reps[0],)))
    val,best=dynamic(g)
    return val,describe(g,best)

def examples():
    p=simple();g=build(p);opt=dynamic(g);ex,count=exhaustive(g)
    assert opt[0]==ex[0]
    greedy_total,gr=greedy(g);assert greedy_total is None
    baseline,baseline_path=direct_only_cost(p,opt[1])
    assert opt[0]<baseline and any(e.retention=="capture" for e in opt[1])
    assert any(e.route=="replay" for e in opt[1])
    result={"nominal_cost_unit":"arbitrary exact integer units; not measured time",
      "greedy_no_path":{"path":describe(g,gr),"reason":"lost hidden coordinate, no valid replay source"},
      "offline_optimum":{"path":describe(g,opt[1]),"charges":charge_summary(opt[1]),"complete_paths":count,
          "exact_observations_verified":execute_verify(p,opt[1],[2,7]),**gstat(g)},
      "always_direct":{"cost":baseline,"path":baseline_path},
      "retention_premium_worth_paying":{"saving_vs_always_direct":baseline-opt[0]},
    }
    # Identical first three observation requests but no final full-state
    # request: retaining replay information has no realized value. A policy
    # facing unknown future cannot be declared optimal for both workloads.
    short=replace(p,a=p.a[:-1],b=p.b[:-1],inputs=p.inputs[:-1],
                  observations=p.observations[:-1],queries=p.queries[:-1])
    gs=build(short);sopt=dynamic(gs);se,_=exhaustive(gs)
    assert sopt[0]==se[0]
    assert all(e.dst is None or e.dst.cp is None for e in sopt[1])
    result["same_prefix_no_later_full_state_request"]={
        "optimal_cost":sopt[0],"path":describe(gs,sopt[1]),
        "retention_not_selected":True}
    # Enforced initial restricted representation, without checkpoint: no path.
    no=build(p,allow_initial_checkpoint=False,only_initial_rep=1)
    assert dynamic(no) is None and exhaustive(no)==(None,0)
    result["no_safe_path"]={**gstat(no),"complete_paths":0,"initial":"Q, no retained exact source"}
    # Same time/representation but different retention history must not merge.
    live=next(s for s in g.layers[2] if s.rep==1 and replay_available(p,s))
    lost=next(s for s in g.layers[2] if s.rep==1 and s.cp is None)
    stale=next(s for s in g.layers[2] if s.rep==1 and s.cp is not None and not replay_available(p,s))
    assert len(g.outgoing[live])>0 and not g.outgoing[lost] and not g.outgoing[stale]
    assert not valid_state(p,replace(live,cp=Checkpoint(("foreign","identity-model",1),0)))
    assert not valid_state(p,replace(live,cp=Checkpoint(("synthetic-run","identity-model",2),0)))
    assert not valid_state(p,replace(live,log_end=3)) # future input claimed
    result["same_label_different_information"]={
        "at":2,"representation":"Q","live_successors":len(g.outgoing[live]),
        "lost_successors":len(g.outgoing[lost]),"stale_successors":len(g.outgoing[stale]),
        "foreign_run_epoch_and_future_log_rejected":True}
    # Lost hidden coordinate sometimes becomes irrelevant due to actual dynamics.
    collapse=replace(p,a=(eye(2),eye(2),mat([[1,0],[0,0]])))
    g2=build(collapse,False,1);o2=dynamic(g2)
    assert o2 is not None and all(e.route!="replay" for e in o2[1])
    result["information_recovery_via_model_collapse"]={
        "path":describe(g2,o2[1]),"exact_observations_verified":execute_verify(collapse,o2[1],[1,9])}
    # Large cost in arbitrary-precision arithmetic: no wrap/negative coercion.
    huge=replace(p,costs=replace(p.costs,storage_per_slot=2**70))
    gh=build(huge);d=dynamic(gh);e,_=exhaustive(gh)
    assert d[0]==e[0] and d[0]>2**64
    result["big_integer_cost_checked"]={"optimal":d[0]}
    try:build(replace(p,costs=replace(p.costs,capture=-1)))
    except ValueError: result["negative_cost_rejected"]=True
    else:raise AssertionError("negative cost accepted")
    return result

def randomized(seed=615,rounds=96):
    rng=random.Random(seed)
    fields={"graphs":0,"vertices":0,"edges":0,"complete_paths":0,
            "no_path":0,"exact_observations_verified":0,"greedy_no_path":0,
            "greedy_suboptimal":0,"local_factor_edges_checked":0}
    for k in range(rounds):
        n=rng.choice([1,2]);H=rng.choice([1,2,3]);m=1
        def rs(rank):
            return tuple(eye(n)[j] for j in sorted(rng.sample(range(n),rank)))
        # some contracts contain arbitrary noncoordinate observation rows;
        # candidate reps can also be noncoordinate, but are always independent.
        reps=[Rep("D",eye(n),rng.randrange(4),rng.randrange(5),rng.randrange(4),rng.randrange(4)),
              Rep("Q",rs(rng.randrange(n)),rng.randrange(4),rng.randrange(5),rng.randrange(4),rng.randrange(4))]
        if n==2:
            reps.append(Rep("sum",mat([[1,1]]),rng.randrange(4),rng.randrange(5),rng.randrange(4),rng.randrange(4)))
        a=tuple(mat([[rng.choice([-1,0,1]) for _ in range(n)] for _ in range(n)]) for _ in range(H))
        b=tuple(mat([[rng.choice([-1,0,1])] for _ in range(n)]) for _ in range(H))
        inp=tuple((Q(rng.randrange(-2,3)),) for _ in range(H))
        obs=tuple(rs(rng.randrange(n+1)) for _ in range(H+1))
        p=Problem("random-"+str(k),"model-"+str(k),1,n,m,a,b,inp,obs,
                  tuple(rng.randrange(4) for _ in range(H+1)),tuple(reps),
                  Costs(*(rng.randrange(4) for _ in range(7))))
        # Include inaccessible starts to assert no-path handling.
        only=None if k%3==0 else rng.randrange(len(reps))
        g=build(p,allow_initial_checkpoint=(k%4!=0),only_initial_rep=only)
        d=dynamic(g);e,c=exhaustive(g)
        assert (d is None)==(e is None)
        fields["graphs"]+=1;fields["complete_paths"]+=c
        stats=gstat(g)
        fields["vertices"]+=stats["vertices"];fields["edges"]+=stats["edges"]
        # Independent constructive local factor test for all potential
        # representation pairs at every epoch, including refused pairs.
        for t in range(H):
            for prev in p.reps:
                for new in p.reps:
                    target=mul(new.rows,p.a[t],n)
                    permit=contained(target,prev.rows,n)
                    try:solve_factor(prev.rows,target,n);witness=True
                    except ValueError:witness=False
                    assert permit==witness
                    fields["local_factor_edges_checked"]+=1
        if d is None:
            fields["no_path"]+=1;continue
        assert d[0]==e[0]==charge_summary(d[1])["total"]
        x=[rng.randrange(-3,4) for _ in range(n)]
        fields["exact_observations_verified"]+=execute_verify(p,d[1],x)
        gv,_=greedy(g)
        if gv is None:fields["greedy_no_path"]+=1
        elif gv>d[0]:fields["greedy_suboptimal"]+=1
    return {"seed":seed,**fields}

if __name__=="__main__":
    result={"deterministic":examples(),"random":randomized()}
    print(json.dumps(result,indent=2,ensure_ascii=False))
