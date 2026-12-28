#!/usr/bin/env python3
"""Independent exact rational examples, no dynamic-correction code/import."""
from fractions import Fraction as F
from math import sqrt

def eye(n):return [[F(i==j) for j in range(n)] for i in range(n)]
def lap(n,edges):
    a=[[F(0) for _ in range(n)] for _ in range(n)]
    for i,j,w in edges:
        a[i][i]-=w;a[j][j]-=w;a[i][j]+=w;a[j][i]+=w
    return a

def mm(a,b):return [[sum(x*b[k][j] for k,x in enumerate(row)) for j in range(len(b[0]))] for row in a]
def mv(a,v):return [sum(x*y for x,y in zip(row,v)) for row in a]
def ma(a,b):return [[x+y for x,y in zip(ar,br)] for ar,br in zip(a,b)]
def ms(a,b):return [[x-y for x,y in zip(ar,br)] for ar,br in zip(a,b)]
def sm(a,k):return [[k*x for x in row] for row in a]
def va(a,b):return [x+y for x,y in zip(a,b)]
def vs(a,b):return [x-y for x,y in zip(a,b)]
def q(n,edges,beta=F(0)):
    l=lap(n,edges);return ms(ma(sm(eye(n),2),l),sm(mm(l,l),beta))
def direct(qs,src):
    out=[src[0]];old=[F(0)]*len(src[0]);u=src[0]
    for t,Q in enumerate(qs):
        nxt=va(vs(mv(Q,u),old),src[t+1]);out.append(nxt);old,u=u,nxt
    return out

def kernels(Q,H):
    r=[eye(len(Q))]
    if H>1:r.append(Q)
    for t in range(2,H):r.append(ms(mm(Q,r[-1]),r[-2]))
    return r

def correction(Q0,qs,src,wrong_baseline_only=False):
    H=len(src);R=kernels(Q0,H);zero=[F(0)]*len(Q0);jump=[zero[:] for _ in range(H)];out=[]
    for t in range(H):
        u=zero[:]
        for a in range(t+1):u=va(u,mv(R[t-a],va(src[a],jump[a])))
        out.append(u)
        if t+1<H:
            v=u if not wrong_baseline_only else direct([Q0]*t,src[:t+1])[-1]
            jump[t+1]=mv(ms(qs[t],Q0),v)
    return out

def unit(n,i):return [F(j==i) for j in range(n)]

def main():
    # time-ordered path: baseline disconnected, open 0-1 then 1-2.
    n=3;w=F(1,4);qb=q(n,[]);qs=[q(n,[(0,1,w)]),q(n,[(1,2,w)])];zero=[F(0)]*n
    src0=[unit(n,0),zero,zero];src2=[unit(n,2),zero,zero]
    y=direct(qs,src0);yr=direct(qs,src2);assert y==correction(qb,qs,src0);assert yr==correction(qb,qs,src2)
    assert y[0][2]==y[1][2]==0 and y[2][2]==w*w and yr[2][0]==0
    assert correction(qb,qs,src0,True)[2][2]==0
    print('PASS direction-time nonreciprocity and base-disconnected path: K_0to2(t2)=',y[2][2],' K_2to0(t2)=',yr[2][0])
    print('PASS wrong baseline-only correction gives zero instead of',y[2][2])
    # Simultaneous neighboring edges: immutable old time state, order invariance.
    n=3;es=[(0,1,F(1,8)),(1,2,F(1,4))];a=q(n,es);b=q(n,list(reversed(es)));assert a==b
    src=[unit(n,1),[F(0)]*n,[F(0)]*n];assert direct([a,b],src)==correction(q(n,[]),[a,b],src)
    print('PASS concurrent adjacent edge changes, exact old state and order-independent matrix assembly')
    # beta>0 correction escapes changed endpoints; full delta is mandatory.
    n=4;base=[(0,1,F(1,8)),(1,2,F(1,8)),(2,3,F(1,8))];changed=[base[0],(1,2,F(1,4)),base[2]];beta=F(1,8)
    qb=q(n,base,beta);qd=q(n,changed,beta);delta=ms(qd,qb)
    assert delta[0][2]!=0 and delta[3][1]!=0
    assert mv(delta,unit(n,2))[0]==-F(1,512)
    print('PASS dispersion extends support outside changed endpoints: deltaQ[0,2]=',delta[0][2],', deltaQ[3,1]=',delta[3][1])
    src=[unit(n,2),[F(0)]*n,[F(0)]*n];assert direct([qd,qd],src)==correction(qb,[qd,qd],src)
    # individually frozen stability does not bound periodic product
    ws=[F(1,8),F(1,8),F(7,8)];m=[[[2-2*w,-F(1)],[F(1),F(0)]] for w in ws]
    prod=mm(m[2],mm(m[1],m[0]));tr=prod[0][0]+prod[1][1];det=prod[0][0]*prod[1][1]-prod[0][1]*prod[1][0]
    assert tr==F(-191,64) and det==1 and all(2*w<4 for w in ws)
    rad=(abs(float(tr))+sqrt(float(tr*tr-4*det)))/2
    print('PASS individually oscillatory switching unstable: trace',tr,'det',det,'spectral_radius',rad)
    # finite exact time match for this unstable system says nothing about boundedness.
    n=2;seq=[q(n,[(0,1,ws[t%3])]) for t in range(21)];src=[unit(n,0)]+[[F(0)]*n for _ in seq];u=direct(seq,src);assert u==correction(q(n,[(0,1,F(1,8))]),seq,src)
    print('PASS exact finite dynamic correction during unstable switching; t21 diff mode',u[-1][0]-u[-1][1])
if __name__=='__main__':main()
