"""Independent exhaustive tiny schedule oracle; exact integers; no author import."""
from itertools import product

def mat(mask):return tuple(tuple((mask>>(2*i+j))&1 for j in range(2)) for i in range(2))
def eval_schedule(sched,s,d):
    old=(0,0);cur=tuple(int(i==s) for i in range(2));out=[cur]
    for a in sched[d:]:
        old,cur=cur,tuple(sum(a[i][j]*cur[j] for j in range(2))-old[i] for i in range(2))
        out.append(cur)
    return out

def children(m,j):
    if j<2:return {i for i in range(2) if m[i][j]}|{j+2}
    return {j-2}
def diff_children(a,b,j):
    return {i for i in range(2) if a[i][j]!=b[i][j]} if j<2 else set()

def test(A,B):
    total=safe=dirty=cancel=0
    for d,s in product(range(3),range(2)):
        actual=eval_schedule(A,s,d);old=eval_schedule(B,s,d)
        P={s};D=set()
        for t in range(d,3):
            for r in range(2):
                v=actual[t-d][r]-old[t-d][r]
                total+=1
                if r not in D:
                    assert v==0;safe+=1
                else:
                    dirty+=1;cancel+=v==0
            if t<2:
                D={i for j in D for i in children(A[t],j)}|{i for j in P for i in diff_children(A[t],B[t],j)}
                P={i for j in P for i in children(B[t],j)}
    return total,safe,dirty,cancel

acc=[0]*4;n=0
for m0,m1 in product(range(16),repeat=2):
    B=(mat(m0),mat(m1))
    for q,j in product(range(2),range(4)):
        masks=[m0,m1];masks[q]^=1<<j
        A=tuple(map(mat,masks))
        r=test(A,B)
        acc=[a+b for a,b in zip(acc,r)];n+=1
    # Equal topology but changed signs/magnitude; exact difference mask must include.
    for q,j in product(range(2),range(4)):
        if [m0,m1][q]>>j&1:
            A=[list(map(list,m)) for m in B];A[q][j//2][j%2]=-1
            r=test(A,B);acc=[a+b for a,b in zip(acc,r)];n+=1
# Full schedule identity and multiple changes deliberately included independently.
for m0,m1 in product(range(16),repeat=2):
    B=(mat(m0),mat(m1))
    for A in [B,(mat(m1),mat(m0)),(mat(m0^15),mat(m1^15))]:
        r=test(A,B);acc=[a+b for a,b in zip(acc,r)];n+=1
print('schedule pairs',n,'coefficients',acc[0],'safe',acc[1],'dirty',acc[2],'accidental equality',acc[3])
print('PASS')
