use taws_weighted::{Schedule,Plan,Strategy,Query,Edge};
use std::{hint::black_box,time::Instant};
fn median(mut f:impl FnMut())->f64{let mut v=Vec::new();for _ in 0..7{let s=Instant::now();f();v.push(s.elapsed().as_secs_f64()*1e6);}v.sort_by(f64::total_cmp);v[3]}
fn main(){
 let(n,h)=(96,20);
 // Fresh holdout: varying per-step nonzero counts; every fourth step adds signed
 // links in a separate second half. First-half launch paths cannot reach it.
 let raw=(0..h).map(|q|{
  let mut e=Vec::<Edge>::new();
  for r in 0..n{let base=(r/(n/2))*(n/2);let local=r-base;
   e.push((r,r,4+(q%3)as i64));e.push((r,base+(local+1)%(n/2),1));e.push((r,base+(local+n/2-1)%(n/2),-1));
   if q%4==0&&r>=n/2{e.push((r,base+(local+7)%(n/2),1));e.push((r,base+(local+11)%(n/2),-1));}
  }e
 }).collect::<Vec<_>>();
 let a=Schedule::new(n,raw).unwrap();
 let mut asymmetric=Vec::<Query>::new();
 for i in 0..22{
  asymmetric.push((3,0,i,1+i%4));
  asymmetric.push((i+1,i%3,7,h));
  if i%4==0{asymmetric.push((3,0,7,h));}
 }
 let dense=(0..32).flat_map(|i|[(48+i,0,51,h),(48,0,48+i,1+i%5)]).collect::<Vec<_>>();
 println!("case,strategy,queries,nonzero,groups,steps,work_proxy,plan_plus_1_us,plan_plus_16_us,plan_plus_64_us");
 for (name,queries) in [("holdout_disconnected_sparse",asymmetric),("holdout_dense_component",dense)]{
  let reference=Plan::new(&a,&queries,Strategy::Forward).unwrap().execute(&a).unwrap();
  for kind in [Strategy::Forward,Strategy::Adjoint,Strategy::UnitCover,Strategy::WeightedPrefix]{
   let plan=Plan::new(&a,&queries,kind).unwrap();assert_eq!(plan.execute(&a).unwrap(),reference);
   let stats=plan.stats();let times=[1,16,64].map(|k|median(||{let p=Plan::new(&a,&queries,kind).unwrap();for _ in 0..k{black_box(p.execute(&a).unwrap());}}));
   println!("{name},{kind:?},{},{},{},{},{},{:.3},{:.3},{:.3}",queries.len(),reference.iter().filter(|&&x|x!=0).count(),stats.forward_groups+stats.adjoint_groups,stats.transitions,stats.work_upper,times[0],times[1],times[2]);
  }
 }
}
