#!/usr/bin/env python3
"""Independent exact integer enumeration for the ACWS-021 restricted model.

No calls into Lean or Rust. Explicit offline enumeration of every possible
first-purchase event, plus direct-only. Offers revealed one event at a time.
"""
from fractions import Fraction
from itertools import product

def offline(fees, offers):
    k = sum(fees)
    limit = len(offers)
    choices = [sum(d for d, _, _ in offers)]  # never purchase
    for at in range(limit):
        choices.append(k + sum(d for d, _, _ in offers[:at])
                       + sum(s+reserve for _, s, reserve in offers[at:]))
    return min(choices)

def run(fees, offers):
    k = sum(fees)
    rented, bought, charges = 0, False, []
    buy_at = None
    for at, (d, shared, reserve) in enumerate(offers):
        s = shared + reserve
        assert d >= s  # model assumption: negative saving unsupported
        difference = d - s
        if bought:
            charges.append(s)
        elif rented + difference >= k:
            buy_at = at
            bought = True
            charges.append(sum(fees)+shared+reserve)
            assert rented < k or (k == 0 and rented == 0)
        else:
            rented += difference
            charges.append(d)
            assert rented < k
    return sum(charges), buy_at

count = 0
max_ratio = Fraction(1,1)
tight_case = None
# Enumerate (shared variable, ongoing reservation, nonnegative delta)
# use 8 choices * len up to 5; include zero savings, zero shared, ties.
events = [(s+r+d,s,r) for s,r,d in product(range(2),range(2),range(2))]
for length in range(6):
    for offers in product(events, repeat=length):
        for k in range(10):
            fees = (k//3, k//3, k-2*(k//3))
            a, at = run(fees, offers)
            o = offline(fees, offers)
            assert o <= a <= 2*o, (fees,offers,a,o)
            if not o:
                assert not a
            else:
                ratio=Fraction(a,o)
                if ratio>max_ratio:
                    max_ratio=ratio;tight_case=(fees, offers, a, o)
            if at is None:
                assert not offers or sum(d-s-r for d,s,r in offers)<k
            else:
                assert sum(d-s-r for d,s,r in offers[:at])<k or k==0 and at==0
                assert sum(d-s-r for d,s,r in offers[:at+1])>=k
            count+=1
print(f"variable offers: {count} exact integer cases with explicit offline enumeration; max ratio = {max_ratio}")
print(f"highest enumerated ratio case (fees, offers, actual, opt): {tight_case}")

constant = 0
for n,k,s,d in product(range(21),range(21),range(6),range(6)):
    fees=(k,0,0);offers=((s+d,s,0),)*n
    a, at = run(fees, offers)
    o = offline(fees, offers)
    assert o == min(n*(s+d),k+n*s)
    assert o <= a <= 2*o
    # independently validate discrete rounding of first purchased event
    assert at == (0 if k==0 and n else (k-1)//d if d and k and (k-1)//d<n else None)
    constant+=1
print(f"constant offers: {constant} exact integer threshold/break-even cases")

# Counterexamples document why widening the theorem's scope is unsound.
assert 4+2*2 < 2*10 < 4+50+2*2
assert 1+100 > 2*(1+0)  # after buying, later negative saving destroys guarantee
assert 1+100 > 2*1      # additional mandatory return fee was not fixed/known
print("outside-scope counterexamples: omitted exit fee; later negative saving; unannounced exit charge")
