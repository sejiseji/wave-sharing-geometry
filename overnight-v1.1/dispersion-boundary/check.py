#!/usr/bin/env python3
"""Dispersion and support counterexamples for an artificial 1D periodic graph.
No external packages, no actual geography, no disaster prediction."""
from fractions import Fraction as F
from math import sqrt, tanh, sin, asin, cos, pi, sinh, isfinite
from pathlib import Path
import csv
OUT=Path(__file__).resolve().parent/'results'
OUT.mkdir(exist_ok=True)
def exact(q):
    return sqrt(tanh(q)/q) if q else 1.0
def shallow(q):return 1.
def bouss(q):return sqrt(1/(1+q*q/3))
def pade(q):return sqrt((1+q*q/15)/(1+2*q*q/5))
def truncated(q):
    # Function approximation for squared phase speed, not a stable PDE.
    return sqrt(1-q*q/3) if 1-q*q/3>=0 else None
def core(q,r,c,beta):
    # r=dx/depth, c=sqrt(gd)*dt/dx, theta=k dx.
    if q==0:return 1.0
    theta=q*r
    if not(0<theta<=pi):return None
    lam=4*c*c*sin(theta/2)**2
    b=lam+beta*lam*lam
    assert b<4.
    return 2*asin(sqrt(b)/2)/(c*theta)
def err(val,truth):return 100*(val/truth-1) if val is not None else None
def tsv(name,headers,rows):
    with (OUT/name).open('w',newline='') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n')
        w.writerow(headers); w.writerows(rows)
def main():
    # Continuous normalized speed and discrete expression evaluated at
    # prescribed q, not falsely labeled discrete modes when q is non-integral.
    qs=[0.0,.1,.3,.5,1.,1.5,1.8,2.,3.,4.,5.,6.]
    headers=['kh','exact_c_over_sqrtgd','shallow_pct','classic_rational_pct','pade_11_pct','taylor_quadratic_pct','core_dx_d_1_8_beta0_pct','core_dx_d_1_8_beta1_8_pct']
    rows=[]
    for q in qs:
        x=exact(q)
        rows.append([q,x,err(shallow(q),x),err(bouss(q),x),err(pade(q),x),err(truncated(q),x),err(core(q,.125,.5,0),x),err(core(q,.125,.5,.125),x)])
    tsv('representative-kh.tsv',headers,rows)
    for row in rows:
        if row[0] in [.3,1.,1.8,3.]:
            print('kh =',row[0], 'exact=',row[1], 'shallow %=',row[2],'classic %=',row[3], 'Padé %=',row[4], 'core β0 %= ',row[6], 'core β.125 %=',row[7])
    # Phase-speed fit does not imply group-speed fit. Differentiate the
    # continuum rational phase speed, with no additional discrete solver.
    groups=[]
    for q in qs:
        x=q*q
        exact_g=exact(q)*.5*(1+2*q/sinh(2*q)) if q else 1.
        classic_g=bouss(q)/(1+x/3)
        pade_g=pade(q)*(1+x*((1/15)/(1+x/15)-(2/5)/(1+2*x/5)))
        groups.append([q,exact_g,err(1,exact_g),err(classic_g,exact_g),err(pade_g,exact_g)])
    tsv('group-speed-secondary.tsv',['kh','exact_group_c_over_sqrtgd','shallow_group_pct','classic_rational_group_pct','pade_group_pct'],groups)
    print('kh=1.8 group-speed error comparison:',next(x for x in groups if x[0]==1.8))
    # Fixed domain length/depth=32. Refining N holds q=2pi*m/32
    # exactly in every grid. Courant number is fixed at .5.
    rr=[]
    modes=[1,2,3,5,8,9,10,15,20,25,30]
    for n in [64,128,256,512,1024]:
        r=32/n
        for m in modes:
            q=2*pi*m/32
            if m>n//2:continue
            x=exact(q)
            v0=core(q,r,.5,0)
            v1=core(q,r,.5,.125)
            assert v0 is not None and v1 is not None and v1>=v0
            rr.append([n,r,m,q,err(v0,x),err(v1,x),100*(v0-1),100*(v1-1)])
    tsv('periodic-grid.tsv',['vertices','dx_over_depth','mode','kh','core_beta0_error_pct','core_beta1_8_error_pct','core_beta0_vs_shallow_pct','core_beta1_8_vs_shallow_pct'],rr)
    print('fixed periodic mode 9, kh=',2*pi*9/32)
    for a in rr:
        if a[2]==9:print('N=',a[0], 'β0,β.125 errors %=',a[4],a[5])
    # Long-wave coefficient in c_num^2/c0^2:
    # [(beta*w)+(w-1)/12]*(dx/depth)^2 vs exact -1/3.
    coeff=[]
    for n in [64,128,256,512,1024]:
        r=32/n;w=.25
        for b in [0.,.125]:
            a=(b*w+(w-1)/12)*r*r
            coeff.append([n,r,b,a,-1/3])
            # Numerical independent limit at modest theta, avoid cancellation.
            q=0.001
            observed=(core(q,r,.5,b)**2-1)/(q*q)
            assert abs(observed-a)<1e-7,(n,b,observed,a)
    tsv('longwave-coeff.tsv',['vertices','dx_over_depth','beta','q_squared_coefficient_core','q_squared_coefficient_exact'],coeff)
    # [1/1] Padé in x=q² (aka [2/2] in q): compare Taylor coefficients
    # with exact tanh(q)/q through q^4, in exact rational arithmetic.
    a,b=F(1,15),F(2,5)
    assert a-b==F(-1,3)
    assert b*b-a*b==F(2,15)
    print('Padé exact low-order coefficient checks PASS')
    support_counterexamples()
def identity(n):return [[F(i==j) for j in range(n)]for i in range(n)]
def ring_a(n):return [[F(2 if i==j else -1 if j in ((i-1)%n,(i+1)%n) else 0)for j in range(n)] for i in range(n)]
def matmul(a,b):return [[sum(u*v for u,v in zip(row,col))for col in zip(*b)]for row in a]
def add(a,b):return [[x+y for x,y in zip(u,v)]for u,v in zip(a,b)]
def scale(a,s):return [[x*s for x in row]for row in a]
def inv(a):
    n=len(a);m=[list(u)+v for u,v in zip(a,identity(n))]
    for i in range(n):
        p=next(k for k in range(i,n)if m[k][i])
        m[i],m[p]=m[p],m[i]
        x=m[i][i];m[i]=[u/x for u in m[i]]
        for k in range(n):
            if k!=i:
                x=m[k][i]
                m[k]=[u-x*v for u,v in zip(m[k],m[i])]
    return [x[n:]for x in m]
def idft_real(q):
    n=len(q)
    return [sum(v*cos(2*pi*j*m/n)for m,v in enumerate(q))/n for j in range(n)]
def support_counterexamples():
    n=8;a=ring_a(n);i=identity(n)
    # dimensionless stable update with w=1/4.
    # Local reference B=w A+beta*w² A²
    w=F(1,4);beta=F(1,8)
    b_local=add(scale(a,w),scale(matmul(a,a),beta*w*w))
    q_local=add(scale(i,F(2)),scale(b_local,F(-1)))
    # A rational frequency correction inspired by Padé, NOT a full water solver.
    # A approximates depth²(-d_xx) at dx=d=1 for the 8-cycle.
    den=add(i,scale(a,F(2,5))); num=matmul(a,add(i,scale(a,F(1,15))))
    d_inv=inv(den)
    assert matmul(den,d_inv)==i==matmul(d_inv,den)
    b_pad=scale(matmul(num,d_inv),w)
    q_pad=add(scale(i,F(2)),scale(b_pad,F(-1)))
    # Actual discrete impulse update at t=1 from u0=e0 and u[-1]=0.
    # Exact rational verifies no false-zero due to float roundoff.
    l=[row[0]for row in q_local];p=[row[0]for row in q_pad]
    assert l[3]==l[4]==l[5]==0
    assert all(v!=0 for v in p)
    assert p[3]==p[5] and p[4]!=0
    assert all(q_pad[x][y]==q_pad[y][x]==q_pad[(x+1)%n][(y+1)%n]for x in range(n)for y in range(n))
    assert all(sum(row)==2 for row in q_pad)
    # Independently computed spectral diagonalization of rational Q.
    lamb=[4*sin(pi*m/n)**2 for m in range(n)]
    b=[float(w)*x*(1+x/15)/(1+2*x/5)for x in lamb]
    assert all(0<=x<4 for x in b)
    spec_pad=idft_real([2-x for x in b])
    assert max(abs(float(a)-b)for a,b in zip(p,spec_pad))<1e-14
    # Exact linear finite-depth gravity-wave frequency at periodic Fourier
    # modes, q_m=2*cos(omega_m*dt). Set g=d=dx=1,dt=1/2.
    # Numerical spectral collocation counterexample, not an actual flow solver.
    ks=[2*pi*min(m,n-m)/n for m in range(n)]
    q_spec=[2*cos(.5*sqrt(k*tanh(k)))for k in ks]
    exact_step=idft_real(q_spec)
    assert abs(exact_step[4])>1e-4
    tsv('support-counterexample.tsv',['vertex','distance_from_0','local_beta1_8_q_at_t1_rational','pade_q_at_t1_rational','pade_q_at_t1_float','spectral_q_at_t1_float'],
        [[j,min(j,n-j),str(l[j]),str(p[j]),float(p[j]),exact_step[j]]for j in range(n)])
    print('distance 4, t=1: local =',l[4],'; Padé =',p[4],float(p[4]),'; spectral =',exact_step[4])
    print('Padé eigenvalue B range:',min(b),max(b),'; Fourier comparison max error',max(abs(float(a)-b)for a,b in zip(p,spec_pad)))
    print('exact support, symmetry, stability and independent Fourier checks PASS')
if __name__=='__main__':main()
