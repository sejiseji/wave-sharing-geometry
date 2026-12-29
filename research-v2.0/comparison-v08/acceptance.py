import csv,collections,statistics as st,math
groups=collections.defaultdict(list)
for i in (1,2):
 for r in csv.DictReader(open(f'results/run{i}.csv')):groups[r['case'],r['variant']].append(r)
keys=['wall_us','bank_us','start_us','enter_us','return_us','advance_us','reveal_us']
def pct(vals,p):
 vals=sorted(vals);return vals[max(0,math.ceil(p*len(vals))-1)]
with open('results/latency.csv','w') as f:
 w=csv.writer(f);w.writerow(['case','variant','accepted','refused','refusal_reason',*[f'{k}_{p}' for k in keys for p in ('p50','p95_nearest_rank','max')]])
 for (c,v),g in groups.items():
  a=[r for r in g if r['status']=='ok'];s=[]
  for k in keys:
   xs=[float(r[k]) for r in a]
   s.extend([round(st.median(xs),5),pct(xs,.95),max(xs)] if xs else ['','',''])
  w.writerow([c,v,len(a),len(g)-len(a),';'.join(sorted({r['error'] for r in g if r['status']!='ok'})),*s])
