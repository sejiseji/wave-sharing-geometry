import csv,collections,statistics as st
rows=[r for i in (1,2) for r in csv.DictReader(open(f'results/run{i}.csv'))]
a,b=rows[:len(rows)//2],rows[len(rows)//2:]
for x,y in zip(a,b):
 assert {k:v for k,v in x.items() if k!='policy_loop_us'}=={k:v for k,v in y.items() if k!='policy_loop_us'}
groups=collections.defaultdict(list)
for r in rows:groups[r['case'],r['policy']].append(r)
fields=['cost_proxy','clairvoyant_opt','violation_outputs','refused_outputs','late_recovery','entries','recoveries','max_error','guard_checks']
with open('results/summary.csv','w') as f:
 w=csv.writer(f);w.writerow(['case','policy','runs',*['mean_'+k for k in fields],'max_error_peak','complete_safe_trials','safe_cost_over_opt_median'])
 for (c,p),g in groups.items():
  safe=[x for x in g if x['violation_outputs']==x['refused_outputs']=='0']
  w.writerow([c,p,len(g),*[st.mean(int(r[k]) for r in g) for k in fields],max(int(x['max_error']) for x in g),len(safe),st.median(int(r['cost_proxy'])/int(r['clairvoyant_opt']) for r in safe) if safe else ''])
print('Deterministic traces verified between two processes',len(a),'sessions each')
