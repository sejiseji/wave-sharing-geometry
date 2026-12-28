use dcws_exact_trial::*;
use std::{time::Instant,hint::black_box};
fn us(t:Instant)->f64{t.elapsed().as_secs_f64()*1e6}
fn med(v:&mut[f64])->f64{v.sort_by(f64::total_cmp);v[v.len()/2]}
fn real(x:i128,t:usize)->f64{x as f64/(denom(t).unwrap()*(1<<G))as f64}
fn run(name:&str,a:&Q,b:&Q,sources:&[usize],receivers:&[usize],h:usize,budget:i128,qcount:usize){
 let variants=(0..qcount).map(|q|sources.iter().enumerate().map(|(i,&s)|Event{source:s,delay:(i*3+q%3)%h,gain:if (i+q)%2==0{256}else{-128}}).collect::<Vec<_>>()).collect::<Vec<_>>();
 let truths=variants.iter().map(|v|direct(a,h,v,receivers).unwrap()).collect::<Vec<_>>();
 let nonzero=truths.iter().flatten().filter(|x|**x!=0).count();
 for strategy in [Strategy::Global,Strategy::Residual,Strategy::Min,Strategy::Bidirectional]{
  let mk=||match strategy{
   Strategy::Global=>Plan::prepare_global(a,b,sources,h).unwrap(),
   Strategy::Bidirectional=>Plan::prepare_bidir(a,b,sources,receivers,h).unwrap(),
   _=>Plan::prepare(a,b,sources,h).unwrap(),
  };
  let mut d=vec![];let mut c=vec![];let mut prep=vec![];let mut total=vec![];
  let mut count=0;let mut fallback_queries=0;let mut maxerr=0f64;let mut maxbound=0f64;let mut logical=0;let mut nnz=0;
  for i in 0..5{
   let direct_t=||{let t=Instant::now();let y=variants.iter().map(|v|direct(a,h,v,receivers).unwrap()).collect::<Vec<_>>();black_box(&y);(us(t),y)};
   let cache_t=||{let t=Instant::now();let plan=mk();let p=us(t);let t=Instant::now();let y=variants.iter().map(|v|plan.query(v,receivers,budget,strategy).unwrap()).collect::<Vec<_>>();
    black_box(&y);let q=us(t);(p,q,plan.logical_bytes(),plan.diff_nonzero(),y)};
   let((dt,truth_again),(pt,ct,lb,nz,y))=if i%2==0{(direct_t(),cache_t())}else{let y=cache_t();(direct_t(),y)};
   assert_eq!(truth_again,truths);d.push(dt);c.push(ct);prep.push(pt);total.push(pt+ct);logical=lb;nnz=nz;count=0;fallback_queries=0;
   for (x,z) in y.iter().zip(&truths){
    count+=x.fallback_values;fallback_queries+=usize::from(x.fallback_ticks>0);
    for t in 0..h{for r in 0..receivers.len(){
     let j=t*receivers.len()+r;let err=(x.values[j]-z[j]).abs();
     assert!(err<=x.bounds[j]);assert!(err<=budget*denom(t).unwrap());
     maxerr=maxerr.max(real(err,t));maxbound=maxbound.max(real(x.bounds[j],t));
    }}
   }
  }
  println!("{name},{strategy:?},{h},{},{},{qcount},{:.6},{count},{},{nonzero},{fallback_queries},{nnz},{logical},{:.6},{:.6},{:.6},{:.6},{maxerr:.9e},{maxbound:.9e}",
   sources.len(),receivers.len(),budget as f64/256.,h*receivers.len()*qcount,med(&mut d),med(&mut prep),med(&mut c),med(&mut total));
 }
}
fn main(){
 println!("case,strategy,H,sources,receivers,queries,budget,fallback_values,total_values,nonzero_truth_values,fallback_queries,diff_nnz,logical_B,direct_us,prepare_us,certified_us,total_us,max_returned_error,max_raw_bound");
 let n=128;let h=16;let b=Q::ring(n,2,&[],&[]).unwrap();let a=Q::ring(n,2,&[(0,37,1)],&[]).unwrap();
 let local=Q::ring(n,2,&[(0,1,1)],&[]).unwrap();let diag=Q::ring(n,2,&[],&[(0,-1)]).unwrap();
 run("long_far",&a,&b,&[58,63,70,85],&[15,40,63,70],h,0,24);
 run("long_mixed",&a,&b,&[0,37,63,70],&[0,37,63,70],h,32,24);
 run("long_near_sources_far_receivers",&a,&b,&[0,37],&[63,70,85,92],h,0,24);
 run("long_distant_receivers_nonzero",&a,&b,&[10,27],&[16,18,20,21],h,0,24);
 run("local_near",&local,&b,&[0,1,2,3],&[0,1,2,3],h,32,24);
 run("diagonal_near",&diag,&b,&[0,1,4,63],&[0,1,4,63],h,256,24);
 run("same_model",&b,&b,&[0,1,4,63],&[0,1,4,63],h,0,24);
 let full=(0..n).collect::<Vec<_>>();
 run("long_full_receivers",&a,&b,&[0,37,63,70],&full,h,32,4);
}
