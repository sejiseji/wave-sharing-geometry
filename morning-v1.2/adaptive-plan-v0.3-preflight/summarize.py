import csv,collections,statistics as st,json
rows=[r for f in ['run1.csv','run2.csv'] for r in csv.DictReader(open(f))]
g=collections.defaultdict(list)
for r in rows:g[(r['layout'],int(r['seed']),int(r['queries']))].append(r)
modes=['direct','support','A-bank','preflight-cold','preflight-ready']
cases=[]
for (l,s,q),rr in sorted(g.items()):
    assert len(rr)==len(modes)*10
    zero=int(rr[0]['zero_queries']);nz=int(rr[0]['nonzero_observations']);obs=int(rr[0]['observations'])
    assert all(int(r['zero_queries'])==zero and int(r['nonzero_observations'])==nz and int(r['observations'])==obs for r in rr)
    d={}
    for m in modes:
        ms=[r for r in rr if r['mode']==m]; assert len(ms)==10
        d[m]={k:st.median(float(r[k]) for r in ms) for k in ('prep_us','query_us','total_us','solves','extra_requested_array_bytes')}
        if m.startswith("preflight"):assert d[m]['solves']==q-zero
    cases.append(dict(layout=l,seed=s,queries=q,zero_queries=zero,nonzero_observations=nz,observations=obs,modes=d))
summary=[]
for l in sorted({c['layout'] for c in cases}):
 for q in (1,16):
    cc=[c for c in cases if c['layout']==l and c['queries']==q]
    row=dict(layout=l,queries=q,zero_queries=[c['zero_queries'] for c in cc],
      nonzero_observations=[c['nonzero_observations'] for c in cc])
    for m in modes:row[m]={k:st.median(c['modes'][m][k] for c in cc) for k in ('prep_us','query_us','total_us','solves','extra_requested_array_bytes')}
    summary.append(row)
    print(l,q,row['zero_queries'],row['nonzero_observations'],
          ' / '.join(f"{m}:{row[m]['total_us']:.3f}" for m in modes))
out=dict(cases=len(cases),timing_rows=len(rows),observations=sum(c['observations'] for c in cases),
         proved_zero_queries=sum(c['zero_queries'] for c in cases),
         per_layout=summary,per_case=cases)
json.dump(out,open("summary.json","w"),indent=2)
print("cases",out['cases'],"timing_rows",out['timing_rows'],"observations",out['observations'],"zero_queries",out['proved_zero_queries'])
