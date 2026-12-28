use std::{time::Instant,io::{BufWriter,Write},fs::File,hint::black_box};
use wave_sharing_geometry::{Factor,Branch,Path,Model};
fn main(){
 let f=vec![Factor{onset:2,traces:vec![vec![2,4,0,-3,1],vec![1,2,0,-1,0]],selected:0},Factor{onset:0,traces:vec![vec![1,3,0,-3,-1]],selected:0}];
 let n=8usize;let b=(0..n).flat_map(|x|[Branch{id:2*x as u32,site:x,factor:0,path:Path{delay:x as u32,gain:2}},Branch{id:2*x as u32+1,site:x,factor:1,path:Path{delay:(n-1-x)as u32,gain:-1}}]).collect();
 let m=Model::new((0..n as i32).collect(),f,b).unwrap();
 let mut out=BufWriter::new(File::create("results/audit.tsv").unwrap());
 writeln!(out,"N {} -4 18",n).unwrap();
 for (id,f) in m.factors().iter().enumerate(){write!(out,"F {} {} {} {} {}",id,f.onset,f.traces.len(),f.selected,f.traces[f.selected].len()).unwrap();for a in &f.traces[f.selected]{write!(out," {}",a).unwrap()}writeln!(out).unwrap();}
 for b in m.branches(){writeln!(out,"B {} {} {} {} {}",b.id,b.site,b.factor,b.path.delay,b.path.gain).unwrap();}
 for x in 0..n{for t in -4..=18{writeln!(out,"O {} {} {}",x,t,m.observe(x,t).unwrap()).unwrap();}}
 println!("AUDIT rows={} Gx,Gxt={:?}",n*23,m.costs(1));
 // Transparent comparison: full materialization of ONE selected label vs.
 // a preindexed shared factor. Both produce identical exact values.
 let n=256usize;let steps=4096usize;
 let f=vec![Factor{onset:0,traces:vec![(0..steps).map(|i|(i as i32*17%31)-15).collect()],selected:0}];
 let bs=(0..n).map(|x|Branch{id:x as u32,site:x,factor:0,path:Path{delay:x as u32,gain:1}}).collect();
 let model=Model::new((0..n as i32).collect(),f,bs).unwrap();
 let begin=Instant::now();
 let dense:Vec<i64>=(0..n).flat_map(|x|(0..steps).map(move|t|(x,t))).map(|(x,t)|model.observe(x,t as i64).unwrap()).collect();
 let build_us=begin.elapsed().as_micros();
 let queries:Vec<_>=(0..200000).map(|i|((i*997+17)%n,(i*7919+101)%steps)).collect();
 let mut sum=0i64;let start=Instant::now();for &(x,t) in &queries{sum+=black_box(dense[x*steps+t]);}let dense_us=start.elapsed().as_micros();
 let mut shared=0i64;let start=Instant::now();for &(x,t) in &queries {let v=model.observe(x,t as i64).unwrap();assert_eq!(v,dense[x*steps+t]);shared+=black_box(v);}let shared_us=start.elapsed().as_micros();
 assert_eq!(shared,sum);
 // Report exact serialized numeric payload only, excluding allocator overhead,
 // plus actual Rust object sizes as separate lower bounds.
 let wave_payload=steps*4+n*(4+8+8+4+4)+n*4+8+8;
 let dense_payload=dense.len()*8;
 println!("BENCH sites={} ticks={} queries={} dense_payload={} shared_numeric_payload={} dense_build_us={} dense_query_us={} shared_query_with_oracle_us={} checksum={}",n,steps,queries.len(),dense_payload,wave_payload,build_us,dense_us,shared_us,sum);
}
