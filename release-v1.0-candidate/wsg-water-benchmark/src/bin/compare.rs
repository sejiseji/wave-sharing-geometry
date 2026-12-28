//! Independent synthetic shallow-water reference vs wsg-core strategies.
//! Not a forecasting model. No real geographical data.
use wsg_water_benchmark as water;
use wsg_core::{Model,Event,Strategy};
use std::{hint::black_box,time::Instant};

const BUDGET:usize=64*1024*1024; // logical cached coefficients/index only
fn run_case(f:&water::Fixture,s:&[usize],r:&[usize],h:usize,label:&str,expected:usize,full:bool){
    let m=Model::new(f.n(),&f.edges,0.).expect("symmetric positive water graph");
    let input=water::scenarios(s,expected);
    let original:Vec<_>=input.iter().map(|e|e.iter().map(|x|Event{source:x.source,delay:x.delay,gain:x.gain}).collect::<Vec<_>>()).collect();
    let reference:Vec<_>=input.iter().map(|e|f.direct(e,r,h)).collect();
    let peak=reference.iter().map(|a|water::peak(a)).fold(0.,f64::max);

    let mirror_vec=vec![f.mirror.clone()];
    let generators: &[Vec<usize>]=if f.mirror_valid(){&mirror_vec}else{&[]};
    if !f.mirror_valid(){
        assert!(m.prepare(s,r,h,&mirror_vec,Strategy::Composed,BUDGET,expected).is_err(),
                "asymmetric water depth must reject mirror");
    }
    let mut ss=if full{vec![Strategy::Direct,Strategy::Composed,Strategy::Auto]}else{
        vec![Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]
    };
    if label=="Closed"{ss.push(Strategy::Zero);}
    else {
        // Exactly evaluate the zero-path guard on a connected observation.
        assert!(m.prepare(s,r,h,generators,Strategy::Zero,BUDGET,expected).is_err(),
                "connected pairs must not use Zero");
    }
    for rep in 0..3{
        // Rotate order to limit warm-cache/order bias.
        let shift=rep%ss.len();
        for off in 0..ss.len(){
            let strategy=ss[(off+shift)%ss.len()];
            let t=Instant::now();
            let prepared=black_box(m.prepare(s,r,h,generators,strategy,BUDGET,expected).unwrap());
            let prep=t.elapsed().as_secs_f64()*1e3;
            let stat=prepared.stats();
            assert!(stat.logical_bytes<=BUDGET);
            if strategy==Strategy::Auto{
                if label=="Closed" {assert_eq!(stat.strategy,Strategy::Zero);}
                else if full||expected==1 {assert_eq!(stat.strategy,Strategy::Direct);}
            }
            if strategy==Strategy::Composed{
                let expected_solves=if label=="Closed"{0}else if full{1}else if label=="Asymmetric"{4}else{2};
                assert_eq!(stat.solves,expected_solves);
            }
            let mut query_ms=0.;
            let mut err=0_f64;
            for (i,ev) in original.iter().enumerate(){
                let t=Instant::now();
                let pred=black_box(prepared.query(&m,ev).expect("finite result"));
                query_ms+=t.elapsed().as_secs_f64()*1e3;
                err=err.max(water::max_error(&pred,&reference[i]));
            }
            assert!(err<=1e-12,"independent error out of tolerance {err}");
            if label=="Closed"{
                assert_eq!(peak,0.);
                assert_eq!(err,0.);
            }
            println!("{label},{full},{expected},{rep},{strategy:?},{:?},{},{},{},{},{},{},{},{},{prep:.9},{query_ms:.9},{:.9},{err:.12e},{peak:.12e}",
                    stat.strategy,s.len(),r.len(),h,stat.solves,stat.representative_pairs,stat.logical_bytes,
                    stat.retained_capacity_bytes,stat.working_bytes_upper_bound,prep+query_ms);
        }
    }
}
fn main(){
    println!("case,full_field,expected_queries,rep,requested_strategy,chosen_strategy,sources,receivers,horizon,solves,representative_pairs,logical_bytes,retained_capacity_bytes,working_bytes_upper_bound,prep_ms,sum_query_ms,total_ms,max_abs_error,reference_peak_m");
    for (case,terrain) in [("Flat",water::Terrain::Flat),("Bay",water::Terrain::Bay),("Asymmetric",water::Terrain::Asymmetric),("Closed",water::Terrain::Closed)]{
        let f=water::Fixture::new(56,36,terrain);
        let s=f.sources();let r=f.receivers();
        for queries in [1,8,32]{
            run_case(&f,&s,&r,water::HORIZON,case,queries,false);
        }
    }
    let f=water::Fixture::new(48,24,water::Terrain::Bay);
    let s=f.sources()[0..2].to_vec();
    let r:Vec<_>=(0..f.n()).filter(|&p|f.open[p]).collect();
    for nq in [1,8]{run_case(&f,&s,&r,120,"BayFull",nq,true);}
}
