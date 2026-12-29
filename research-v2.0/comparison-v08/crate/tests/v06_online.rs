use wsg_dynamic_observation::{Rat, Matrix, Model, Timeline, Strategy};
use wsg_dynamic_observation::hybrid::{HybridRuntime,HybridRetention,HybridMode,HybridRoute,HybridError};
use std::sync::Arc;
const M:usize=8; const H:usize=7;
fn q(n:i128,d:i128)->Rat{Rat::new(n,d).unwrap()}
fn parse(s:&str)->Rat{if let Some((n,d))=s.split_once('/') {q(n.parse().unwrap(),d.parse().unwrap())}else{q(s.parse().unwrap(),1)}}
fn values(s:&str)->Vec<Rat>{if s.is_empty(){vec![]}else{s.split(',').map(parse).collect()}}
fn timeline()->Arc<Timeline>{
 let n=2*M;let mut a=vec![Rat::ZERO;n*n];
 for i in 0..M {a[i*n+i]=q(3,2);a[i*n+(i+1)%M]=q(1,4);a[i*n+(i+M-1)%M]=q(1,4);a[i*n+M+i]=q(-1,1);a[(M+i)*n+i]=Rat::ONE;}
 let a=Matrix::new(n,n,a).unwrap();let mut b=vec![Rat::ZERO;n*2];b[0]=Rat::ONE;b[(M/2)*2+1]=Rat::ONE;
 let b=Matrix::new(n,2,b).unwrap();
 Timeline::new(Model::new(vec![a;H],vec![b;H],vec![Matrix::zeros(0,n).unwrap();H+1]).unwrap())
}
fn selector(sensor:usize)->Matrix{
 let mut r=vec![Rat::ZERO;2*M];r[sensor]=Rat::ONE;Matrix::new(1,2*M,r).unwrap()
}
#[test]
fn hybrid_fraction_online_direct_reduced_return(){
 let tl=timeline();let mut checks=0;let mut returns=0;let mut replay_steps=0;let mut full_returns=0;
 let mut rt:Option<HybridRuntime>=None;
 for line in include_str!("online-cases.txt").lines(){
  let f:Vec<_>=line.split('|').collect();let episode=f[1].parse::<usize>().unwrap();
  if f[0]=="start"{rt=Some(HybridRuntime::start(tl.clone(),&values(f[2])).unwrap());continue}
  let t=f[2].parse::<usize>().unwrap();let sensor=f[3].parse::<usize>().unwrap();let truth=parse(f[5]);let u=values(f[6]);
  let rt=rt.as_mut().unwrap();let c=selector(sensor);assert_eq!(rt.time(),t);
  match if episode%2==0 {(t+episode)%4} else { [0,3,1,2][(t+episode)%4] }{
   0=>{let report=rt.enter_direct().unwrap();assert_eq!(rt.mode(),HybridMode::Direct);
       if report.route==HybridRoute::ReplayRecovery {returns+=1;replay_steps+=report.replay_steps;}
       if report.route==HybridRoute::FullRankRecovery {full_returns+=1;}
       assert_eq!(rt.retained_checkpoint_slots(),0);assert_eq!(rt.retained_input_slots(),0);}
   1|2=>{let suffix=vec![c.clone();H-t+1];let p=tl.compile_at(t,suffix,Strategy::Coordinate).unwrap();
         rt.enter_reduced(p,HybridRetention::Replay).unwrap();
         assert_eq!(rt.mode(),HybridMode::Reduced);assert!(rt.has_replay_source());
         let bad=selector((sensor+1)%M);let gen=rt.generation();let before=rt.observe(&c).unwrap();
         assert_eq!(rt.observe(&bad),Err(HybridError::ContractMismatch));
         assert_eq!(rt.observe(&c).unwrap(),before);assert_eq!(rt.generation(),gen);}
   _=>{let suffix=vec![c.clone();H-t+1];let p=tl.compile_at(t,suffix,Strategy::Full).unwrap();
       rt.enter_reduced(p,HybridRetention::None).unwrap();
       assert!(!rt.has_replay_source());}
  }
  assert_eq!(rt.observe(&c).unwrap(),vec![truth],"{episode}/{t}");
  checks+=1;if t<H{rt.advance(&u).unwrap();}
 }
 assert_eq!(checks,256);assert!(returns>0&&full_returns>0);
 println!("native hybrid independent Fraction oracle {checks} observations, replay returns {returns} (actual {replay_steps} steps), full rank returns {full_returns}");
}

#[test]
fn no_retention_cannot_restore_unseen_state(){
 let tl=Timeline::new(Model::new(vec![],vec![],vec![Matrix::zeros(0,2).unwrap()]).unwrap());
 let a=Matrix::new(1,2,vec![Rat::ONE,Rat::ZERO]).unwrap();let b=Matrix::new(1,2,vec![Rat::ZERO,Rat::ONE]).unwrap();
 let mut rt=HybridRuntime::start(tl.clone(),&[q(3,1),q(7,1)]).unwrap();
 assert_eq!(rt.observe(&b).unwrap(),vec![q(7,1)]);
 let p=tl.compile_at(0,vec![a.clone()],Strategy::Coordinate).unwrap();
 rt.enter_reduced(p,HybridRetention::None).unwrap();
 let gen=rt.generation();let before=rt.observe(&a).unwrap();
 assert_eq!(rt.enter_direct(),Err(HybridError::NeedsRecovery));
 assert_eq!(rt.observe(&a).unwrap(),before);assert_eq!(rt.generation(),gen);
 let p=tl.compile_at(0,vec![b],Strategy::Coordinate).unwrap();
 assert_eq!(rt.enter_reduced(p,HybridRetention::Replay),Err(HybridError::NeedsRecovery));
 assert_eq!(rt.generation(),gen);assert_eq!(rt.observe(&a).unwrap(),before);
}
