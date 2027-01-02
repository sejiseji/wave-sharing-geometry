#!/usr/bin/env python3
"""Finite dependency-cone check of a moving, zero-edged local wave window."""
import json
import random
from pathlib import Path

A, B, C = 1.94, -0.94, 0.20

def points(o, w, h):
    return ((x,z) for x in range(o,o+w) for z in range(h))

def interior(o,w,h):
    return {(x,z) for x in range(o+1,o+w-1) for z in range(1,h-1)}

def deps(p):
    x,z=p
    return (p,(x-1,z),(x+1,z),(x,z-1),(x,z+1))

def step(u,v,src,o,w,h):
    out={p:0.0 for p in points(o,w,h)}
    for p in interior(o,w,h):
        x,z=p
        a=u[p]
        lap=u[x-1,z]+u[x+1,z]+u[x,z-1]+u[x,z+1]-4.0*a
        out[p]=A*a+B*v[p]+C*lap+src.get(p,0.0)
    return out

def scroll(u,v,old,new,w,h):
    keep=interior(old,w,h)&interior(new,w,h)
    return ({p:u[p] if p in keep else 0.0 for p in points(new,w,h)},
            {p:v[p] if p in keep else 0.0 for p in points(new,w,h)},keep)

def mask_scroll(s,keep,o,w,h):
    # The fixed z edges are exact zero in BOTH reference and local domain.
    return (s&keep)|{p for p in points(o,w,h) if p[1] in (0,h-1)}

def mask_step(s,t,o,w,h):
    fixed_z={p for p in points(o,w,h) if p[1] in (0,h-1)}
    return fixed_z|{p for p in interior(o,w,h) if p in t and all(q in s for q in deps(p))}

def counterexample():
    # Source at the old live interior x=6 becomes a new zero side edge.
    w,h,old,new=8,5,0,-1
    g0={p:0.0 for p in points(-8,24,h)}
    l0={p:0.0 for p in points(old,w,h)}
    j={(6,2):1.0}
    g1=step(g0,g0,j,-8,24,h)
    l1=step(l0,l0,j,old,w,h)
    l1,l0,keep=scroll(l1,l0,old,new,w,h)
    g2=step(g1,g0,{},-8,24,h)
    l2=step(l1,l0,{},new,w,h)
    p=(5,2)
    assert p in keep and g2[p]==0.2 and l2[p]==0.0
    return {'position':list(p),'old_window':[0,7],'new_window':[-1,6],'source':[6,2],
            'direct':g2[p],'local':l2[p],'in_both_interiors':True}

def trial(seed,w=64,h=30,steps=72):
    r=random.Random(seed);o=0;go=-w;gw=3*w
    g={p:0.0 for p in points(go,gw,h)};gp=g.copy()
    u={p:0.0 for p in points(o,w,h)};v=u.copy()
    # Initially both states are known zero, including side boundaries.
    safe=set(u);prev_safe=safe.copy()
    protected=outside=outside_bad=0;protected_err=outside_err=0.0;shift_count=0
    overlap_checked=overlap_bad=0;nonempty_steps=0
    for n in range(steps):
        new=max(-w//2,min(w//2,o+(r.choice([-3,-1,0,1,3]) if n%4==0 else 0)))
        if new!=o:
            u,v,keep=scroll(u,v,o,new,w,h)
            safe=mask_scroll(safe,keep,new,w,h);prev_safe=mask_scroll(prev_safe,keep,new,w,h)
            shift_count+=1
        else: keep=interior(o,w,h)
        o=new
        source={}
        for _ in range(r.randrange(1,5)):
            q=(r.randrange(o+1,o+w-1),r.randrange(1,h-1))
            source[q]=source.get(q,0.0)+r.uniform(-1,1)
        # The same accepted ledger J is used by both methods. No external
        # impacts are being asserted recoverable by the local window.
        gu=step(g,gp,source,go,gw,h);lu=step(u,v,source,o,w,h)
        sn=mask_step(safe,prev_safe,o,w,h)
        checked=sn&interior(o,w,h)
        nonempty_steps+=bool(checked)
        for p in interior(o,w,h):
            error=abs(gu[p]-lu[p])
            if p in sn:
                protected+=1;protected_err=max(protected_err,error)
                assert error==0.0,(seed,n,p,error)
            else:
                outside+=1;outside_bad+=error>0;outside_err=max(outside_err,error)
            if p in keep:
                overlap_checked+=1;overlap_bad+=error>0
        g,gp=gu,g;u,v=lu,u;safe,prev_safe=sn,safe
    return dict(seed=seed,shifts=shift_count,protected_values=protected,protected_max_err=protected_err,
                outside_values=outside,outside_different=outside_bad,outside_max_err=outside_err,
                overlap_values=overlap_checked,overlap_different=overlap_bad,steps_with_protected_interior=nonempty_steps)

def main():
    runs=[trial(s) for s in range(12)]
    fields=['protected_values','outside_values','outside_different','overlap_values','overlap_different','shifts']
    report={'coefficients':[A,B,C],'world_window':[64,30],'steps_per_trial':72,'runs':len(runs),
            **{key:sum(a[key] for a in runs) for key in fields},
            'max_protected_error':max(a['protected_max_err'] for a in runs),
            'max_outside_error':max(a['outside_max_err'] for a in runs),
            'counterexample':counterexample(),'detail':runs}
    assert report['protected_values']>0 and report['outside_different']>0 and report['overlap_different']>0
    print(json.dumps(report,indent=2))

if __name__=='__main__':main()
