#!/usr/bin/env python3
"""Exact Gaussian rational DFT and modal forcing vs direct periodic-grid recurrence."""
from fractions import Fraction as F
from random import Random
from pathlib import Path
import math,json

# Gaussian rationals; these four roots of unity are exact.
Z=(F(0),F(0)); I=(F(1),F(0))
R=(I,(F(0),F(1)),(-F(1),F(0)),(F(0),-F(1)))
def add(a,b):return (a[0]+b[0],a[1]+b[1])
def sub(a,b):return (a[0]-b[0],a[1]-b[1])
def mul(a,b):return (a[0]*b[0]-a[1]*b[1],a[0]*b[1]+a[1]*b[0])
def scale(a,g):return (a[0]*g,a[1]*g)
def zsum(it):
    a=Z
    for b in it:a=add(a,b)
    return a

def locations(nx,ny):return [(x,y) for y in range(ny) for x in range(nx)]
def dft(values,nx,ny,inverse=False):
    loc=locations(nx,ny); sign=1 if inverse else -1
    norm=F(1,len(loc)) if inverse else F(1)
    return [scale(zsum(mul(v,R[(sign*(4//nx*kx*x+4//ny*ky*y))%4])
                       for (x,y),v in zip(loc,values)),norm)
            for kx,ky in loc]

def P(q,H):
    a=F(0);b=F(1);out=[]
    for _ in range(H):
        out.append(b);a,b=b,q*b-a
    return out

def spatial_laplacian(u,nx,ny,wx,wy):
    # periodic stencil +/-x and +/-y. nx=2 repeats same neighbor twice.
    def at(x,y):return u[(y%ny)*nx+(x%nx)]
    return [wx*(at(x+1,y)+at(x-1,y)-2*at(x,y))+
            wy*(at(x,y+1)+at(x,y-1)-2*at(x,y))
            for x,y in locations(nx,ny)]

def direct(nx,ny,wx,wy,beta,initial_prev,initial,forcing):
    u=initial[:];p=initial_prev[:];out=[u]
    for t in range(1,len(forcing)):
        L=spatial_laplacian(u,nx,ny,wx,wy)
        L2=spatial_laplacian(L,nx,ny,wx,wy)
        nxt=[2*x+d-beta*dd-z+f for x,d,dd,z,f in zip(u,L,L2,p,forcing[t])]
        out.append(nxt);p,u=u,nxt
    return out

def modal(nx,ny,wx,wy,beta,prev,initial,forcing):
    n=nx*ny; H=len(forcing);loc=locations(nx,ny)
    qm=[]
    for x,y in loc:
        lam=2*wx*(1-R[(4//nx*x)%4][0])+2*wy*(1-R[(4//ny*y)%4][0])
        q=2-lam-beta*lam*lam
        qm.append(q)
    uhat=dft([(x,F(0)) for x in initial],nx,ny)
    phat=dft([(x,F(0)) for x in prev],nx,ny)
    fhat=[dft([(x,F(0)) for x in f],nx,ny) for f in forcing]
    polys=[P(q,H) for q in qm]
    out=[]
    for t in range(H):
        z=[]
        for j,k in enumerate(polys):
            v=sub(scale(uhat[j],k[t]),scale(phat[j],k[t-1] if t else F(0)))
            v=add(v,zsum(scale(fhat[s][j],k[t-s]) for s in range(1,t+1)))
            z.append(v)
        inv=dft(z,nx,ny,True)
        assert all(b==0 for a,b in inv)
        out.append([a for a,b in inv])
    return out,qm

def run(i,rng):
    nx=[1,2,4][i%3];ny=[1,2,4][(i//3)%3];n=nx*ny;H=5+i%8
    wx=F(i%4+1,32);wy=F(i%5+1,40)
    beta=[F(0),F(1,8),F(1,4)][i%3]
    if i==23:wx=F(1);wy=F(0);beta=F(0) # includes q=-2 if nx even
    a=[F(rng.randrange(-3,4),7) for _ in range(n)]
    b=[F(rng.randrange(-3,4),5) for _ in range(n)]
    f=[[F(0) if t==0 else F(rng.choice([0,0,1,-1]),11) for _ in range(n)] for t in range(H)]
    a2=[F(0)]*n;b2=[F(j==0) for j in range(n)];z=[[F(0)]*n for _ in range(H)]
    m,q=modal(nx,ny,wx,wy,beta,a,b,f)
    d=direct(nx,ny,wx,wy,beta,a,b,f);assert m==d
    m2,_=modal(nx,ny,wx,wy,beta,a2,b2,z)
    d2=direct(nx,ny,wx,wy,beta,a2,b2,z);assert m2==d2
    assert all(abs(x)<=2 for x in q)
    return {'nx':nx,'ny':ny,'H':H,'samples':2*n*H,
            'positive_endpoints':sum(x==2 for x in q),
            'negative_endpoints':sum(x==-2 for x in q)}

def negatives():
    H=24
    assert P(F(2),H)==[F(t+1) for t in range(H)]
    assert P(F(-2),H)==[F((-1)**t*(t+1)) for t in range(H)]
    assert P(F(201,100),H)[-1]>H # beyond |q|=2, no real theta
    # Nonuniform periodic cycle: change a single edge, DFT no longer
    # diagonalizes. Fourier mode k=1 is mapped into other modes.
    x=[I,R[1],R[2],R[3]]
    w=[F(1,8),F(1,8),F(1,8),F(1,4)]
    L=[Z]*4
    for i,e in enumerate(w):
        j=(i+1)%4
        d=scale(sub(x[j],x[i]),e)
        L[i]=add(L[i],d);L[j]=sub(L[j],d)
    inp=dft(x,4,1);out=dft(L,4,1)
    assert all(inp[i]==Z for i in [0,2,3]) and any(out[i]!=Z for i in [0,2,3])
    # q rounds to +2 in float before acos, so naïve sin ratio divides by zero.
    lam=F(1,2**60);theta=math.acos(1-float(lam)/2)
    assert theta==0 and lam>0
    # At q=-2, sin(pi) from float is not mathematically zero;
    # cancellation produces a large relative error at modest t.
    t=41;bad=math.sin((t+1)*math.pi)/math.sin(math.pi);exact=(-1)**t*(t+1)
    assert abs(bad-exact)>1
    # True endpoint recurrence repeated root produces linear growth,
    # not bounded oscillations. Outside the interval is exponential.
    return {'nonuniform_dft_offdiagonal':[str(v) for v in out],
            'rounding_q_endpoint':{'lambda':str(lam),'theta_float':theta},
            'negative_endpoint_naive':{'tick':t,'float':bad,'exact':exact},
            'endpoint_growth':str(P(F(2),H)[-1]),
            'outside_growth':str(P(F(201,100),H)[-1])}
def main():
    rng=Random(20261229);rows=[run(i,rng) for i in range(24)];w=negatives()
    print('24 exact Gaussian-rational DFT grid cases passed')
    for k in ('samples','positive_endpoints','negative_endpoints'):print(k,sum(r[k] for r in rows))
    print('negative witnesses',json.dumps(w,sort_keys=True))
    Path('results/oracle.json').write_text(json.dumps({'cases':rows,'witness':w},indent=2)+'\n')
if __name__=='__main__':main()
