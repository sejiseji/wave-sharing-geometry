#!/usr/bin/env python3
"""Independent packet decoder and exact dyadic ring kernel; no dependency on edge Rust."""
from pathlib import Path
from fractions import Fraction as F
import struct,json,hashlib
H=64;S=8;N=256;MAX_EVENTS=16;MAX_GAIN=2048;Q=8192;G=256;SCALE=Q*G
SRC=[0,8,64,72,128,136,192,200];ID=0x2026122900006404
ROOT=Path('../iot-edge-profile')
def dist(s,r):d=abs(s-r);return min(d,N-d)
def unit():
    # a_t = 8^t * u_t.  Exact integer recurrence derived independently
    # from u[t+1]=(14 u_t + left + right)/8 - u[t-1].
    prev=[0]*N;cur=[int(i==0) for i in range(N)];out=[]
    for t in range(H):
        out.append([F(y,8**t) for y in cur])
        nxt=[14*cur[i]+cur[(i-1)%N]+cur[(i+1)%N]-64*prev[i] for i in range(N)]
        prev,cur=cur,nxt
    return out
def parse(b,R,expected=ID):
    if R<1 or R>256 or len(b)<18:raise ValueError('header')
    magic,tag,srcs,rs,h,k,count=struct.unpack_from('<4sQB HBBB',b)
    if (magic,tag,srcs,rs,h,k)!=(b'WSI1',expected,S,R,H,13) or count>H:raise ValueError('contract')
    maps=tuple(b[18:18+S*R]);rowat=18+S*R;sampleat=rowat+3*count
    if len(b)<sampleat or len(maps)!=S*R or any(m!=255 and m>=count for m in maps):raise ValueError('maps')
    total=0;rows=[]
    for j in range(count):
        a,offset=struct.unpack_from('<BH',b,rowat+3*j)
        if a>=H or offset!=total:raise ValueError('rows')
        total+=H-a;rows.append((a,offset))
    if len(b)!=sampleat+2*total:raise ValueError('payload length')
    samples=struct.unpack_from('<'+'h'*total,b,sampleat)
    return maps,rows,samples
def coeff(parsed,R,s,r,t):
    maps,rows,samples=parsed
    if not(0<=s<S and 0<=r<R and 0<=t<H):raise ValueError('outside')
    j=maps[s*R+r]
    if j==255:return None
    a,off=rows[j]
    if t<a:return None
    return samples[off+t-a]
def validate(path,rs,U):
    b=path.read_bytes();R=len(rs);p=parse(b,R)
    omitted=0;maxerr=F(0);not_exact_round=0
    for s,source in enumerate(SRC):
        for r,receiver in enumerate(rs):
            d=dist(source,receiver)
            for t in range(H):
                a=coeff(p,R,s,r,t);raw=U[t][d]
                if a is None:
                    assert t<d and raw==0, (s,r,t,d,raw)
                    omitted+=1
                else:
                    assert t>=d
                    scaled=raw*Q
                    nearest=(scaled+F(1,2)).__floor__() if scaled>=0 else (scaled-F(1,2)).__ceil__()
                    not_exact_round+=a!=nearest
                err=abs(F(a or 0,Q)-raw)
                maxerr=max(maxerr,err)
    assert maxerr<=F(1,2*Q)
    # All truncations and malformed shape fields rejected independently.
    for n in range(len(b)):
        try:parse(b[:n],R)
        except ValueError:pass
        else:raise AssertionError(f'accepted truncation {n}')
    # Shape-valid corruption IS accepted — tag is not payload integrity.
    # Flip a single coefficient bit, and overwrite a valid map with 255.
    corrupt=bytearray(b);corrupt[-1]^=1
    assert parse(corrupt,R)!=p
    # Pick a real map entry; swapping it to omitted passes shape checks.
    j=next(i for i,x in enumerate(p[0]) if x!=255)
    corrupt=bytearray(b);corrupt[18+j]=255
    assert parse(corrupt,R)!=p
    return p,dict(R=R,bytes=len(b),sha256=hashlib.sha256(b).hexdigest(),rows=len(p[1]),coefficients=len(p[2]),observations=S*R*H,omitted=omitted,
                  max_error=str(maxerr),max_error_float=float(maxerr),exact_round_mismatches=not_exact_round,
                  truncations_rejected=len(b),valid_shape_corruption_accepted=2)
def events(k,burst):
    return [(0 if burst else i*7%H,i%S,-256 if i%3==0 else 384) for i in range(k)]
def direct_fixed(es):
    prev=[0]*N;cur=[0]*N;out=[]
    for t in range(H):
        nxt=[]
        for i,v in enumerate(cur):
            diff=cur[(i-1)%N]+cur[(i+1)%N]-2*v
            trunc=abs(diff)//8*(1 if diff>=0 else -1)
            z=2*v-prev[i]+trunc
            assert -(2**31)<=z<2**31
            nxt.append(z)
        for d,s,g in es:
            if d==t:
                nxt[SRC[s]]+=g*Q
                assert -(2**31)<=nxt[SRC[s]]<2**31
        out.append(nxt)
        prev,cur=cur,nxt
    return out
def check_session(rs,p,U,es):
    R=len(rs);maxerr=F(0);max_direct_error=F(0);direct=direct_fixed(es);maxd=0;visits=macs=peakvis=peakmac=0
    for t in range(H):
        live=[e for e in es if e[0]<=t]
        v=len(live)*R;visits+=v;peakvis=max(peakvis,v);m=0
        for r,receiver in enumerate(rs):
            exact=F(0);acc=0
            for d,s,g in live:
                age=t-d
                exact+=F(g,G)*U[age][(receiver-SRC[s])%N]
                c=coeff(p,R,s,r,age)
                if c is not None: acc+=g*c;m+=1
            assert abs(acc)<=2**30
            maxd=max(maxd,abs(acc));maxerr=max(maxerr,abs(F(acc,SCALE)-exact))
            max_direct_error=max(max_direct_error,abs(F(direct[t][receiver],SCALE)-exact))
        macs+=m;peakmac=max(peakmac,m)
    bound=F(sum(abs(g) for _,_,g in es),G*2*Q)
    assert maxerr<=bound
    return dict(peak_acc=maxd,visits=visits,macs=macs,peak_visits=peakvis,peak_macs=peakmac,
                max_error=float(maxerr),direct_max_error=float(max_direct_error),quant_bound=float(bound))
def main():
    U=unit()
    maxk=max(abs(x) for row in U for x in row)
    # Direct fixed-point perturbation bound: each local rounding < 1 Q21
    # count, propagate via exact same linear kernel; L1 norm sum over H.
    l1s=[sum(abs(x) for x in row) for row in U]
    perturb=sum(l1s[:-1])
    assert all(x==F(t+1) for t,x in enumerate(l1s)) # positive unit kernel here
    exact_bound=MAX_EVENTS*MAX_GAIN*Q*maxk
    direct_bound=exact_bound+perturb
    assert direct_bound<2**31-1
    p4,d4=validate(ROOT/'results/edge4.bin',[0,64,128,192],U)
    pa,da=validate(ROOT/'results/edge-full.bin',list(range(N)),U)
    cases={}
    for name,rs,p,es in [('distributed4',[0,64,128,192],p4,events(4,False)),
        ('distributed16',[0,64,128,192],p4,events(16,False)),
        ('burst16',[0,64,128,192],p4,events(16,True)),
        ('full_burst16',list(range(N)),pa,events(16,True)),
        ('max_gain16',[0,64,128,192],p4,[(0,0,2048)]*16)]:
        cases[name]=check_session(rs,p,U,es)
    results={'packets':[d4,da],'cases':cases,'max_kernel':str(maxk),'max_kernel_float':float(maxk),
             'direct_fixedpoint_error_bound_count':str(perturb),
             'direct_fixedpoint_error_bound':float(perturb/SCALE),
             'max_direct_amplitude_count_bound':float(direct_bound)}
    Path('results/audit.json').write_text(json.dumps(results,indent=2)+'\n')
    for p in [d4,da]:print(p)
    for n,x in cases.items():print(n,x)
    print('kernel max',float(maxk),'direct perturbation counts',perturb,'amplitude bound',float(direct_bound))
if __name__=='__main__':main()
