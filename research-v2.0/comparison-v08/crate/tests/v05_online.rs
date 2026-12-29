// Independent exact Fraction fixture from v0.4: external receiver requests
// arrive at each epoch; all future switch results unknown to the wrapper.
use wsg_dynamic_observation::{Rat, Matrix, Model, Timeline};
use wsg_dynamic_observation::runtime::{Retention,BoundMode,BoundIntent};
use wsg_dynamic_observation::adaptive::{AdaptiveConfig,AdaptiveRuntime,AdaptiveRequest,Accuracy};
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
#[test]
fn adaptive_online_fraction_and_bound_intent(){
 let tl=timeline();let mut checks=0;let mut actual_nonzero=0;
 for bounded in [false,true] {
  let mut rt:Option<AdaptiveRuntime>=None;
  for line in include_str!("online-cases.txt").lines(){
   let f:Vec<_>=line.split('|').collect();let episode=f[1].parse::<usize>().unwrap();
   if f[0]=="start"{
    let config=AdaptiveConfig {retention:Retention::Replay,bound_intent:if bounded{BoundIntent::RareApprox}else{BoundIntent::ExactOnly},cache_capacity:4,max_owned_plan_payload_bytes:usize::MAX};
    let (new,_)=AdaptiveRuntime::start(tl.clone(),suffix(0,0),&values(f[2]),config,1+(episode%3)).unwrap();rt=Some(new);continue
   }
   let t=f[2].parse::<usize>().unwrap();let sensor=f[3].parse::<usize>().unwrap();let truth=parse(f[5]);let u=values(f[6]);
   let rt=rt.as_mut().unwrap();
   // Explicitly change expected use independent of hidden state/true future results.
   if bounded && t==2 {rt.change_bound_intent(BoundIntent::FrequentApprox).unwrap();}
   if bounded && t==5 {rt.change_bound_intent(BoundIntent::RareApprox).unwrap();}
   let permit=bounded&&t%3==1;
   let accuracy=if permit {Accuracy::Bounded{tolerance:q(1_000_000,1)}}else{Accuracy::Exact};
   let request=AdaptiveRequest{expected_reuse:1+(episode%3),accuracy,max_work:u64::MAX};
   assert_eq!(rt.time(),t);
   let _decision=rt.switch(suffix(sensor,t),request).unwrap();
   let obs=rt.observe().unwrap();assert_eq!(obs.values.len(),1);assert_eq!(obs.abs_error.len(),1);
   let e=abs(truth.minus(obs.values[0]).unwrap());assert!(le(e,obs.abs_error[0]));
   if !permit {assert_eq!(obs.values[0],truth);assert_eq!(obs.abs_error[0],Rat::ZERO);}
   if !e.is_zero(){actual_nonzero+=1;}
   if !bounded {assert_eq!(rt.bound_mode(),BoundMode::Disabled);}
   checks+=1;if t<H{rt.advance(&u).unwrap();}
  }
 }
 assert_eq!(checks,512);
 println!("independent adaptive Fraction oracle {checks} observations; nonzero actual bounded errors {actual_nonzero}");
}
#[test]
fn no_source_bounded_switch_and_mode_refusal_preserve_error(){
 let n=8usize;let baseline=Model::new(vec![],vec![],vec![Matrix::zeros(0,n).unwrap()]).unwrap();
 let tl=Timeline::new(baseline);
 let row=|i:usize| {let mut v=vec![Rat::ZERO;n];v[i]=Rat::ONE;vec![Matrix::new(1,n,v).unwrap()]};
 let x=(0..n).map(|i|q(i as i128,1)).collect::<Vec<_>>();
 let config=AdaptiveConfig{retention:Retention::None,bound_intent:BoundIntent::FrequentApprox,cache_capacity:2,max_owned_plan_payload_bytes:usize::MAX};
 let(mut rt,_)=AdaptiveRuntime::start(tl,row(0),&x,config,1).unwrap();
 let e=rt.switch(row(7),AdaptiveRequest{expected_reuse:1,accuracy:Accuracy::Bounded{tolerance:q(7,1)},max_work:u64::MAX}).unwrap();
 assert_eq!(rt.observe().unwrap().values,vec![Rat::ZERO]);assert_eq!(rt.observe().unwrap().abs_error,vec![q(7,1)]);
 assert!(e.switch.is_some());
 rt.change_bound_intent(BoundIntent::ExactOnly).unwrap();
 assert_eq!(rt.bound_mode(),BoundMode::Disabled);
 let obs=rt.observe().unwrap();let gen=rt.generation();
 assert!(rt.switch(row(7),AdaptiveRequest::default()).is_err());
 assert_eq!(rt.observe().unwrap(),obs);assert_eq!(rt.generation(),gen);
 assert!(rt.change_bound_intent(BoundIntent::FrequentApprox).is_err());
 assert_eq!(rt.observe().unwrap(),obs);assert_eq!(rt.generation(),gen);assert_eq!(rt.bound_mode(),BoundMode::Disabled);
}
