from itertools import product, accumulate
from fractions import Fraction
count = 0
worst = {m: Fraction(1) for m in range(1, 7)}
consistent = worst.copy()
for n in range(6):
    for deltas in product(range(5), repeat=n):
        prefixes = [0, *accumulate(deltas)]
        total = prefixes[-1]
        for k in range(16):
            for m in range(1, 7):
                for pred in (False, True):
                    # Independently locate first crossing; compare all possible purchases.
                    # This includes a single very large or zero-saving event, and ties.
                    T = (k+m-1)//m if pred else m*k
                    i = next((i for i, p in enumerate(prefixes[1:]) if p >= T), None)
                    actual = total if i is None else prefixes[i] + k
                    oracle = min([total] + [p+k for p in prefixes[:-1]])
                    # Include independent nonnegative shared bases; both total bounds.
                    for b in (0, 7, 31):
                        a, o = actual+b, oracle+b
                        assert o <= a <= (m+1)*o, (deltas,k,m,pred,b,a,o)
                        if pred == (total >= k):
                            assert m*a <= (m+1)*o
                        if o:
                            r = Fraction(a,o)
                            worst[m] = max(worst[m],r)
                            if pred == (total >= k):
                                consistent[m] = max(consistent[m],r)
                        count += 1
print(f"independent exact integer cases: {count}")
print("m: worst observed, correct-forecast worst observed")
for m in worst:
    print(m, worst[m], consistent[m])
# Sharp asymptotic branches: early incorrect total just reaches ceil(K/m);
# late incorrect total builds rental until mK-1 then crosses. Correct long
# forecast pays early after accumulating ceil(K/m)-1; with K divisible by m.
for m in (2,3,6):
    k=100*m
    early_bad=Fraction(k, k//m)
    late_bad=Fraction(m*k-1+k,k)
    early_good=Fraction(k+k//m-1,k)
    assert early_bad==m and late_bad<m+1 and early_good<Fraction(m+1,m)
    print("example",m,"early wrong",early_bad,"late wrong",late_bad,"early correct",early_good)
