use taws_weighted::{Schedule,Plan,Strategy,Query,Edge};
use std::{hint::black_box,time::Instant};
fn base(n:usize,h:usize)->Vec<Vec<Edge>>{(0..h).map(|q|(0..n).flat_map(|r|[(r,r,5+(q%2)as i64),(r,(r+n-1)%n,1),(r,(r+1)%n,if q%3==0{-1}else{2})]).collect()).collect()}
fn measured<T>(mut f:impl FnMut()->T)->(f64,T){let mut times=Vec::new();let mut last=None;for _ in 0..7{let s=Instant::now();let x=black_box(f());times.push(s.elapsed().as_secs_f64()*1e6);last=Some(x)}times.sort_by(f64::total_cmp);(times[3],last.unwrap())}
fn main(){
 let(n,h)=(192,24);
 let mut mixed=(1..=64).map(|i|(0,0,i%24,5+i/24)).collect::<Vec<Query>>();
 // Disjoint second star, receiver fixed; 64 distinct source+launch endpoints.
 mixed.extend((0..64).map(|i|(n/2+i%16,i/16,n/2,h)));
 let full=(0..n).map(|r|(0,0,r,h)).collect::<Vec<_>>();
 let many=(0..n).map(|s|(s,0,n/2,h)).collect::<Vec<_>>();
 let matching=(0..64).map(|s|(s,0,(s+5)%n,h)).collect::<Vec<_>>();
 let span_counter=vec![(0,0,0,h),(1,0,0,h),(0,0,0,1),(1,0,1,1)];
 let mut multispan=Vec::new();
 for i in 0..24{multispan.push((0,0,i,i%3+1));multispan.push((i+1,0,100,h));if i%3==0{multispan.push((0,0,100,h));}}
 let repeated=mixed.iter().copied().cycle().take(4096).collect::<Vec<_>>();
 println!("case,strategy,n,h,queries,nonzero,fgroups,bgroups,steps,work_upper,matching,unique_edges,weighted_cost,plan_us,execute_us,plan_execute_us,cold_us");
 for (name,queries)in [("mixed",mixed),("full_field",full),("many_source",many),("matching",matching),("unit_cost_counterexample",span_counter),("duplicate_pairs",repeated),("multispan",multispan)]{
  let raw=base(n,h);let a=Schedule::new(n,raw.clone()).unwrap();let mut reference=None;
  for strategy in [Strategy::Forward,Strategy::Adjoint,Strategy::UnitCover,Strategy::WeightedPrefix]{
   let(p,pv)=measured(||Plan::new(&a,&queries,strategy).unwrap());let(e,output)=measured(||pv.execute(&a).unwrap());
   let(pe,output2)=measured(||Plan::new(&a,&queries,strategy).unwrap().execute(&a).unwrap());
   let(cold,output3)=measured(||{let a=Schedule::new(n,raw.clone()).unwrap();Plan::new(&a,&queries,strategy).unwrap().execute(&a).unwrap()});
   assert_eq!(output,output2);assert_eq!(output,output3);if let Some(ref r)=reference{assert_eq!(r,&output)}else{reference=Some(output.clone())}
   let stats=pv.stats();println!("{name},{strategy:?},{n},{h},{},{},{},{},{},{},{},{},{},{p:.3},{e:.3},{pe:.3},{cold:.3}",queries.len(),output.iter().filter(|&&x|x!=0).count(),stats.forward_groups,stats.adjoint_groups,stats.transitions,stats.work_upper,stats.cover_matching,stats.unique_edges,stats.weighted_cut_cost);
  }
 }
}
