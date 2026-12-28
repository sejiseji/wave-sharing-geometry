import json,statistics as st
from decimal import Decimal as D
a=json.load(open('exact-final.json'));out={}
for cap,folds in a['results'].items():
    rs=[r for fold in folds.values() for r in fold['results']]
    o=dict(feasible=sum(not r['unavailable_certified_candidate'] for r in rs),
        infeasible=sum(r['unavailable_certified_candidate'] for r in rs),
        oracle_matches=sum(r['heuristic'] is not None and D(r['heuristic']['regret_ratio'])==1 for r in rs),
        observed_contract_violations=sum(bool(r['observed_contract_violations']) for r in rs))
    for name in ('heuristic','direct','support','A_cache'):
        subset=[r for r in rs if r[name] is not None]
        ratios=[D(r[name]['regret_ratio']) for r in subset]
        if not ratios:
            o[name]=dict(n=0);continue
        p=dict(n=len(subset),mean_ratio=float(st.mean(ratios)),median_ratio=float(st.median(ratios)),
            worst_ratio=float(max(ratios)),aggregate_time_ratio=float(sum(D(r[name]['total_us']) for r in subset)/
            sum(D(r['oracle_best_declared_feasible']['total_us']) for r in subset)))
        if name!='heuristic':
            ss=[r for r in subset if r['heuristic']]
            p['h_wins_ties_losses']=[sum(D(r['heuristic']['total_us'])<D(r[name]['total_us']) for r in ss),
                sum(D(r['heuristic']['total_us'])==D(r[name]['total_us']) for r in ss),
                sum(D(r['heuristic']['total_us'])>D(r[name]['total_us']) for r in ss)]
            p['h_over_baseline_total']=float(sum(D(r['heuristic']['total_us']) for r in ss)/sum(D(r[name]['total_us']) for r in ss))
        o[name]=p
    out[cap]=o
print(json.dumps(out,indent=2))
