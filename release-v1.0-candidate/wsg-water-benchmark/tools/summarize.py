"""Median summaries of two independent comparison processes, three repeats each.
No extrapolation of timings or claims of universal optimum."""
from pathlib import Path
import csv
from collections import defaultdict
import statistics

base=Path(__file__).resolve().parents[1]/"results"
d=defaultdict(list)
all_rows=[]
for name in ("core-comparison-run1.csv","core-comparison-run2.csv"):
    with (base/name).open() as f:
        for x in csv.DictReader(f):
            key=(x["case"],int(x["expected_queries"]),x["requested_strategy"])
            d[key].append(x);all_rows.append(x)
rows=[]
for key,rs in d.items():
    assert len(rs)==6, (key,len(rs))
    a=rs[0]
    for field in ("full_field","chosen_strategy","sources","receivers","horizon","solves","representative_pairs","logical_bytes","retained_capacity_bytes","working_bytes_upper_bound"):
        assert len({x[field] for x in rs})==1, (key,field)
    row={k:a[k] for k in ("case","expected_queries","full_field","requested_strategy","chosen_strategy","sources","receivers","horizon","solves","representative_pairs","logical_bytes","retained_capacity_bytes","working_bytes_upper_bound")}
    for name in ("prep_ms","sum_query_ms","total_ms"):
        row[name+"_median"]=f"{statistics.median(float(x[name]) for x in rs):.9f}"
        row[name+"_min"]=f"{min(float(x[name]) for x in rs):.9f}"
        row[name+"_max"]=f"{max(float(x[name]) for x in rs):.9f}"
    row["max_abs_error_max"]=f"{max(float(x['max_abs_error']) for x in rs):.12e}"
    row["reference_peak_m"]=a["reference_peak_m"]
    rows.append(row)
with (base/"summary.csv").open("w") as f:
    w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
print(f"rows={len(all_rows)} conditions={len(rows)} max_abs_error={max(float(x['max_abs_error']) for x in all_rows):.12e}")
print("max_error_normalized_to_peak",max(float(x["max_abs_error"])/float(x["reference_peak_m"]) for x in all_rows if float(x["reference_peak_m"])>0.))
