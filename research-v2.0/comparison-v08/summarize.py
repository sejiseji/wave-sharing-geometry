import csv,collections,statistics as st
rows=[r for i in (1,2) for r in csv.DictReader(open(f'results/run{i}.csv'))]
groups=collections.defaultdict(list)
for r in rows:groups[r['case'],r['variant']].append(r)
fields=['wall_us','bank_us','start_us','enter_us','return_us','advance_us','reveal_us','peak_logical_slots','min_rank','peak_rank','checkpoint_slots','input_slots','union_entries','union_rows_max']
with open('results/summary.csv','w') as f:
 w=csv.writer(f);w.writerow(['case','variant','accepted','refused','scalar_exact_comparisons',*['median_'+k for k in fields],'native_direct_ratio','return_route','error'])
 for (c,v),g in groups.items():
  a=[r for r in g if r['status']=='ok'];med=[round(st.median(float(r[k]) for r in a),5) if a else '' for k in fields];base=st.median(float(r['wall_us']) for r in groups[c,'native_direct'])
  w.writerow([c,v,len(a),len(g)-len(a),sum(int(r['compared']) for r in a),*med,round(med[0]/base,5) if a else '',a[0]['return_route'] if a else '',g[0]['error']])
print('Total',len(rows),'accepted',sum(r['status']=='ok' for r in rows),'exact scalar comparisons',sum(int(r['compared']) for r in rows))
