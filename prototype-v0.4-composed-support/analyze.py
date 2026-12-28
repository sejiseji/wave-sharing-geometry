"""Offline selection: choose using run 1, score on independent run 2.
No claim of online auto-calibration; memory is logical bytes only."""
import csv, statistics as st, math
from collections import defaultdict
from pathlib import Path
def load(p):
    d=defaultdict(list)
    for row in csv.DictReader(open(p),delimiter='\t'):
        d[(row['case'],row['strategy'])].append(row)
    return {k:{**v[0], **{f:st.median(float(r[f]) for r in v) for f in ('direct_us','precompute_us','reconstruct_us')},'max_obs_error':max(float(r['max_obs_error']) for r in v),'max_pair_error':max(float(r['max_pair_error']) for r in v)} for k,v in d.items()}
p=Path('results')
a,b=load(p/'bench-run1.tsv'),load(p/'bench-run2.tsv')
keys=list(a)
def mem(r):return int(r['payload_B'])+int(r['index_B'])
def cost(r,n):return r['precompute_us']+n*r['reconstruct_us']
def write(name,fields,rows):
    with open(p/name,'w') as f:
        w=csv.DictWriter(f,fieldnames=fields,delimiter='\t',extrasaction='ignore');w.writeheader();w.writerows(rows)
summary=[]
for k in keys:
    r=b[k];r['logical_B']=mem(r)
    q=r['direct_us']-r['reconstruct_us']
    r['break_even_queries']=math.ceil(r['precompute_us']/q) if q>0 else 'never'
    summary.append(r)
write('summary-run2.tsv',['case','strategy','mode','solves','pairs','payload_B','index_B','logical_B','direct_us','precompute_us','reconstruct_us','break_even_queries','max_obs_error','max_pair_error'],summary)
res=[]
for c in dict.fromkeys(k[0] for k in keys):
    ks=[k for k in keys if k[0]==c]
    for n in (1,5,10,50,100,500):
        for budget in (32768,131072,524288,32*1024*1024):
            eligible=[k for k in ks if mem(a[k])<=budget]
            def candidates(table):
                return {'direct':n*table[ks[0]]['direct_us'],**{k[1]:cost(table[k],n) for k in eligible}}
            pred,actual=candidates(a),candidates(b)
            chosen=min(pred,key=pred.get);best=min(actual,key=actual.get)
            res.append(dict(case=c,queries=n,budget_B=budget,chosen=chosen,holdout_best=best,holdout_total_us=round(actual[chosen],3),holdout_best_us=round(actual[best],3),regret_ratio=round(actual[chosen]/actual[best],5)))
write('selection-holdout.tsv',['case','queries','budget_B','chosen','holdout_best','holdout_total_us','holdout_best_us','regret_ratio'],res)
print('selection rows',len(res),'same best',sum(r['chosen']==r['holdout_best'] for r in res),'max regret',max(r['regret_ratio'] for r in res))
