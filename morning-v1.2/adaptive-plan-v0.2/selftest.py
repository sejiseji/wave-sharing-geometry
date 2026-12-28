"""Synthetic data tests; no measured claims."""
from evaluate import read_rows,evaluate
from copy import deepcopy

def row(w,split,mode,prep,query,cert=1,err=.01,peak=50,plan=2,actual=2):
    return dict(workload_id=w,split_group=w,split=split,family='toy',harness='exact',model_key=w,mode=mode,
         n='8',edges='8',horizon='10',sources='2',receivers='4',variants='1',events_per_query='1',planned_queries=str(plan),
         actual_queries=str(actual),observations='80',epsilon='.02',logical_peak_budget='100',
         certified=str(cert),error_bound=str(err),logical_peak_bound=str(peak),repeat='0',
         prep_us=str(prep),query_us=str(query),fallback_solves='1',fallback_observations='2',
         delta_nnz='',actual_error='.001',prep_unit_solves='0',direct_query_solves='',retained_logical_bytes='')
def main():
    rows=[row('T','train','direct',0,20,err=0),row('T','train','A-bank',30,4,err=0),
          row('T','train','ECWS',5,10),row('Q','test','direct',0,100,err=0,plan=10,actual=2),
          row('Q','test','A-bank',60,20,err=0,plan=10,actual=2),
          row('Q','test','ECWS',40,100,plan=10,actual=2),
          row('Q','test','unknown-unsigned',0,1,cert=0,plan=10,actual=2),
          row('Q','test','too-large',0,1,peak=101,plan=10,actual=2),
          row('Q','test','too-inaccurate',0,1,err=.03,plan=10,actual=2),
          row('R','test','direct',0,10,cert=0)]
    d=evaluate(read_rows(rows))['results']
    q=d[0]; assert q['heuristic']['mode']=='A-bank'
    assert q['oracle_best_declared_feasible']['mode']=='A-bank'
    assert q['eligible_modes']==['A-bank','ECWS','direct']
    assert d[1]['unavailable_certified_candidate'] and d[1]['heuristic'] is None
    # Actual held-out durations and error observations do not affect prediction.
    changed=deepcopy(rows)
    changed[4]['query_us']='9999';changed[4]['actual_error']='9'
    new=evaluate(read_rows(changed))['results'][0]
    assert new['heuristic']['mode']==q['heuristic']['mode']
    assert new['forecast_mode_scores_us']==q['forecast_mode_scores_us']
    assert new['heuristic']['error_violation'] and new['heuristic']['error_contract_violation']
    assert new['oracle_best_declared_feasible']['mode']=='direct'
    # Actual held-out query counts cannot enter prospective prediction.
    changed=deepcopy(rows)
    for r in changed:
        if r['workload_id']=='Q': r['actual_queries']='99'
    new=evaluate(read_rows(changed))['results'][0]
    assert new['forecast_mode_scores_us']==q['forecast_mode_scores_us']
    # Model-key holdout is strict by default, fixed-model exception explicit.
    changed=deepcopy(rows)
    for r in changed:
        if r['workload_id']=='Q':r['model_key']='T'
    try:read_rows(changed)
    except ValueError:pass
    else:assert False
    assert read_rows(changed,True)
    # Repeated samples are paired and duplicates refused.
    rr=deepcopy(rows[0]);rr['repeat']='1';rr['prep_us']='2'
    read_rows(rows+[rr])
    try:read_rows(rows+[rows[0]])
    except ValueError:pass
    else:assert False
    # Missing resource certificate does not get rounded to zero.
    changed=deepcopy(rows);changed[4]['logical_peak_bound']=''
    assert 'A-bank' not in evaluate(read_rows(changed))['results'][0]['eligible_modes']
    # Cost-only screen is explicitly not certified, even when faster.
    co=evaluate(read_rows(rows),True)['results'][0]
    assert 'oracle_best_declared_feasible' not in co
    assert co['oracle_best_measured_cost_only']['mode'] in ('too-large','too-inaccurate','unknown-unsigned')
    print('PASS: prospective feature isolation, eligibility, reject, duplicate, model holdout, cost-only')
if __name__=='__main__':main()
