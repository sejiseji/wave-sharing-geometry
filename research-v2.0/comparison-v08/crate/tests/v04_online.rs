use wsg_dynamic_observation::{Rat, Matrix, Model, Timeline, ObservationPlan, Strategy, ObservationCache};
use wsg_dynamic_observation::runtime::{Runtime,Retention,Policy,SwitchOptions,BoundMode};
use std::sync::Arc;
const M:usize=8; const H:usize=7;
fn q(n:i128,d:i128)->Rat{Rat::new(n,d).unwrap()}
fn parse(s:&str)->Rat{if let Some((n,d))=s.split_once('/') {q(n.parse().unwrap(),d.parse().unwrap())}else{q(s.parse().unwrap(),1)}}
fn values(s:&str)->Vec<Rat>{if s.is_empty(){vec![]}else{s.split(',').map(parse).collect()}}
fn abs(x:Rat)->Rat{let(n,d)=x.parts();q(n.abs(),d)}
fn le(a:Rat,b:Rat)->bool{let(an,ad)=a.parts();let(bn,bd)=b.parts();an.checked_mul(bd).unwrap()<=bn.checked_mul(ad).unwrap()}
fn timeline()->Arc<Timeline>{
 let n=2*M;let mut a=vec![Rat::ZERO;n*n];
 for i in 0..M {a[i*n+i]=q(3,2);a[i*n+(i+1)%M]=q(1,4);a[i*n+(i+M-1)%M]=q(1,4);a[i*n+M+i]=q(-1,1);a[(M+i)*n+i]=Rat::ONE;}
 let a=Matrix::new(n,n,a).unwrap();let mut b=vec![Rat::ZERO;n*2];b[0]=Rat::ONE;b[(M/2)*2+1]=Rat::ONE;
 let b=Matrix::new(n,2,b).unwrap();
 Timeline::new(Model::new(vec![a;H],vec![b;H],vec![Matrix::zeros(0,n).unwrap();H+1]).unwrap())
}
fn suffix(sensor:usize,t:usize)->Vec<Matrix>{
 let mut r=vec![Rat::ZERO;2*M];r[sensor]=Rat::ONE;vec![Matrix::new(1,2*M,r).unwrap();H-t+1]
}
fn get(cache:&mut ObservationCache,strategy:Strategy,t:usize,sensor:usize)->Arc<ObservationPlan>{
 let p=cache.compile_at(t,suffix(sensor,t),strategy).unwrap();
 let again=cache.compile_at(t,suffix(sensor,t),strategy).unwrap();
 assert!(Arc::ptr_eq(&p,&again));
 assert_eq!(p.valid_from(),t);
 if t>0{assert!(p.basis(t-1).is_none());}
 p
}
#[test]
fn all_strategies_all_bound_modes_online_exact_fraction(){
 let tl=timeline();let mut checks=0;
 for strategy in [Strategy::RowSpace,Strategy::Coordinate,Strategy::Full] {
 for mode in [BoundMode::Eager,BoundMode::Lazy,BoundMode::Disabled] {
  let mut cache=ObservationCache::new(tl.clone(),4).unwrap();let mut rt:Option<Runtime>=None;
  for line in include_str!("online-cases.txt").lines(){
   let f:Vec<_>=line.split('|').collect();
   if f[0]=="start"{let p=get(&mut cache,strategy,0,0);rt=Some(Runtime::start_with_bound_mode(p,&values(f[2]),Retention::Replay,mode).unwrap());continue}
   let t=f[2].parse::<usize>().unwrap();let sensor=f[3].parse::<usize>().unwrap();let truth=parse(f[5]);let u=values(f[6]);
   let rt=rt.as_mut().unwrap();let p=get(&mut cache,strategy,t,sensor);
   assert_eq!(rt.time(),t);
   let report=rt.switch(p,SwitchOptions{tolerance:Rat::ZERO,policy:Policy::FastExact,max_work:u64::MAX})
       .unwrap_or_else(|e|panic!("{strategy:?}/{mode:?} episode {} tick {t}: {e:?}",f[1]));
   assert!(report.exact_state);let obs=rt.observe().unwrap();
   assert_eq!(obs.values,vec![truth]);assert_eq!(obs.abs_error,vec![Rat::ZERO]);
   checks+=1;if t<H{rt.advance(&u).unwrap();}
  }
  let stats=cache.stats();assert!(stats.entries<=4 && stats.hits>=256 && stats.evictions>0);
  println!("{strategy:?} {mode:?}: 256 exact observations; {:?} cache stats",stats);
 }}
 assert_eq!(checks,2304);
}
#[test]
fn eager_lazy_online_approximate_match_fraction(){
 let tl=timeline();let mut checks=0;let mut nonzero=0;
 let mut cache=ObservationCache::new(tl,4).unwrap();let mut eager=None;let mut lazy=None;
 for line in include_str!("online-cases.txt").lines(){
  let f:Vec<_>=line.split('|').collect();
  if f[0]=="start"{
   let p=get(&mut cache,Strategy::RowSpace,0,0);
   eager=Some(Runtime::start_with_bound_mode(p.clone(),&values(f[2]),Retention::Replay,BoundMode::Eager).unwrap());
   lazy=Some(Runtime::start_with_bound_mode(p,&values(f[2]),Retention::Replay,BoundMode::Lazy).unwrap());
   continue;
  }
  let t=f[2].parse::<usize>().unwrap();let sensor=f[3].parse::<usize>().unwrap();let truth=parse(f[5]);let u=values(f[6]);
  let p=get(&mut cache,Strategy::RowSpace,t,sensor);
  let opts=if t%3==1 {SwitchOptions{tolerance:q(1_000_000,1),policy:Policy::ApproxOnly,max_work:u64::MAX}}
      else{SwitchOptions{tolerance:Rat::ZERO,policy:Policy::FastExact,max_work:u64::MAX}};
  let er=eager.as_mut().unwrap();let lr=lazy.as_mut().unwrap();
  er.switch(p.clone(),opts).unwrap();lr.switch(p,opts).unwrap();
  let eo=er.observe().unwrap();let lo=lr.observe().unwrap();
  assert_eq!(eo,lo);let err=abs(truth.minus(eo.values[0]).unwrap());assert!(le(err,eo.abs_error[0]));
  if !eo.abs_error[0].is_zero(){nonzero+=1}
  assert_eq!(lr.retained_bound_slots(),0);
  checks+=1;if t<H{er.advance(&u).unwrap();lr.advance(&u).unwrap();}
 }
 assert_eq!(checks,256); assert!(nonzero>0);
 println!("eager/lazy independently match 256 online observations each, {nonzero} nonzero error bounds");
}
