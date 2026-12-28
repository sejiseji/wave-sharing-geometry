"""Prospective policy evaluation on declared candidates and held-out workload times.
No third-party dependencies. CSV contract in SCHEMA.md.
"""
import argparse,csv,json,math,statistics
from collections import defaultdict
from dataclasses import dataclass
from decimal import Decimal

MODES_DIRECT = ('direct','support')
MODES_CACHE = ('A-bank','CQWS')
UNITS = ('prep_us','query_us','logical_peak_bound','fallback_solves',
         'fallback_observations','actual_error','prep_unit_solves','direct_query_solves','retained_logical_bytes')
META = ('workload_id','split_group','split','family','harness','model_key','mode',
        'n','edges','horizon','sources','receivers','variants','events_per_query','planned_queries','actual_queries',
        'observations','epsilon','logical_peak_budget','certified','error_bound','delta_nnz')
NUMERIC_FEATURES=('n','edges','horizon','sources','receivers','variants','events_per_query','planned_queries')
REQUIRED = META + ('repeat',) + UNITS

def med(xs):return statistics.median(xs)
def number(s):
    d=Decimal(s)
    if not d.is_finite() or d<0: raise ValueError('invalid nonnegative number: '+s)
    return d

def integer(s):
    d=number(s)
    if d!=int(d):raise ValueError('invalid integer: '+s)
    return int(d)

def opt(s,fn=number):return None if s=='' else fn(s)
def optmed(xs):return None if any(x is None for x in xs) else med(xs)

@dataclass
class Case:
    m:dict
    repeats:list
    def feasible(self):
        m=self.m
        return (m['certified'] and m['error_bound'] is not None
                and m['error_bound']<=m['epsilon'] and
                m['logical_peak_bound'] is not None and
                m['logical_peak_bound']<=m['logical_peak_budget'])
    @property
    def total(self):
        # paired per-repeat summation; do not add unpaired phase medians
        return med([x['prep_us']+x['query_us'] for x in self.repeats])
    @property
    def prep(self):return med([x['prep_us'] for x in self.repeats])
    @property
    def per_query(self):return med([x['query_us'] for x in self.repeats])/self.m['actual_queries']
    @property
    def error_violation(self):
        return any(x['actual_error'] is not None and
                   x['actual_error']>self.m['epsilon'] for x in self.repeats)
    @property
    def error_contract_violation(self):
        return self.m['error_bound'] is not None and any(
            x['actual_error'] is not None and x['actual_error']>self.m['error_bound']
            for x in self.repeats)

def read_rows(rows,allow_fixed_model=False):
    if not rows:raise ValueError('no rows')
    groups=defaultdict(list)
    roles={};workmeta={}
    for row in rows:
        if set(REQUIRED)-set(row):raise ValueError('missing schema columns')
        m={k:row[k] for k in META}
        for k in ('workload_id','split_group','family','harness','model_key','mode'):
            if not m[k]:raise ValueError('missing identity: '+k)
        for k in NUMERIC_FEATURES+('actual_queries','observations','logical_peak_budget'):
            m[k]=integer(m[k])
        for k in ('n','horizon','sources','receivers','actual_queries','planned_queries','observations'):
            if not m[k]:raise ValueError('zero workload dimension: '+k)
        m['epsilon']=number(m['epsilon']);m['error_bound']=opt(m['error_bound']);m['delta_nnz']=opt(m['delta_nnz'],integer)
        if m['certified'] not in ('0','1'):raise ValueError('invalid certification flag')
        m['certified']=m['certified']=='1'
        m['logical_peak_bound']=opt(row['logical_peak_bound'],integer)
        if m['split'] not in ('train','test'):raise ValueError('split must be train/test')
        for group in [('split_group',m['split_group'])]+([] if allow_fixed_model else [('model_key',m['model_key'])]):
            old=roles.setdefault((m['harness'],group),m['split'])
            if old!=m['split']:raise ValueError('cross-split model/group leakage: '+repr(group))
        perwork={k:v for k,v in m.items() if k not in ('mode','certified','error_bound','logical_peak_bound')}
        old=workmeta.setdefault(m['workload_id'],perwork)
        if old!=perwork:raise ValueError('inconsistent workload metadata')
        r={k:opt(row[k]) for k in UNITS if k!='logical_peak_bound'}
        if r['prep_us'] is None or r['query_us'] is None:raise ValueError('missing timing')
        for k in ('fallback_solves','fallback_observations','prep_unit_solves','direct_query_solves','retained_logical_bytes'):
            if r[k] is not None and r[k]!=int(r[k]):raise ValueError('invalid count')
        if r['fallback_observations'] is not None and r['fallback_observations']>m['observations']:
            raise ValueError('invalid fallback count')
        r['repeat']=row['repeat']
        groups[(m['workload_id'],m['mode'])].append((m,r))
    cases={}
    for key,rs in groups.items():
        m=rs[0][0]
        if any(x!=m for x,_ in rs):raise ValueError('inconsistent candidate metadata')
        rr=[r for _,r in rs]
        if len({r['repeat'] for r in rr})!=len(rr):raise ValueError('duplicate repeat')
        cases[key]=Case(m,rr)
    return cases

def distance(a,b):
    # Fixed metric, not fitted to held-out outcomes. Query count is only
    # for nearest-neighbor lookup; actual_queries enters training rates only.
    return sum(abs(math.log1p(a.m[k])-math.log1p(b.m[k])) for k in NUMERIC_FEATURES+('delta_nnz',) if a.m[k] is not None and b.m[k] is not None)

def prediction(c,training,accept,pool_families=False):
    matches=[t for t in training if t.m['harness']==c.m['harness'] and
             t.m['mode']==c.m['mode'] and accept(t)]
    if not matches:return None
    within=[t for t in matches if t.m['family']==c.m['family']]
    # Require same family; do not pool incompatible physics/harness.
    if not within and not pool_families:return None
    near=min(within or matches,key=lambda t:(distance(c,t),t.m['workload_id']))
    return near.prep+near.per_query*c.m['planned_queries']

def fmt(d):return None if d is None else str(d)

def evaluate(cases,cost_only=False,pool_families=False):
    accept=(lambda c:True) if cost_only else (lambda c:c.feasible())
    training=[c for c in cases.values() if c.m['split']=='train']
    test=[c for c in cases.values() if c.m['split']=='test']
    groups=defaultdict(list)
    for c in test:groups[c.m['workload_id']].append(c)
    results=[]
    for w,cs in sorted(groups.items()):
        good=[c for c in cs if accept(c)]
        # Measured actual_error is *not* used to select. Contract violations
        # are reported; oracle best is conditional on declared feasibility.
        pred=[(prediction(c,training,accept,pool_families),c) for c in good]
        pred=[(p,c) for p,c in pred if p is not None]
        def baseline(modes):
            return next((c for mode in modes for c in good if c.m['mode']==mode),None)
        direct=baseline(MODES_DIRECT);support=baseline(("support", "multi-support"));cache=baseline(MODES_CACHE)
        heuristic=min(pred,key=lambda p:(p[0],p[1].m['mode']))[1] if pred else direct
        best=min(good,key=lambda c:(c.total,c.m['mode'])) if good else None
        def describe(c):
            if c is None:return None
            return dict(mode=c.m['mode'],total_us=fmt(c.total),prep_us=fmt(c.prep),
                query_us_per_actual=fmt(c.per_query),
                fallback_solves=fmt(optmed([r['fallback_solves'] for r in c.repeats])),
                fallback_observations=fmt(optmed([r['fallback_observations'] for r in c.repeats])),
                logical_peak_bound=fmt(c.m['logical_peak_bound']),
                prep_unit_solves=fmt(optmed([r['prep_unit_solves'] for r in c.repeats])),
                direct_query_solves=fmt(optmed([r['direct_query_solves'] for r in c.repeats])),
                retained_logical_bytes=fmt(optmed([r['retained_logical_bytes'] for r in c.repeats])),
                actual_error_checked=all(r['actual_error'] is not None for r in c.repeats),
                error_violation=c.error_violation,
                error_contract_violation=c.error_contract_violation,
                regret_us=fmt(c.total-best.total),
                regret_ratio=fmt(c.total/best.total if best.total else None))
        results.append(dict(workload=w,heldout_model_key=cs[0].m['model_key'],
              planned_queries=cs[0].m['planned_queries'],actual_queries=cs[0].m['actual_queries'],
              eligible_modes=sorted(c.m['mode'] for c in good),
              forecast_mode_scores_us={c.m['mode']:fmt(p) for p,c in pred},
              unpriced_modes=sorted(c.m['mode'] for c in good if all(c is not p[1] for p in pred)),
              direct=describe(direct),support=describe(support),A_cache=describe(cache),heuristic=describe(heuristic),
              **{("oracle_best_measured_cost_only" if cost_only else "oracle_best_declared_feasible"):describe(best)},
              observed_contract_violations=[c.m['mode'] for c in good if c.error_contract_violation],
              unavailable_certified_candidate=not any(c.feasible() for c in cs)))
    return dict(cost_only=cost_only,pool_families=pool_families,train_workloads=len({c.m['workload_id'] for c in training}),
          test_workloads=len(groups),train_candidates=len(training),test_candidates=len(test),
          results=results)

def main():
    p=argparse.ArgumentParser()
    p.add_argument('csv_path')
    p.add_argument('--allow-fixed-model',action='store_true')
    p.add_argument('--cost-only',action='store_true')
    p.add_argument('--pool-families',action='store_true')
    a=p.parse_args()
    with open(a.csv_path,newline='') as f:cases=read_rows(list(csv.DictReader(f)),a.allow_fixed_model)
    out=evaluate(cases,a.cost_only,a.pool_families);out["allow_fixed_model"]=a.allow_fixed_model
    print(json.dumps(out,indent=2))
if __name__=='__main__':main()
