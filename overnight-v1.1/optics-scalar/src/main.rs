use std::{fs::File,io::{BufWriter,Write},hint::black_box,time::Instant};
use wsg_core::Strategy;
use wsg_optics_scalar::*;
fn med(mut v:Vec<f64>)->f64{v.sort_by(f64::total_cmp);v[v.len()/2]}
fn main(){
    let mut trace=BufWriter::new(File::create("results/trace.tsv").unwrap());
    let mut summary=BufWriter::new(File::create("results/diagnostic.tsv").unwrap());
    writeln!(trace,"wall\tscenario\ttick\treceiver\tamplitude").unwrap();
    writeln!(summary,"wall\tscenario\treceiver\tpeak_abs\tsquare_sum\tslit_hop_lower_bound_for_A_pulse").unwrap();
    for wall in [Wall::Open,Wall::Slit,Wall::Closed]{
        let m=model(wall);
        let p=m.prepare(&SOURCES,&RECEIVERS,H,&[mirror()],Strategy::Composed,1<<20,16).unwrap();
        for s in SCENARIOS{
            let ev=events(s);
            let q=p.query(&m,&ev).unwrap();compare(&q,&reference(wall,&ev));
            for (j,label) in RECEIVER_LABELS.iter().enumerate(){
                let lower=if matches!(wall,Wall::Slit)&&matches!(s,Scenario::PulseA){slit_hops(SOURCES[0],RECEIVERS[j]).to_string()}else{String::new()};
                writeln!(summary,"{}\t{}\t{}\t{:.12e}\t{:.12e}\t{}",wall.name(),s.name(),label,peak(&q,j),sample_square_sum(&q,j),lower).unwrap();
                for (t,x) in series(&q,j).enumerate(){writeln!(trace,"{}\t{}\t{}\t{}\t{:.12e}",wall.name(),s.name(),t,label,x).unwrap();}
            }
        }
    }
    let mut report=BufWriter::new(File::create("results/benchmark.tsv").unwrap());
    writeln!(report,"queries\tstrategy\tprepare_us_median\tmean_query_us_median\tend_to_end_us_median\tlogical_bytes\tretained_capacity_bytes\tquery_workspace_upper_bytes_for_max_actual_events\tcache_build_workspace_bytes\tsolves\trepresentative_pairs\tomitted_samples").unwrap();
    let m=model(Wall::Slit);
    let all=SCENARIOS.map(events);
    let truth=all.each_ref().map(|e|reference(Wall::Slit,e));
    let mut prep_values=[Vec::new(),Vec::new(),Vec::new(),Vec::new()];
    let mut read_values=prep_values.clone();
    let mut total_values=prep_values.clone();
    use Strategy::*;
    let strategies=[Direct,Dense,Composed,Auto];
    for queries in [1,16]{
        for k in 0..4{prep_values[k].clear();read_values[k].clear();total_values[k].clear();}
        let mut stats=[None,None,None,None];
        // Seven repetitions, alternating order to reduce ordering bias.
        for rep in 0..7{
            for k0 in 0..4{
                let k=(k0+rep)%4;let mode=strategies[k];
                let start=Instant::now();
                let p=m.prepare(&SOURCES,&RECEIVERS,H,&[mirror()],mode,1<<20,queries).unwrap();
                let prep=start.elapsed().as_secs_f64()*1e6;
                let t=Instant::now();let mut last=vec![];
                for i in 0..queries{
                    // cycle pulse and finite sinusoidal bursts to exercise varied events
                    last=black_box(p.query(&m,black_box(&all[i%all.len()])).unwrap());
                }
                let reads=t.elapsed().as_secs_f64()*1e6;
                compare(&last,&truth[(queries-1)%all.len()]);
                prep_values[k].push(prep);read_values[k].push(reads/queries as f64);total_values[k].push(prep+reads);
                stats[k]=Some((p.stats().clone(),p.query_workspace_bytes(all.iter().map(Vec::len).max().unwrap()).unwrap()));
            }
        }
        for k in 0..4{
            let (s,work)=stats[k].as_ref().unwrap();
            writeln!(report,"{}\t{:?}=>{:?}\t{:.3}\t{:.3}\t{:.3}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                queries,strategies[k],s.strategy,med(prep_values[k].clone()),med(read_values[k].clone()),med(total_values[k].clone()),
                s.logical_bytes,s.retained_capacity_bytes,work,s.cache_build_workspace_bytes_upper_bound,s.solves,s.representative_pairs,s.omitted_samples).unwrap();
        }
    }
    println!("PASS independently checked diagnostics and short local benchmark");
}
