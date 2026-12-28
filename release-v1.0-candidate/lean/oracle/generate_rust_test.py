"""Turn independent Fraction fixtures into dependency-free Rust tests.
No interaction with core during generation; test crate is separate."""
import argparse,json
from fractions import Fraction
from pathlib import Path
def fs(x):
    # IEEE double conversion is intentional at the core boundary;
    # reference expectations were computed exactly before this rounding.
    return repr(float(Fraction(x)))
def nums(xs):return "["+",".join(str(x) for x in xs)+"]"
def floats(xs):return "["+",".join(fs(x) for x in xs)+"]"
def main():
    p=argparse.ArgumentParser();p.add_argument("--fixtures",type=Path,default=Path("fixtures.json"))
    p.add_argument("--output",type=Path,default=Path("../../qa-oracle/tests/generated.rs"));args=p.parse_args()
    js=json.loads(args.fixtures.read_text())
    prelude="""// GENERATED from Python Fraction oracle fixtures; do not edit by hand.
use wsg_core::{Model,Event,Strategy};
fn assert_near(got:&[f64],want:&[f64]){
    assert_eq!(got.len(),want.len());
    for (i,(&a,&b)) in got.iter().zip(want).enumerate(){
        assert!(a.is_finite()&&b.is_finite()&&(a-b).abs()<=1e-12+1e-12*a.abs().max(b.abs()),"coefficient {i}: {a} != {b}");
    }
}
"""
    chunks=[prelude]
    for t in js["tests"]:
        n=t["n"];H=t["H"];S=t["sources"];R=t["receivers"]
        edges=[f"({i},{j},{fs(t['weights'][i][j])})" for i in range(n) for j in range(i+1,n) if Fraction(t["weights"][i][j])>0]
        gens=[f"vec!{nums(g)}" for g in t["automorphisms"]]
        evs=[f"Event{{source:{e['source']},delay:{e['delay']},gain:{fs(e['gain'])}}}" for e in t["events"]]
        out=[v for row in t["expected_time_major"] for v in row]
        cutoff={(p["source"],p["receiver"]):p["cutoff"] for p in t["pairs"]}
        pair_data={(p["source"],p["receiver"]):p["expected_coefficients"] for p in t["pairs"]}
        zero=all(cutoff[s,r]==H for s in S for r in R)
        total_dense=len(S)*len(R)*H
        total_support=total_dense-sum(cutoff.values())
        cn=t["core_representative_count_reciprocal"]; cc=t["core_stored_coefficients_reciprocal"]
        code=f"""#[test]fn case_{t['case']:02}(){{
    let model=Model::new({n},&[{','.join(edges)}],{fs(t['beta'])}).unwrap();
    let sources={nums(S)};let receivers={nums(R)};let h={H};
    let gens=vec![{','.join(gens)}];
    let events=[{','.join(evs)}];
    let want={floats(out)};
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{{
            Strategy::Dense=>{{assert_eq!(p.stats().representative_pairs,{len(S)*len(R)});assert_eq!(p.stats().omitted_samples,0);}},
            Strategy::Support=>{{assert_eq!(p.stats().representative_pairs,{len(S)*len(R)});assert_eq!(p.stats().omitted_samples,{total_dense-total_support});}},
            Strategy::Quotient=>{{assert_eq!(p.stats().representative_pairs,{cn});assert_eq!(p.stats().omitted_samples,0);}},
            Strategy::Composed=>{{assert_eq!(p.stats().representative_pairs,{cn});assert_eq!(p.stats().omitted_samples,{cn*H-cc});}},
            _=>()
        }}
    }}
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),{str(zero).lower()});
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
"""
        for s in S:
            vals=[pair_data[s,r][t_] for t_ in range(H) for r in R]
            zeros=[t_*len(R)+i for t_ in range(H) for i,r in enumerate(R) if t_<cutoff[s,r]]
            code+=f"""        let got=p.query(&model,&[Event{{source:{s},delay:0,gain:1.0}}]).unwrap();
        assert_near(&got,&{floats(vals)});
        let zeros: &[usize] = &{nums(zeros)}; for &i in zeros{{assert_eq!(got[i],0.0);}}
"""
        code+='    }\n}\n';chunks.append(code)
    args.output.parent.mkdir(parents=True,exist_ok=True);args.output.write_text("".join(chunks))
    print(f"Wrote {len(js['tests'])} Rust fixture tests: {args.output}")
if __name__=="__main__":main()
