"""Leave-one-base-size-group-out exact dyadic policy evaluation.
Only cold modes; warm banks have a different already-held resource contract.
"""
import argparse,csv,json
from pathlib import Path
from decimal import Decimal as D
from collections import Counter,defaultdict
from evaluate import read_rows,evaluate

CAPS=(16*1024,128*1024,1024**2,16*1024**2)
COLD={'Direct':'direct','SupportDirect':'support','ExactCache':'A-bank',
      'BRR':'BRR','DCWS':'DCWS','DCWS_BRR':'DCWS_BRR','CCR':'CCR'}
EXACT={'Direct','SupportDirect','ExactCache'}

def read(paths):
    rr=[]
    for path in paths:
        with open(path,newline='') as f:
            for r in csv.DictReader(f):
                if r['mode'] not in COLD:continue
                if r['certified']!='true':raise ValueError('raw verification failure; do not silently discard: '+repr(r))
                rr.append((Path(path).name,r))
    # Validate complete workload-mode-repeat panel. No cherry-picking.
    by=defaultdict(set)
    for file,r in rr:by[(file,r['workload_id'])].add((r['mode'],r['repeat']))
    assert len({tuple(sorted(v)) for v in by.values()})==1
    assert all({m for m,_ in v}==set(COLD) for v in by.values())
    return rr

def normalize(raw,holdout,cap):
    for file,r in raw:
        n=int(r['n']);delta=int(r['diff_nnz']);q=int(r['queries']);mode=r['mode']
        # The complete benchmark uses integer certified dyadic arithmetic.
        # Approx methods use their declared budget, guaranteed by fallback;
        # observed max_returned_bound is an outcome, never a prediction input.
        err='0' if mode in EXACT else r['budget']
        if D(r['max_actual_error'])>D(err):raise ValueError('observed error violates declared candidate')
        # B shares a base ring in each size group. Group by size, stricter
        # than raw lineage names for ring64 variants with same reference.
        group=f'base-size-{n}'
        yield dict(workload_id=r['workload_id'],split_group=group,
            split='test' if n==holdout else 'train',family=r['family'],
            harness='dcws-exact-i128-cold',model_key=r['lineage'],
            mode=COLD[mode],n=str(n),edges=str(n+delta), # conservative feature bound, not actual count
            horizon=r['h'],sources=r['sources'],receivers=r['receivers'],variants='1',
            events_per_query=r['events_per_query'],planned_queries=str(q),actual_queries=str(q),
            observations=r['observations'],epsilon=r['budget'],logical_peak_budget=str(cap),
            certified='1',error_bound=err,delta_nnz=str(delta),repeat=f'{file}:{r["repeat"]}',
            prep_us=r['prep_us'],query_us=r['query_us'],logical_peak_bound=r['logical_peak_estimate_B'],
            fallback_solves=r['fallback_solves'],fallback_observations=r['fallback_observations'],
            actual_error=r['max_actual_error'],prep_unit_solves=r['prep_unit_solves'],
            direct_query_solves=str(int(r['direct_solves'])-int(r['fallback_solves'])),
            retained_logical_bytes=r['retained_logical_B'])

def main():
    p=argparse.ArgumentParser();p.add_argument('raw',nargs='+');p.add_argument('--output',required=True)
    a=p.parse_args();raw=read(a.raw)
    groups=sorted({int(r['n']) for _,r in raw})
    out={}
    for cap in CAPS:
        folds={}
        for group in groups:
            cs=read_rows(list(normalize(raw,group,cap)))
            folds[group]=evaluate(cs,pool_families=True)
        out[cap]=folds
    with open(a.output,'w') as f:json.dump(dict(raw_paths=a.raw,raw_cold_rows=len(raw),groups=groups,results=out),f,indent=2)
    for cap,folds in out.items():
        rs=[r for fold in folds.values() for r in fold['results']]
        viable=[r for r in rs if not r['unavailable_certified_candidate']]
        chosen=[r for r in viable if r['heuristic']]
        ratios=[D(r['heuristic']['regret_ratio']) for r in chosen]
        import statistics
        print(cap,'viable',len(viable),'chosen',len(chosen),'best',sum(x==1 for x in ratios),
              'median regret',statistics.median(ratios) if ratios else None,
              'worst',max(ratios) if ratios else None,'chosen modes',Counter(r['heuristic']['mode'] for r in chosen))
        for r in rs:
            if r['heuristic']:
                print(r['workload'],r['heuristic']['mode'],r['oracle_best_declared_feasible']['mode'],r['heuristic']['regret_ratio'])
            else: print(r['workload'],'REJECT/UNPRICED',r['eligible_modes'])
if __name__=='__main__':main()
