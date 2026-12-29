from fractions import Fraction as Q
import pathlib,json,collections
p=pathlib.Path(__file__).parent
truth=json.loads((p/'truth.json').read_text()); done=[];refs=[];count=0;nonexact=0;exact=0;observed=collections.Counter();denominators=set()
for line in (p/'rust-observations.log').read_text().splitlines():
 if line.startswith('OBS,'):
  _,name,t,kind,i,v,e,ex=line.split(',');v=Q(v);e=Q(e);x=Q(truth[name][t][kind][int(i)]);assert e>=0 and abs(v-x)<=e,(name,t,kind,i,v,e,x)
  if ex=='1':assert v==x and e==0;exact+=1
  if v!=x:nonexact+=1
  count+=1;observed[name]+=1;denominators.add(x.denominator)
 elif line.startswith('REF,'):
  _,n,stage,err=line.split(',',3);refs.append((n,stage,err))
 elif line.startswith('DONE,'):done.append(line.split(',',1)[1])
assert len(done)+len(refs)==len(truth)==136 and set(done).isdisjoint({x[0] for x in refs})
assert len(set(done))==len(done) and len({x[0] for x in refs})==len(refs)
assert all(n.startswith('ordinary-') for n in done if n not in ['near-den-boundary-cancel','near-num-boundary-cancel'])
assert len([n for n in done if n.startswith('ordinary-')])==128
assert all(observed[n]>0 for n in truth)
print(f'Python Fraction arbitrary-precision oracle: {count} scalar interval checks, {exact} exact-route values, {nonexact} genuinely nonexact, {len(denominators)} distinct truth denominators')
print(f'{len(done)} complete sessions; {len(refs)} atomic arithmetic-limit refusals; ordinary 128/128 complete')
for n,s,e in refs:print(f'  refusal {n}, {s}: {e}')
