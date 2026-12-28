use std::{hint::black_box,time::Instant};
use wsg_core::{Model,Strategy};
use wsg_temporal_factor::*;
fn us(s:usize,k:Key,d:usize,g:f64)->Use{Use{source:s,key:k,onset:d,gain:g}}
fn med(mut v:Vec<f64>)->f64{v.sort_by(f64::total_cmp);v[v.len()/2]}
fn main(){
    // Nonuniform path graph; the independent reference tests handle the
    // numerical proof separately. This measures end-to-end cache economics.
    let edges=(0..63).map(|i|(i,i+1,if i%2==0{0.125}else{0.25})).collect::<Vec<_>>();
    let m=Model::new(64,&edges,0.).unwrap();
    let p=m.prepare(&[12,47],&[12,16,36,47,56],96,&[],Strategy::Composed,1<<20,20).unwrap();
    println!("case\tqueries\tuses_per_query\tfirst_event_count\tordinary_us_median\tpreexpanded_us_median\ttemplate_prep_us_median\ttemplate_query_us_median\ttemplate_total_us_median\tadditional_logical_bytes\tadditional_retained_capacity");
    for (name,k,l,num_uses,queries) in [("short-single",1usize,1usize,1usize,1usize),("long-repeated",1,40,64,16),("heterogeneous-once",32,16,32,1)]{
        let keys=(0..k).map(|i|Key{id:i as u32,version:1}).collect::<Vec<_>>();
        let cat=Catalog::new(keys.iter().enumerate().map(|(j,&a)|
            Template::new(a,&(0..l).map(|i|((i+j)%7+1)as f64/8.).collect::<Vec<_>>()).unwrap()
        ).collect()).unwrap();
        let uses=(0..queries).map(|q|(0..num_uses).map(|i|
            us(if i%2==0{12}else{47},keys[i%k],(i+q)%32,if i%3==0{-0.5}else{0.25})
        ).collect::<Vec<_>>()).collect::<Vec<_>>();
        // Prepare exactly those bundles used anywhere, with no unused declarations.
        let mut pairs=uses.iter().flatten().map(|u|Pair{source:u.source,key:u.key}).collect::<Vec<_>>();
        pairs.sort_unstable();pairs.dedup();
        let expanded=uses.iter().map(|u|expand(&p,&cat,u).unwrap()).collect::<Vec<_>>();
        let truth=expanded.iter().map(|e|p.query(&m,e).unwrap()).collect::<Vec<_>>();
        let mut ordinary=vec![];let mut preexpanded=vec![];let mut prep=vec![];let mut read=vec![];let mut total=vec![];let mut stats=None;
        for rep in 0..9{
            for j0 in 0..3{
                let j=(j0+rep)%3;
                if j==0{
                    let t=Instant::now();let mut last=Vec::new();
                    for u in &uses{last=black_box(p.query(&m,&expand(&p,&cat,black_box(u)).unwrap()).unwrap());}
                    ordinary.push(t.elapsed().as_secs_f64()*1e6);
                    compare(&last,truth.last().unwrap());
                }else if j==1{
                    let t=Instant::now();let mut last=Vec::new();
                    for e in &expanded{last=black_box(p.query(&m,black_box(e)).unwrap());}
                    preexpanded.push(t.elapsed().as_secs_f64()*1e6);
                    compare(&last,truth.last().unwrap());
                }else{
                    let t=Instant::now();
                    let q=Temporal::new(&m,&p,&cat,&pairs,1<<20).unwrap();
                    let a=t.elapsed().as_secs_f64()*1e6;
                    let start=Instant::now();let mut last=Vec::new();
                    for u in &uses{last=black_box(q.query(black_box(u)).unwrap());}
                    let b=start.elapsed().as_secs_f64()*1e6;
                    prep.push(a);read.push(b);total.push(a+b);
                    compare(&last,truth.last().unwrap());
                    stats=Some((q.stats().logical_bytes,q.stats().retained_capacity_bytes));
                }
            }
        }
        let (b,c)=stats.unwrap();
        println!("{name}\t{queries}\t{num_uses}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{b}\t{c}",expanded[0].len(),med(ordinary),med(preexpanded),med(prep),med(read),med(total));
    }
}
fn compare(a:&[f64],b:&[f64]){assert_eq!(a.len(),b.len());for (&a,&b) in a.iter().zip(b){assert!(a.is_finite()&&b.is_finite()&&(a-b).abs()<1e-10+1e-10*b.abs());}}
