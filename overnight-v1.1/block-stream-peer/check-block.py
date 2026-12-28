#!/usr/bin/env python3
"""Exact small block-state negative cases, independent of Rust."""
from fractions import Fraction as F

def mv(a,v):return [sum(x*y for x,y in zip(r,v))for r in a]
def u_step(q,u,old):return [a-b for a,b in zip(mv(q,u),old)]
def main():
    # Mass-weighted linear oscillator: physical state uses unequal masses,
    # so symmetric spring does not make ordinary point-force/displacement
    # response symmetric under acceleration-coordinate point injection.
    k=F(1,4);m0=F(1);m1=F(2)
    q=[[2-k/m0,k/m0],[k/m1,2-k/m1]];u0=[F(1),F(0)];u1=[F(0),F(1)]
    a=u_step(q,u0,[F(0),F(0)])[1];b=u_step(q,u1,[F(0),F(0)])[0]
    assert a==F(1,8) and b==F(1,4) and m1*a==m0*b
    print('PASS unequal-mass ordinary point swap fails: K0->1=',a,' K1->0=',b,'; mass-weighted relation holds')
    # Signed rotation / derivative-like block terms cannot be represented by
    # a nonnegative edge Laplacian, although the matrix is real symmetric.
    q2=[[F(3,2),F(-1,8)],[F(-1,8),F(3,2)]]
    assert q2[0][1]<0 and q2[1][0]<0 and q2[0][1]==q2[1][0]
    print('PASS real symmetric signed off-diagonal is outside positive-edge graph model')
    # Layer exchange only commutes for identical parameters.
    a=F(1,8);b=F(1,4);k=F(1,8)
    Q=[[2-a-k,a,k,F(0)],[a,2-a-k,F(0),k],[k,F(0),2-b-k,b],[F(0),k,b,2-b-k]]
    perm=[2,3,0,1];assert any(Q[i][j]!=Q[perm[i]][perm[j]]for i in range(4)for j in range(4))
    print('PASS unequal layer weights invalidate layer swap')
    # Linear field sum, nonlinear render operation: clipped and squared cases.
    def clamp(x):return max(F(0),min(F(1),x))
    a=F(3,4);b=F(3,4);assert clamp(a+b)!=clamp(a)+clamp(b)
    a=F(1);b=-F(1);assert (a+b)**2!=a*a+b*b
    print('PASS clipping/energy shading after sum differs from sum of separately shaded contributions')
if __name__=='__main__':main()
