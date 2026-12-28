#!/usr/bin/env python3
"""Independent exact Gaussian-rational tests, no wsg-core or candidate imports."""
from dataclasses import dataclass
from fractions import Fraction as F
@dataclass(frozen=True)
class C:
    a:F=F(0); b:F=F(0)
    def __add__(self,z): return C(self.a+z.a,self.b+z.b)
    def __sub__(self,z): return C(self.a-z.a,self.b-z.b)
    def __neg__(self): return C(-self.a,-self.b)
    def __mul__(self,z): return C(self.a*z.a-self.b*z.b,self.a*z.b+self.b*z.a)
    def __truediv__(self,z):
        den=z.norm2();return C((self.a*z.a+self.b*z.b)/den,(self.b*z.a-self.a*z.b)/den)
    def conj(self):return C(self.a,-self.b)
    def norm2(self):return self.a*self.a+self.b*self.b

def z(a=0,b=0):return C(F(a),F(b))
def _sum(xs):
    out=z()
    for a in xs:out=out+a
    return out
def eye():return [[z(1),z()],[z(),z(1)]]
def trans(A):return [[A[j][i] for j in range(2)] for i in range(2)]
def adj(A):return [[v.conj() for v in r] for r in trans(A)]
def madd(A,B):return [[a+b for a,b in zip(ar,br)] for ar,br in zip(A,B)]
def msub(A,B):return [[a-b for a,b in zip(ar,br)] for ar,br in zip(A,B)]
def scale(A,c):return [[c*v for v in r] for r in A]
def mm(A,B):return [[_sum(A[i][k]*B[k][j] for k in range(2)) for j in range(2)] for i in range(2)]
def mv(A,x):return [_sum(a*b for a,b in zip(r,x)) for r in A]
def vadd(a,b):return [x+y for x,y in zip(a,b)]
def vsub(a,b):return [x-y for x,y in zip(a,b)]
def kernels(Q,h):
    out=[eye(),Q]
    for t in range(2,h):out.append(msub(mm(Q,out[-1]),out[-2]))
    return out[:h]
def direct(Q,e):
    old=[z(),z()];u=[z(),z()];out=[]
    for v in e:
        n=vadd(vsub(mv(Q,u),old),v);out.append(n);old,u=u,n
    return out

def convolve(Q,e):
    k=kernels(Q,len(e));out=[]
    for t in range(len(e)):
        u=[z(),z()]
        for j in range(t+1):u=vadd(u,mv(k[t-j],e[j]))
        out.append(u)
    return out

def real(A):return [[z(x.a) for x in r] for r in A]
def det(A):return A[0][0]*A[1][1]-A[0][1]*A[1][0]
def inv(A):return [[A[1][1]/det(A),-A[0][1]/det(A)],[-A[1][0]/det(A),A[0][0]/det(A)]]
def main():
    half=F(1,2);quarter=F(1,4);eighth=F(1,8)
    R=[[z(F(3,2)),z(quarter)],[z(quarter),z(F(5,4))]]
    e=[[z(1,half),z(0,-quarter)],[z(),z(quarter,half)],[z(-1,1),z()],[z(),z(quarter,-half)]]
    exact=direct(R,e);assert exact==convolve(R,e)
    re=direct(R,[[z(v.a) for v in r] for r in e]);im=direct(R,[[z(v.b) for v in r] for r in e]);paired=[[z(a.a,b.a) for a,b in zip(x,y)]for x,y in zip(re,im)]
    assert exact==paired and all(k==trans(k)==adj(k) for k in kernels(R,8))
    print('PASS real-symmetric time recurrence: real/imag independent, exact phase-preserving convolution, ordinary swap over 8 lags')
    H=[[z(F(3,2)),z(0,eighth)],[z(0,-eighth),z(F(3,2))]]
    assert H==adj(H) and H!=trans(H)
    hk=kernels(H,8);assert all(k==adj(k) for k in hk)
    assert hk[1][1][0]==z(0,-eighth) and hk[1][0][1]==z(0,eighth)
    es=[[z(1),z()],[z(),z()]]
    got=direct(H,es);wrong=direct(real(H),es);assert got[1][1]==z(0,-eighth) and wrong[1][1]==z()
    assert direct(H,e)==convolve(H,e)
    print('PASS Hermitian (not symmetric): K0->1(t1)=-i/8, K1->0(t1)=+i/8, conjugate swap; independent real-only paths fail')
    S=[[z(F(3,2)),z(0,eighth)],[z(0,eighth),z(F(3,2))]]
    assert S==trans(S) and S!=adj(S)
    assert all(k==trans(k) for k in kernels(S,8))
    assert kernels(S,2)[1][1][0]==kernels(S,2)[1][0][1]==z(0,eighth)
    assert kernels(S,2)[1][1][0]!=kernels(S,2)[1][0][1].conj()
    print('PASS complex symmetric (not Hermitian): equal swap +i/8, conjugation is wrong; no stability implied')
    a=z(1);b=z(0,1);c=z(-1)
    assert (a+a).norm2()==4 and (a+b).norm2()==2 and (a+c).norm2()==0
    for u,v in [(a,a),(a,b),(a,c),(z(half,quarter),z(-quarter,half))]:
        assert (u+v).norm2()==u.norm2()+v.norm2()+2*(u*v.conj()).a
    print('PASS coherent intensity: 4,2,0 vs naive sum=2; cross term indispensable')
    # R0=I implies off-diagonal t=0 value zero. Z-transform of whole
    # impulse sequence at z=i/2 has a nonzero off-diagonal, not Hermitian.
    lam=z(0,half);M=madd(msub(eye(),scale(R,lam)),scale(eye(),lam*lam));G=inv(M)
    assert mm(M,G)==eye() and G==trans(G) and G!=adj(G)
    assert kernels(R,2)[0][1][0]==z() and G[1][0]!=z()
    print('PASS causal time-prefix does not imply frequency zero: G(i/2) offdiag=',G[1][0],'; complex symmetric, not Hermitian')
    Mh=madd(msub(eye(),scale(H,lam)),scale(eye(),lam*lam));Gh=inv(Mh)
    assert Gh!=adj(Gh)
    print('PASS Hermitian time kernels need not produce Hermitian complex-frequency resolvent')
    # An undamped closed model can have a pole at z=1 (constant mode).
    L=[[z(F(3,2)),z(half)],[z(half),z(F(3,2))]]
    M=msub(scale(eye(),z(2)),L);assert det(M)==z();assert mv(M,[z(1),z(1)])==[z(),z()]
    print('PASS z=1 stationary resolvent singular: no generic finite steady response at resonance')
if __name__=='__main__': main()
