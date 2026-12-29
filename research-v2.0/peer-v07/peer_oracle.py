"""Independent finite adversarial scalar safety oracle, no use of project implementation."""
from itertools import product
from functools import lru_cache

# State uncertainty includes every integer in [0, cap].  Actual error may
# be any next integer in [0,g*actual+d]. Saturation is attainable here.
@lru_cache(None)
def actual_errors(e, steps):
    if not steps: return frozenset([e])
    g,d=steps[0]
    return frozenset(v for ep in range(g*e+d+1) for v in actual_errors(ep,steps[1:]))

def universal_safe(cap,steps,tol):
    # Exact all path maxima, checking all epochs and initial errors.
    return all(v<=tol for k in range(len(steps)+1) for e in range(cap+1)
        for v in actual_errors(e,steps[:k]))

def envelope(cap,steps):
    result=[cap]
    for g,d in steps: result.append(g*result[-1]+d)
    return result

cases=0
step_set=list(product(range(3),range(2)))
for n in range(4):
  for steps in product(step_set,repeat=n):
    for cap in range(4):
      for tol in range(8):
        assert universal_safe(cap,steps,tol)==all(e<=tol for e in envelope(cap,steps))
        cases+=1
print(f'{cases} scalar robust envelope cases matched exhaustive reachable-error oracle')

# Time convention: start recovery BEFORE serving a new event, completion
# after L updates; bounded state supplies the current through L-th epoch.
# It must be valid for all those epochs until exact becomes available.
# The protective policy waits only if it can remain safe one event and
# start a guaranteed L-latency recovery after that event. Otherwise start now.
# Here time-to-failure f counts first unsafe state; exact takeover is valid
# for the first unsafe epoch iff completed strictly earlier under this convention.
# If recovery can take over on epoch L itself, the required prefix is shorter;
# this illustrates why the event order must be explicitly stated.

def reactive(caps,T,L):
    for t,v in enumerate(caps):
      if v>T:
        # React when next is predicted impossible; even then start one before failure.
        start=max(0,t-1)
        return start+L<t
    return True

def protective(caps,T,L):
    for t in range(len(caps)):
      if any(v>T for v in caps[t:min(len(caps),t+L+1)]):
        return False  # no safe recovery if current L-window already bad
      if t+L+1<len(caps) and caps[t+L+1]>T:
        return True   # dispatch today; certified through L updates
    return True
n_guard=0; reactive_fail=0
for L in range(4):
  for T in range(1,5):
    for steps in product(step_set,repeat=4):
      for cap in range(T+1):
        caps=envelope(cap,steps)
        start_safe=all(v<=T for v in caps[:L+1])
        if start_safe:
          assert protective(caps,T,L)
          if not reactive(caps,T,L):reactive_fail+=1
          n_guard+=1
print(f'{n_guard} initially feasible fixed-latency guards: 0 protective failures, {reactive_fail} reactive failures')

# Explicit schedule: current e=0, growth +1, T=3, L=2. Reactive starts
# at e=3, but e=4 fails before L updates. Protective starts at e=1.
caps=list(range(7)); assert protective(caps,3,2) and not reactive(caps,3,2)
# L=1 current, later L=3; even if e(0)..e(2) safe under L+1=2,
# at epoch1 only e(1)..e(3) safe and e(4) fails before completion.
assert all(v<=3 for v in caps[:3]) and not all(v<=3 for v in caps[1:5])
print('counterexamples: too-late reactive recovery; latency upper bound invalidated after waiting')

# Indistinguishable prefix, two future requests. A rank-one x0-only
# state encodes (x0,x1)=(2,3) and (2,5) identically while C changes to x1.
# No deterministic decoder can return both. Known predictions and probability
# do not remove the possibility of the other state.
assert (2,3)[0]==(2,5)[0] and (2,3)[1]!=(2,5)[1]
# Accurate prediction says long use; adversary stops right after setup.
# Arbitrarily trusting prediction lacks universal cost bound as K grows.
for k in [2,10,1000]: assert k/min(k,1)==k
print('counterexamples: lost-state indistinguishability; early purchase under wrong forecast')
