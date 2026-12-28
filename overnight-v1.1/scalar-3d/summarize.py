import csv,statistics,collections
from pathlib import Path
root=Path(__file__).resolve().parent
paths=[root/'results/run1.csv',root/'results/run2.csv']
a,b=[list(csv.DictReader(p.open())) for p in paths]
skip={'prepare_ms','query_ms','total_ms'}
assert len(a)==len(b)==168
assert all(x[k]==y[k] for x,y in zip(a,b) for k in a[0] if k not in skip)
print('PASS 168 rows x 2; non-time columns identical; maximum abs error',max(float(x['max_abs_error']) for x in a+b))
g=collections.defaultdict(list)
for v in a+b:g[tuple(v[k] for k in ('fixture','full_field','queries','requested','chosen'))].append(v)
fields=['fixture','full_field','queries','requested','chosen','solves','representative_pairs','logical_bytes','retained_bytes','query_arrays_upper_bound','build_workspace_upper_bound','prepare_median_ms','query_median_ms','total_median_ms','total_min_ms','total_max_ms']
with (root/'results/summary.csv').open('w',newline='') as fp:
 w=csv.writer(fp);w.writerow(fields)
 for k,v in g.items():
  assert len(v)==6
  totals=[float(x['total_ms']) for x in v]
  w.writerow([*k,*[v[0][j] for j in fields[5:11]],*[f'{statistics.median(float(x[j]) for x in v):.9f}' for j in ('prepare_ms','query_ms','total_ms')],f'{min(totals):.9f}',f'{max(totals):.9f}'])
