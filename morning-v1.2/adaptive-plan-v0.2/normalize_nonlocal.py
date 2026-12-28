"""Numerically certified nonlocal physics modes; total peak unknown => cost screen only."""
from pathlib import Path
from decimal import Decimal as D
import argparse,csv
from evaluate import REQUIRED

def normalize(paths):
    for path in paths:
        with open(path,newline='') as f:
            for r in csv.DictReader(f):
                q=int(r['queries']);role='test' if q==4 else 'train'
                tol=r['tol'];v=4
                assert q in (1,4,16) and int(r['actual_unresolved'])==int(r['patch_unresolved'])==0
                for k in ('direct_max_bound','actual_max_bound','patch_max_bound'):
                    assert D(r[k])<=D(tol), (k,r[k],tol)
                w=f'nonlocal-{r["mode"]}-tol{tol}-q{q}'
                base=dict(workload_id=w,split_group=w,split=role,family=f'{r["mode"]}-tol{tol}',
                    harness='nonlocal-physics-f64-certified',model_key='fixed-512-pade-ring-series',repeat=f'{Path(path).stem}-{r["rep"]}',
                    n='512',edges=str(512*511//2),horizon='64',sources='8',receivers='4',variants=str(v),
                    events_per_query='9',planned_queries=str(q*v),actual_queries=str(q*v),
                    observations=str(q*v*4*64),epsilon=tol,logical_peak_budget='0',
                    certified='1',error_bound=tol,delta_nnz='',logical_peak_bound='',actual_error='')
                modecols=[
                    ('direct','direct_total_ms','direct_query_ms','','0',str(q*v),'0','0'),
                    ('A-bank','actual_total_ms','actual_query_ms',r['actual_B'],str(4*v),'0','0','0'),
                    ('ECWS','patch_total_ms','patch_query_ms',r['base_patch_B'],'1','0',r['fall_solves'],r['fall_values'])]
                for mode,total,query,held,prep_solves,query_solves,fall,fall_vals in modecols:
                    # Excludes uncertified plain from candidate set because requested
                    # output is numerically certified. Max discrepancy is not true error.
                    total=D(r[total]);query=D(r[query])
                    yield dict(base,mode=mode,prep_us=str((total-query)*1000),query_us=str(query*1000),
                         retained_logical_bytes=held,prep_unit_solves=prep_solves,direct_query_solves=query_solves,
                         fallback_solves=fall,fallback_observations=fall_vals)
def main():
    p=argparse.ArgumentParser();p.add_argument('output');p.add_argument('raw',nargs='+')
    a=p.parse_args()
    with open(a.output,'w',newline='') as f:
        w=csv.DictWriter(f,fieldnames=REQUIRED);w.writeheader();w.writerows(normalize(a.raw))
if __name__=='__main__':main()
