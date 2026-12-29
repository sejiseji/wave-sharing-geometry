import json,random
from planner import *

def main():
    x0=(7,11); c=Costs(query_d=40)
    start=State((),'D',x0)
    # Unknown choices revealed only after earlier retention choices.
    leafq=Node('q2','Q',0)
    leafd=Node('d2','D',3)
    mid=Node('q1','Q',0,(((1,2),leafq),((-1,3),leafd)))
    root=Node('q0','Q',0,(((2,4),mid),))
    def evaluate(n,s,cc=c):
        a=solve(n,s,cc,x0); b,count=brute(n,s,cc,x0)
        assert a==b
        return {'optimal':a,'policies':count,'greedy':greedy(n,s,cc,x0),
                'checked_observations':independent_check(n,s,cc,x0,a)}
    ans={'retention':evaluate(root,start)}
    # No future requirement: same initial observation, cheaper discard.
    onlyq=Node('q0','Q',0,(((2,4),Node('q1','Q',0,(((1,2),leafq),))),))
    ans['only_q']=evaluate(onlyq,start)
    assert ans['retention']['optimal'][1]=='Q/capture' and ans['retention']['greedy'] is None
    # Tight deadline rejects restore despite exact Q coordinate and contiguous actual history.
    tight=Node('q0','Q',0,(((2,4),Node('q1','Q',0,(((-1,3),Node('d2','D',1)),))),))
    ans['tight']=evaluate(tight,start)
    s=State(((2,4),),'Q',(9,),CP((),x0),((2,4),))
    impossible=Node('d1','D',1)
    ans['no_path_latency']=evaluate(impossible,s)
    assert ans['no_path_latency']['optimal'] is None
    stale=State(((2,4),),'Q',(9,),CP((),x0),())
    ans['no_path_stale']=evaluate(Node('d1','D',100),stale)
    assert ans['no_path_stale']['optimal'] is None
    absent=State(((2,4),),'Q',(9,))
    ans['no_path_absent']=evaluate(Node('d1','D',100),absent)
    assert ans['no_path_absent']['optimal'] is None
    # Prefix identity and values cannot be forged.
    assert not valid(State(((2,4),),'Q',(9,),CP(((1,4),),(8,15)),()),x0)
    assert not valid(State(((2,4),),'Q',(9,),CP((),(7,99)),((2,4),)),x0)
    assert not valid(State(((2,4),),'Q',(9,),CP((),x0),((1,4),)),x0)
    assert ans['retention']['optimal'][0]==91
    assert ans['tight']['optimal'][0]==142
    assert ans['only_q']['optimal'][0]==15
    # Zero restoration latency must not erase charged replay work.
    zero=Costs(restore_base=0,restore_per_step=0,replay_step=7)
    recovered=evaluate(Node('d1','D',0),s,zero)
    assert recovered['optimal'][0]==31  # query 10 + switch 1 + prep 6 + old Q release 1 + replay 7 + final release 6
    ans['zero_latency']=recovered
    rng=random.Random(707)
    counts=dict(cases=0,policies=0,feasible=0,no_path=0,greedy_stall=0,greedy_suboptimal=0,checked_observations=0)
    def make(depth,name):
        children=tuple(((rng.randrange(-2,3),rng.randrange(-2,3)),make(depth-1,name+str(i))) for i in range(rng.randrange(1,3))) if depth else ()
        return Node(name,rng.choice(('D','Q','Q')),rng.randrange(0,5),children)
    for i in range(100):
        n=make(rng.randrange(0,3),'n')
        ss=rng.choice([start,State((),'Q',x0[:1]),State((),'Q',x0[:1],CP((),x0))])
        cc=Costs(**{k:rng.randrange(0,6) for k in vars(c)})
        d=evaluate(n,ss,cc)
        counts['cases']+=1; counts['policies']+=d['policies']; counts['checked_observations']+=d['checked_observations']
        if d['optimal'] is None: counts['no_path']+=1
        else:
            counts['feasible']+=1
            if d['greedy'] is None: counts['greedy_stall']+=1
            elif d['greedy'][0]>d['optimal'][0]: counts['greedy_suboptimal']+=1
    ans['random']=counts
    print(json.dumps(ans,indent=2,sort_keys=True))
if __name__=='__main__': main()
