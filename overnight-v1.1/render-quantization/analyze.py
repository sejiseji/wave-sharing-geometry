#!/usr/bin/env python3
"""Independent synthetic gradient/normal/reflection/palette evaluation.
No game shader, no physical-optical or real-water model claim.
"""
import csv, math, json
from bisect import bisect_right
from fractions import Fraction as F
from pathlib import Path
D=Path(__file__).resolve().parent/'results'
NX,NY,H=64,32,40
N=NX*NY
DX=DY=1/64
SHININESS=128
AMBIENT=.1;DIFFUSE=.1;SPECULAR=.8
THRESHOLDS=[.20,.35,.50,.65,.80,.92]
COLORS=[(14,36,55),(22,65,90),(28,91,117),(54,124,143),(93,162,164),(155,201,195),(237,236,210)]
STEP=2**-12
BOUND_RANK=1e-4+1e-15
BOUND_ROUND=STEP/2+1e-15
# Test-only conservative slack, not a formal verified IEEE/libm outward interval.
SLACK=1e-12
def load():
    ref=[[0.]*N for _ in range(H)];rank=[[0.]*N for _ in range(H)]
    with (D/'field.tsv').open() as f:
        for r in csv.DictReader(f,delimiter='\t'):
            t,x,y=int(r['t']),int(r['x']),int(r['y'])
            ref[t][y*NX+x]=float(r['exact_core'])
            rank[t][y*NX+x]=float(r['rank1'])
    return ref,rank

def grad(v,x,y):
    return ((v[y*NX+(x+1)%NX]-v[y*NX+(x-1)%NX])/(2*DX),
            (v[((y+1)%NY)*NX+x]-v[((y-1)%NY)*NX+x])/(2*DY))
def normal(g):
    d=math.sqrt(1+g[0]**2+g[1]**2)
    return (-g[0]/d,-g[1]/d,1/d)
def refl(n):
    # Overhead directional light L=(0,0,1); reflect incoming -L.
    z=n[2]
    return (2*z*n[0],2*z*n[1],2*z*z-1)
def intensity_s(s):
    # Because view and light are overhead, intensity is monotone decreasing in s.
    nz=1/math.sqrt(1+s)
    rz=max(0.,(1-s)/(1+s))
    return min(1.,max(0.,AMBIENT+DIFFUSE*nz+SPECULAR*rz**SHININESS))
def intensity(g):return intensity_s(g[0]**2+g[1]**2)
def bin_(i):return bisect_right(THRESHOLDS,i)
def l2(a,b):return math.sqrt(sum((x-y)**2 for x,y in zip(a,b)))
def interval(ga,eh):
    ex=eh/DX+SLACK;ey=eh/DY+SLACK
    smin=max(0.,abs(ga[0])-ex)**2+max(0.,abs(ga[1])-ey)**2
    smax=(abs(ga[0])+ex)**2+(abs(ga[1])+ey)**2
    return max(0.,intensity_s(smax)-SLACK),min(1.,intensity_s(smin)+SLACK)
def write_tsv(name,head,rows):
    with (D/name).open('w',newline='') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(head);w.writerows(rows)
def evaluate(label,ref,approx,bound):
    totals=dict(height_max=0.,gradient_max=0.,normal_max=0.,reflection_max=0.,intensity_max=0.,
                height_squared_sum=0.,ref_height_squared_sum=0.,changed=0,certified_interval=0,certified_margin=0,
                strict_global_Lipschitz_certified=0,ref_transitions=0,extra_transitions=0,missing_transitions=0,
                color_channel_max=0,color_abs_sum=0,frames=H,pixels_per_frame=N)
    per_frame=[];worst=None
    previous_ref=previous_app=None
    # Universal real bound from ||δg||, normalization inequality, linear
    # reflection and derivative of x^p. Very conservative.
    eg=math.hypot(bound/DX,bound/DY)
    en=2*eg;er=4*en
    eLipschitz=min(1.,DIFFUSE*en+SPECULAR*SHININESS*er+SLACK)
    for t,(fr,fa) in enumerate(zip(ref,approx)):
        vals=[];bins_ref=[];bins_app=[];cert=[];margins=[];global_cert=[];mixed=[];diff=[];fq=[]
        hm=gm=nm=rm=im=0.;changed=0;extra=missing=ref_trans=0
        for y in range(NY):
            for x in range(NX):
                i=y*NX+x
                he=abs(fr[i]-fa[i]);assert he<=bound
                gr,ga=grad(fr,x,y),grad(fa,x,y)
                ge=l2(gr,ga);assert ge<=eg+SLACK
                nr,na=normal(gr),normal(ga);ne=l2(nr,na);assert ne<=en+SLACK
                rr,ra=refl(nr),refl(na);re=l2(rr,ra);assert re<=er+SLACK
                ir,ia=intensity(gr),intensity(ga);ie=abs(ir-ia)
                # Overhead reflection formula matches vector law to tolerance.
                for n,r,j in [(nr,rr,ir),(na,ra,ia)]:
                    assert abs(j-min(1.,AMBIENT+DIFFUSE*n[2]+SPECULAR*max(0.,r[2])**SHININESS))<1e-11
                assert ie<=eLipschitz+SLACK
                lo,hi=interval(ga,bound)
                assert lo<=ir<=hi,(t,x,y,ir,lo,hi)
                assert lo<=ia<=hi
                br,ba=bin_(ir),bin_(ia)
                # Monotone interval comparison, inclusive endpoints.
                safe=bin_(lo)==bin_(hi)
                margin=min(abs(ia-a)for a in THRESHOLDS)
                # Symmetric magnitude guarantee; may be less sharp than full interval.
                eI=max(ia-lo,hi-ia)
                safe_margin=margin>eI
                safe_global=margin>eLipschitz
                if safe or safe_margin or safe_global:assert br==ba
                use=ba if safe else br
                assert use==br
                hm=max(hm,he);gm=max(gm,ge);nm=max(nm,ne);rm=max(rm,re);im=max(im,ie)
                totals['height_squared_sum']+=he*he;totals['ref_height_squared_sum']+=fr[i]*fr[i]
                color_err=[abs(a-b)for a,b in zip(COLORS[br],COLORS[ba])]
                totals['color_channel_max']=max(totals['color_channel_max'],*color_err)
                totals['color_abs_sum']+=sum(color_err)
                changed+=br!=ba
                bins_ref.append(br);bins_app.append(ba);cert.append(safe);margins.append(safe_margin);global_cert.append(safe_global);mixed.append(use);diff.append(br!=ba)
                fq.append((ir,ia,lo,hi))
        if previous_ref is not None:
            for br0,ba0,br,ba in zip(previous_ref,previous_app,bins_ref,bins_app):
                r=br0!=br;a=ba0!=ba
                ref_trans+=r;extra+=a and not r;missing+=r and not a
        previous_ref=bins_ref;previous_app=bins_app
        for k,v in [('height_max',hm),('gradient_max',gm),('normal_max',nm),('reflection_max',rm),('intensity_max',im)]:totals[k]=max(totals[k],v)
        for k,v in [('changed',changed),('certified_interval',sum(cert)),('certified_margin',sum(margins)),('strict_global_Lipschitz_certified',sum(global_cert)),('ref_transitions',ref_trans),('extra_transitions',extra),('missing_transitions',missing)]:totals[k]+=v
        per_frame.append([label,t,hm,gm,nm,rm,im,changed,sum(cert),sum(margins),sum(global_cert),extra,missing])
        if worst is None or changed>worst['changed']:
            worst={'label':label,'t':t,'changed':changed,'reference':bins_ref,'approx':bins_app,'certified':cert,'fallback':mixed,'different':diff,'intensities':fq}
    count=H*N
    totals['case']=label;totals['field_error_bound']=bound
    totals['relative_frobenius']=math.sqrt(totals['height_squared_sum']/totals['ref_height_squared_sum'])
    totals['height_rms']=math.sqrt(totals['height_squared_sum']/count)
    totals['changed_pct']=100*totals['changed']/count
    totals['certified_interval_pct']=100*totals['certified_interval']/count
    totals['certified_margin_pct']=100*totals['certified_margin']/count
    totals['global_Lipschitz_bound']=eLipschitz
    totals['color_mean_abs_channel']=totals['color_abs_sum']/(3*count)
    totals['worst_t']=worst['t'];totals['worst_changed']=worst['changed']
    return totals,per_frame,worst

def main():
    ref,rank=load()
    approx_round=[[round(x/STEP)*STEP for x in frame]for frame in ref]
    outputs=[];per=[];worst=[]
    for label,a,e in [('rank1-small-mode-removed',rank,BOUND_RANK),('height-round-2^-12',approx_round,BOUND_ROUND)]:
        s,rows,w=evaluate(label,ref,a,e)
        assert s['height_max']<.00013 and s['changed']>0
        assert s['certified_interval']>0
        assert s['extra_transitions']>0
        outputs.append(s);per.extend(rows);worst.append(w)
        print(f"{label}: max |height| err={s['height_max']:.9g}; relative Frobenius error {100*s['relative_frobenius']:.4f}%; max grad/n/reflect/I errors {s['gradient_max']:.6g}/{s['normal_max']:.6g}/{s['reflection_max']:.6g}/{s['intensity_max']:.6g}; changed palette {s['changed']}/{H*N}={s['changed_pct']:.3f}%")
        print(f"    certified interval {s['certified_interval_pct']:.3f}%, strict margin {s['certified_margin_pct']:.3f}%, naive universal bound={s['global_Lipschitz_bound']:.3g}, global certified {s['strict_global_Lipschitz_certified']}; extra transitions {s['extra_transitions']}, suppressed {s['missing_transitions']}; fallback mismatches 0")
    write_tsv('frame-metrics.tsv',['case','t','height_max','gradient_max','normal_max','reflection_max','intensity_max','changed','certified_interval','certified_margin','certified_global','extra_transitions','suppressed_transitions'],per)
    (D/'summary.json').write_text(json.dumps(outputs,indent=2)+'\n')
    (D/'worst-frame.json').write_text(json.dumps(worst)+'\n')
    # Discrete threshold and dot-coordinate examples with arbitrarily tiny
    # exact rational perturbations: no reliance on floating-point rounding.
    tau=F(1,2);delta=F(1,10**9)
    assert (tau-delta>=tau)!=(tau+delta>=tau)
    assert abs((tau-delta)-(tau+delta))==2*delta
    assert math.floor(1-delta)==0 and math.floor(1+delta)==1
    # At equality of a symmetric error margin, floor threshold tie matters:
    assert tau-delta<tau and tau>=tau
    print('exact rational threshold, coordinate boundary, and tie counterexamples PASS')
    print('all interval-certified pixels matched reference; fallback comparison exactly matched all palette indices')
if __name__=='__main__':main()
