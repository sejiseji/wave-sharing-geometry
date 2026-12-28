import csv
from pathlib import Path
from collections import defaultdict
from statistics import median
d=defaultdict(list)
p=Path(__file__).resolve().parent/"results"
for f in ["run1.csv","run2.csv"]:
    for r in csv.DictReader(line for line in (p/f).open() if not line.startswith("#")):
        d[r["case"],r["queries"]].append(r)
rows=[]
for key,v in d.items():
    assert len(v)==6
    a=v[0]
    fields=["case","vertices","classes","horizon","queries","quotient_asymmetric_directed_entries","min_class","max_class","direct_state_B","quotient_state_B","expanded_trace_B"]
    row={k:a[k] for k in fields}
    for k in fields:
        assert len({r[k] for r in v})==1
    for k in ["prep_ms","direct_query_total_ms","quotient_query_total_ms","quotient_including_prep_ms","input_cert_query_total_ms","reduced_evolution_query_total_ms"]:
        row[k+"_median"]=f"{median(float(r[k]) for r in v):.9f}"
        row[k+"_min"]=f"{min(float(r[k]) for r in v):.9f}"
        row[k+"_max"]=f"{max(float(r[k]) for r in v):.9f}"
    row["max_full_field_abs_error"]=f"{max(float(r['max_full_field_abs_error']) for r in v):.12e}"
    rows.append(row)
with (p/"summary.csv").open("w") as f:
    w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
print("rows",sum(map(len,d.values())),"conditions",len(d))
