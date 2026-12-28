"""Physical-model fixed-lineage cost-only screen, no formal f64 certificate."""
from pathlib import Path
from decimal import Decimal as D
import argparse,csv
from evaluate import REQUIRED

def normalize(paths, forecast):
    for path in paths:
        with open(path,newline='') as f:
            for r in csv.DictReader(f):
                h,q,v=(int(r[k]) for k in ('h','queries','variants'))
                role='test' if q==4 else 'train'
                assert q in (1,4,16)
                n=6144;sources=16;receivers=12
                expected=(forecast if role=='test' and forecast is not None else q)*v
                w=f'wall-h{h}-q{q}-v{v}'
                base=dict(workload_id=w,split_group=w,split=role,family='wall',
                    harness='dcws-physics-f64',model_key='fixed-96x64-wall-series',repeat=f'{Path(path).stem}-{r["rep"]}',
                    n=str(n),edges=str(96*63+95*64), # potential lattice edges (feature, not actual graph)
                    horizon=str(h),sources=str(sources),receivers=str(receivers),variants=str(v),
                    events_per_query='12',planned_queries=str(expected),actual_queries=str(q*v),
                    observations=str(q*v*receivers*h),epsilon='2e-10',logical_peak_budget='0',
                    certified='0',error_bound='',delta_nnz='',logical_peak_bound='',actual_error=r['max_error'],
                    fallback_observations='0',fallback_solves='0')
                modecols=[
                    ('direct','dense_total_ms',None,'','0',str(q*v)),
                    ('support','direct_total_ms','direct_query_ms','','0',str(q*v)),
                    ('multi-support','multi_total_ms',None,'','0',str(q*v)),
                    ('A-bank','actual_total_ms','actual_query_ms',r['actual_B'],r['actual_solves'],'0'),
                    ('DCWS','patch_total_ms','patch_query_ms',r['base_patch_B'],
                     str(int(r['base_solves'])+int(r['patch_solves'])),'0')]
                for mode,total,query,held,prep_solves,query_solves in modecols:
                    # Multi-source late reachability is included in raw total but not separated;
                    # charge it in query phase rather than fabricate phase measurements.
                    total=D(r[total]);query=D(r[query]) if query else total
                    yield dict(base,mode=mode,prep_us=str((total-query)*1000),query_us=str(query*1000),
                         retained_logical_bytes=held,prep_unit_solves=prep_solves,direct_query_solves=query_solves)
def main():
    p=argparse.ArgumentParser();p.add_argument('output');p.add_argument('raw',nargs='+');p.add_argument('--forecast',type=int)
    a=p.parse_args()
    with open(a.output,'w',newline='') as f:
        w=csv.DictWriter(f,fieldnames=REQUIRED);w.writeheader();w.writerows(normalize(a.raw,a.forecast))
if __name__=='__main__':main()
