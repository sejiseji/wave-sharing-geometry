"""Game-independent synthetic checks for WSG-APP-FP-001.
Python 3.8+, standard library; no assets, game engine, networking, or timing claims.
"""
import itertools
import json
import math
import random
import struct
from dataclasses import dataclass
from fractions import Fraction as F


def phase_bank():
    """Four finite choices for each of seven distinct clock arguments."""
    def slot(key, lane):
        return (key*17 + (key//4)*3 + lane*7) % 4
    def signal(q, t):
        phase = q * 1.570796
        return .68*math.sin(t+phase) + .32*math.sin(t*.53+phase*1.4)
    count = 0
    for tick in range(91):
        t = tick/60
        clocks = [t*.64, t*1.19, t*.74] + [t*1.08+train*.91 for train in range(4)]
        for lane, clock in enumerate(clocks, 1):
            bank = [signal(q, clock) for q in range(4)]
            for key in range(113):
                assert bank[slot(key, lane)] == signal(slot(key, lane), clock)
                count += 1
    return {"exact_float_values": count, "banks_per_clock": 7, "choices_per_bank": 4}


# Artificial coefficients, not a proprietary game recipe. A(x) may itself
# contain nonlinear spatial structure, provided it has no phase dependence.
TERMS = ((.8, .71, .17, 1.9, .13, 1.0),
         (.3, 2.6, .08, 3.2, -.7, -.6),
         (.19, 4.2, 0., 1., .2, .37))

def a_of(x, term):
    _, a, d, k, offset, _ = term
    return a*x + d*math.sin(k*x) + offset

def direct(x, phi):
    return sum(w*math.sin(a_of(x, term)+b*phi)
               for term in TERMS for w, _, _, _, _, b in (term,))

def basis(x):
    return [(math.sin(a_of(x, term)), math.cos(a_of(x, term))) for term in TERMS]

def coeff(phi):
    return [(w*math.cos(b*phi), w*math.sin(b*phi)) for w, _, _, _, _, b in TERMS]

def combine(s, c):
    return sum(si*co + ci*sn for (si, ci), (co, sn) in zip(s, c))

def half(x):
    return struct.unpack("<e", struct.pack("<e", x))[0]

def finite_factor_and_approx():
    rng = random.Random(270102)
    xs = [-2+4*i/127 for i in range(128)]
    ps = [-.8+7.8*i/100 for i in range(101)]
    bases, coeffs = [basis(x) for x in xs], [coeff(p) for p in ps]
    max_factor = max(abs(direct(x,p)-combine(bases[i],coeffs[j]))
                     for i,x in enumerate(xs) for j,p in enumerate(ps))
    assert max_factor < 1e-13
    # Bilinear interpolation on two closed intervals, NO 2pi wrap.
    nx, np = 129, 65
    x0,x1,p0,p1 = -2.,2.,-.8,7.
    hx,hp = (x1-x0)/(nx-1),(p1-p0)/(np-1)
    table = [[half(direct(x0+i*hx,p0+j*hp)) for i in range(nx)] for j in range(np)]
    # |d_xx sin(A)|<=|A'|^2+|A''|, and |d_phiphi sin(A+b*phi)|<=b^2.
    bx = sum(abs(w)*((abs(a)+abs(d*k))**2+abs(d*k*k))
             for w,a,d,k,_,b in TERMS)
    bp = sum(abs(w)*b*b for w,a,d,k,_,b in TERMS)
    # |F(x,phi)|<=sum |w|=1.29 <2; half round-nearest error <=2^-11.
    # Add slack for this finite binary64 evaluation, not a GPU certificate.
    bound = (hx*hx*bx+hp*hp*bp)/8 + 2**-11
    eps = bound+1e-12
    def approx(x,p):
        if not (x0<=x<=x1 and p0<=p<=p1):
            return direct(x,p)
        u,v=(x-x0)/hx,(p-p0)/hp
        i,j=min(nx-2,max(0,int(u))),min(np-2,max(0,int(v)))
        u,v=min(1,max(0,u-i)),min(1,max(0,v-j))
        return ((1-v)*((1-u)*table[j][i]+u*table[j][i+1]) +
                v*((1-u)*table[j+1][i]+u*table[j+1][i+1]))
    mx=0.
    bad=fallback=outside_bad=0
    decisions=0
    for _ in range(5000):
        x,p=rng.uniform(x0,x1),rng.uniform(p0,p1)
        a,b=direct(x,p),approx(x,p)
        mx=max(mx,abs(a-b))
        # Midpoint deliberately creates hard near-threshold inputs, together
        # with independent offsets and an exact tie.
        for z in [(a+b)/2,a,a+rng.uniform(-.02,.02)]:
            truth=a>=z
            unsafe=b>=z
            use_direct=abs(b-z)<=eps
            guarded=truth if use_direct else unsafe
            bad+=truth!=unsafe
            fallback+=use_direct
            outside_bad+=(truth!=unsafe and not use_direct)
            decisions+=1
            assert guarded==truth
    assert mx <= eps and bad>0 and outside_bad==0
    assert approx(x1+1,p1)==direct(x1+1,p1)
    # Fractional b means a blanket 2pi phase reduction is unsound.
    wrap_error = abs(direct(.27,.4)-direct(.27,.4+math.tau))
    assert wrap_error > .01
    return {"factor_tests": len(xs)*len(ps), "max_factor_error": max_factor,
            "approx_tests": 5000, "max_approx_error": mx, "real_interpolation_quantization_bound": bound,
            "threshold_tests": decisions, "unguarded_mismatches": bad,
            "guarded_fallback": fallback, "outside_guard_mismatches": outside_bad,
            "phase_wrap_negative_error": wrap_error, "outside_domain_direct": True}


@dataclass
class Patch:
    period: int
    phase: int
    life: int
    locked: bool = True
    peak: int = -99
    wait_until: int = -99
    born: int = -99
    epoch: int = -1


def dormant(p,t):
    return p.locked and t>p.wait_until and t-p.born>=p.life

def step(p,t,policy):
    """Artificial state machine: epoch transition, arm, birth, display.
    Only the pure front read is skipped for a dormant patch.
    """
    if policy=="unsafe_before_restart" and dormant(p,t):
        return None,0
    within=(t+p.phase)%p.period
    epoch=(t+p.phase)//p.period
    if p.epoch!=epoch:
        p.epoch=epoch
        p.locked=False
        p.peak=-99
        p.wait_until=-99
    if policy=="guarded" and dormant(p,t):
        return None,0
    front=2*min(within,p.period-within)+p.phase
    if not p.locked:
        p.peak=max(p.peak,front)
        if within>p.period//2 and p.peak>front:
            p.locked=True
            p.wait_until=t+2
    if t<=p.wait_until and p.peak-front>=2:
        p.born=t
        p.wait_until=-99
    observation=(p.phase,p.born,front) if t-p.born<p.life else None
    return observation,1

def rest_and_restart():
    import copy
    reference=[Patch(9+i%9,i%4,1+i%3) for i in range(81)]
    candidate=copy.deepcopy(reference)
    unsafe=copy.deepcopy(reference)
    cnt=skipped=unsafe_mismatches=0
    for tick in range(240):
        for a,b,c in zip(reference,candidate,unsafe):
            out_a,work_a=step(a,tick,"direct")
            out_b,work_b=step(b,tick,"guarded")
            out_c,_=step(c,tick,"unsafe_before_restart")
            assert a==b and out_a==out_b
            unsafe_mismatches+=(a!=c or out_a!=out_c)
            cnt+=work_a
            skipped+=work_a-work_b
    assert skipped>0 and unsafe_mismatches>0
    return {"patch_ticks":cnt,"front_reads_skipped":skipped,
            "guarded_state_and_observation_mismatches":0,
            "unsafe_before_restart_mismatches":unsafe_mismatches}


# Exact rational finite rain ledger: retain event identity outside of the
# spatial deposition. Both edge handling modes are separate fixed contracts.
W,H,T=6,5,10
def zero():
    return [F(0)]*(W*H)
def deposit(events):
    # event=(id,tick,x,y,amplitude) with rational interior coordinates.
    fields=[zero() for _ in range(T)]
    for _,t,x,y,amplitude in events:
        i,j=math.floor(x),math.floor(y)
        u,v=x-i,y-j
        weights=((1-u)*(1-v),u*(1-v),(1-u)*v,u*v)
        assert sum(weights)==1
        for (dx,dy),w in zip(((0,0),(1,0),(0,1),(1,1)),weights):
            fields[t][(j+dy)*W+i+dx]+=amplitude*w
    return fields

def waves(inputs,boundary):
    previous=zero();current=zero();history=[]
    for incoming in inputs:
        following=zero()
        for j,i in itertools.product(range(H),range(W)):
            if boundary=="fixed" and (i in (0,W-1) or j in (0,H-1)):
                continue
            k=j*W+i
            n=sum(current[((j+dy)%H)*W+(i+dx)%W] for dx,dy in ((1,0),(-1,0),(0,1),(0,-1)))
            lap=n-4*current[k]
            following[k]=(2-F(1,16))*current[k]-(1-F(1,16))*previous[k]+F(1,8)*lap+incoming[k]
        previous,current=current,following
        history.append(current)
    return history

def observer(history):
    q0=q1=F(0); trajectory=[]
    for frame in history:
        # Any fixed linear readout works; one central spatial difference.
        f=frame[2*W+3]-frame[2*W+1]
        q2=(2-F(1,8)-F(1,4))*q1-(1-F(1,8))*q0+f*F(1,3)
        trajectory.append(q2)
        q0,q1=q1,q2
    return trajectory

def rain():
    events=[(1,1,F(9,4),F(5,4),F(1)),(2,4,F(11,4),F(9,4),F(3,4)),(3,4,F(13,4),F(7,4),F(-1,2))]
    values=observations=0
    for boundary in ("fixed","periodic"):
        separate=[waves(deposit([event]),boundary) for event in events]
        shared=waves(deposit(events),boundary)
        for t in range(T):
            for k in range(W*H):
                assert shared[t][k]==sum(x[t][k] for x in separate)
                values+=1
        separate_observers=[observer(x) for x in separate]
        for i,q in enumerate(observer(shared)):
            assert q==sum(x[i] for x in separate_observers)
            observations+=1
    assert waves(deposit(events),"fixed")!=waves(deposit(events),"periodic")
    # Equal bilinear wave input, unequal individual identities / visible count
    two=[(1,2,F(5,2),F(17,8),F(1,2)),(2,2,F(5,2),F(23,8),F(1,2))]
    one=[(7,2,F(5,2),F(5,2),F(1))]
    assert deposit(two)==deposit(one)
    # Synthetic two-output timings; integer bins and distance gains are
    # independent observations of the continuous event positions.
    def clicks(es):
        paths=[[F(0)]*64 for _ in range(2)]
        for _,t,x,y,a in es:
            for channel,ear_y in enumerate([F(1),F(4)]):
                distance=abs(x-F(1,2))+abs(y-ear_y)
                k=t+int(distance*6)
                paths[channel][k]+=a/(1+distance)
        return paths
    assert len(two)!=len(one) and clicks(two)!=clicks(one)
    # Saturation of independent inputs is not the saturation of their sum.
    sat=lambda x:min(F(1),max(F(-1),x))
    assert sat(F(3,4))+sat(F(3,4))!=sat(F(3,4)+F(3,4))
    return {"exact_field_values":values,"exact_observer_values":observations,
            "same_deposit_different_visible_count":[len(two),len(one)],
            "different_channel_observations":True,"boundary_and_nonlinearity_negative":True}


if __name__=="__main__":
    result={"scope":"synthetic game-independent finite arithmetic checks; no timings, assets, physical validation, GPU certification or production benchmark",
            "phase_bank":phase_bank(),"basis_and_approximation":finite_factor_and_approx(),
            "rest_and_restart":rest_and_restart(),"rain_ledger":rain()}
    print(json.dumps(result, indent=2, sort_keys=True))
