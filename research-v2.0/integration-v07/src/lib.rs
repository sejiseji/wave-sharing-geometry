//! Executable integration fixture: actual v0.6 certified bounded Runtime,
//! guarded scalar observation and authentic exact replay. A finite known
//! dynamics path is hidden from the scheduler; no general uncertain operator
//! runtime or asynchronous deadline implementation is claimed.
#[cfg(test)]
mod tests {
 use std::sync::Arc;
 use wsg_dynamic_observation::{Matrix,Model,Timeline,Rat,ObservationPlan};
 use wsg_dynamic_observation::runtime::{Runtime,Retention,Policy,SwitchOptions,SwitchRoute};
 use wsg_rolling_safety::{SafetySchedule,Gain,Transition,Decision};
 const H:usize=7;
 fn q(x:i128)->Rat{Rat::new(x,1).unwrap()}
 fn m(r:usize,c:usize,v:&[i128])->Matrix{Matrix::new(r,c,v.iter().map(|&x|q(x)).collect()).unwrap()}
 fn opts(policy:Policy,tol:i128)->SwitchOptions{SwitchOptions{policy,tolerance:q(tol),max_work:u64::MAX}}
 fn tl(gains:&[i128])->Arc<Timeline>{
  Timeline::new(Model::new(gains.iter().map(|&g|m(2,2,&[1,0,0,g])).collect(),
    vec![m(2,1,&[0,1]);H],vec![m(0,2,&[]);H+1]).unwrap())
 }
 fn plan(t:&Arc<Timeline>,row:&[i128])->Arc<ObservationPlan>{
  t.compile(vec![m(1,2,row);H+1]).unwrap()
 }
 fn integer(r:Rat)->i128{let(n,d)=r.parts();assert_eq!(d,1);n}
 fn schedule(cap:u128)->SafetySchedule{
  let family=vec![Transition::new(Gain::new(1,1).unwrap(),0),Transition::new(Gain::new(2,1).unwrap(),0)];
  SafetySchedule::new(vec![cap;H+1],vec![family;H]).unwrap()
 }
 #[test]
 fn advance_guard_then_actual_authenticated_replay_matches_exact_oracle(){
  let s=schedule(8);
  let (mut observations,mut starts,mut replays,mut delayed_steps,mut reactive_counter)=(0,0,0,0,0);
  for mask in 0u32..1<<H {
   let gains:Vec<i128>=(0..H).map(|i|if (mask>>i)&1==1{2}else{1}).collect();
   for lead in 0..=2 {
    let t=tl(&gains);let new=plan(&t,&[0,1]);
    let mut r=Runtime::start(plan(&t,&[1,0]),&[q(2),q(1)],Retention::Replay).unwrap();
    let report=r.switch(new.clone(),opts(Policy::ApproxOnly,1<<H)).unwrap();
    assert!(!report.exact_state);assert_eq!(r.observe().unwrap().abs_error,[q(1)]);
    let mut truth=1i128;let mut recovery_at=None;let mut recovered=false;
    for at in 0..=H {
     let current=r.observe().unwrap();let error=integer(current.abs_error[0]);
     if !recovered && recovery_at.is_none(){
      let decision=s.decide(at,error as u128,lead);
      match decision {
       Decision::Continue{..}=>{},
       Decision::StartRecovery{..}=>{
         assert!(r.has_replay_source());
         recovery_at=Some(at+lead);starts+=1;
         // The usual one-step-safe policy would erroneously postpone here
         // in the tight all-gain-two case; keep the negative cases visible.
         if at<H && error*2<=8 && at+lead<H {reactive_counter+=1}
       },
       Decision::FailClosed{reason}=>panic!("reachable guard invariant {reason:?}"),
      }
     }
     if !recovered && recovery_at==Some(at){
      // Logical lead is externally modeled; the real retained-history
      // replay is executed at completion and must itself succeed.
      assert!(error<=8);
      let result=r.switch(new.clone(),opts(Policy::DirectReplayOnly,0)).unwrap();
      assert_eq!(result.route,SwitchRoute::DirectReplay);assert!(result.exact_state);
      recovered=true;replays+=1;
     }
     let ob=r.observe().unwrap();
     let e=integer(ob.abs_error[0]);let value=integer(ob.values[0]);
     assert!((value-truth).abs()<=e && e<=8);
     if recovered{assert_eq!(value,truth);assert_eq!(e,0);}
     observations+=1;
     if at<H {
      let u=((at+mask as usize)%5) as i128-2;
      if !recovered && recovery_at.is_some(){delayed_steps+=1}
      r.advance(&[q(u)]).unwrap();truth=gains[at]*truth+u;
     }
    }
    assert!(recovered);
   }
  }
  assert_eq!(starts,384);assert_eq!(replays,384);assert_eq!(observations,3072);
  assert!(delayed_steps>0&&reactive_counter>0);
  println!("actual bounded runtime: {observations} observations; {starts} reservations, {replays} authentic replays; {delayed_steps} logical delay steps; {reactive_counter} early triggers while one-step-safe");
 }
 #[test]
 fn planner_cannot_authenticate_recovery_or_reset_inherited_error(){
  let t=tl(&[2;H]);let new=plan(&t,&[0,1]);let mut r=Runtime::start(plan(&t,&[1,0]),&[q(2),q(1)],Retention::None).unwrap();
  r.switch(new.clone(),opts(Policy::ApproxOnly,1<<H)).unwrap();
  let s=schedule(8);r.advance(&[q(0)]).unwrap();r.advance(&[q(0)]).unwrap();
  assert!(matches!(s.decide(2,4,1),Decision::StartRecovery{..}));
  assert!(!r.has_replay_source());let generation=r.generation();let before=r.observe().unwrap();
  assert!(r.switch(new,opts(Policy::DirectReplayOnly,0)).is_err());
  assert_eq!(r.generation(),generation);assert_eq!(r.observe().unwrap(),before);
 }
}

// Cost-model gate exercised against actual HybridRuntime, not wall-clock performance.
// One fixed finite observation schedule, no reversal. Costs are declared coefficient
// visit proxies and fixed modeled setup, not a proof of actual CPU cost.
#[cfg(test)]
mod cost_gate_tests{
 use pmws022_cost_gate::{CostLedger,FixedCosts,Offer,Decision,Prediction};
 use wsg_dynamic_observation::{Rat,Matrix,Model,Timeline,Strategy};
 use wsg_dynamic_observation::hybrid::{HybridRuntime,HybridRetention,HybridMode};
 use std::sync::Arc;
 const M:usize=8;const H:usize=7;
 fn q(n:i128,d:i128)->Rat{Rat::new(n,d).unwrap()}
 fn timeline()->Arc<Timeline>{
  let n=M*2;let mut aa=vec![Rat::ZERO;n*n];
  for i in 0..M{aa[i*n+i]=q(3,2);aa[i*n+(i+1)%M]=q(1,4);aa[i*n+(i+M-1)%M]=q(1,4);aa[i*n+M+i]=q(-1,1);aa[(M+i)*n+i]=Rat::ONE;}
  let a=Matrix::new(n,n,aa).unwrap();let mut b=vec![Rat::ZERO;n];b[0]=Rat::ONE;
  Timeline::new(Model::new(vec![a;H],vec![Matrix::new(n,1,b).unwrap();H],vec![Matrix::zeros(0,n).unwrap();H+1]).unwrap())
 }
 fn c()->Matrix{let mut v=vec![Rat::ZERO;2*M];v[3]=Rat::ONE;Matrix::new(1,2*M,v).unwrap()}
 fn add(a:Rat,b:Rat)->Rat{a.plus(b).unwrap()}
 fn times(a:Rat,b:Rat)->Rat{a.times(b).unwrap()}
 #[test]
 fn restricted_gate_executes_exact_hybrid_and_matches_modeled_cost(){
  let tl=timeline();let obs=c();let suffix=vec![obs.clone();H+1];
  let e=tl.estimate_suffix(0,&suffix).unwrap();
  let offers:Vec<Offer>=e.layers.iter().map(|l|Offer{direct:(l.full_a_nonzero+l.full_b_nonzero+l.observation_nonzero) as u64,
      shared:(l.coordinate_a_nonzero+l.coordinate_b_nonzero+l.observation_nonzero) as u64,ongoing_reservation:0}).collect();
  let mut cases=0;let(mut nbuy,mut never)=(0,0);
  for fixed in [0,48,1_000_000]{
  for forecast in [Prediction::Buy,Prediction::Rent]{
  for mtrust in [1u64,2,4]{
   for scenario in 0..8{
    let end=scenario;
    let mut x=(0..M).map(|i|q(((i+scenario)%7) as i128 -3,4)).collect::<Vec<_>>();
    let mut old=x.clone();let init=[x.clone(),old.clone()].concat();
    let mut ledger=CostLedger::new(FixedCosts{setup:fixed,exit_reserve:0,fixed_reservation:0},u64::MAX,forecast,mtrust).unwrap();
    let mut rt=HybridRuntime::start(tl.clone(),&init).unwrap();let mut actual_buy=None;
    for t in 0..=end{
     let p=ledger.propose(offers[t]).unwrap();
     match p.decision{
      Decision::Direct=>assert_eq!(rt.mode(),HybridMode::Direct),
      Decision::FirstShared=>{
       assert!(actual_buy.is_none());assert_eq!(rt.mode(),HybridMode::Direct);
       let plan=tl.compile_at(t,suffix[t..].to_vec(),Strategy::Coordinate).unwrap();
       rt.enter_reduced(plan,HybridRetention::None).unwrap();
       actual_buy=Some(t);
      },
      Decision::ContinueShared=>assert_eq!(rt.mode(),HybridMode::Reduced),
     }
     assert_eq!(rt.observe(&obs).unwrap(),vec![x[3]]);
     if t<end{
      let u=q(((t+scenario)%5) as i128-2,8);
      rt.advance(&[u]).unwrap();
      let mut nx=vec![Rat::ZERO;M];
      for i in 0..M{
       nx[i]=add(add(times(q(3,2),x[i]),times(q(1,4),add(x[(i+M-1)%M],x[(i+1)%M]))),times(q(-1,1),old[i]));
      }
      nx[0]=add(nx[0],u);old=x;x=nx;
     }
     // Commit accounting only after the real transition and event succeeded.
     ledger=p.hypothetical_next;
     cases+=1;
    }
    let full: u64=offers[..=end].iter().map(|o|o.direct).sum();
    let shared: u64=offers[..=end].iter().map(|o|o.shared).sum();
    let offline=full.min(fixed+shared);
    assert!(offline<=ledger.modeled_spent()&&ledger.modeled_spent()<=(mtrust+1)*offline);
    if let Some(_t)=actual_buy{nbuy+=1;}
    else{never+=1;assert_eq!(ledger.modeled_spent(),full);}
   }
  }
  }}
  assert_eq!(cases,648);assert!(nbuy>0&&never>0);
  println!("gate actual hybrid oracle {cases} observations, {nbuy} shared sessions, {never} direct-only sessions");
 }
 #[test]
 fn cost_proposal_does_not_authorize_wrong_timeline(){
  let t=timeline();let foreign=timeline();let mut rt=HybridRuntime::start(t,&vec![Rat::ZERO;2*M]).unwrap();
  let ledger=CostLedger::new(FixedCosts{setup:0,exit_reserve:0,fixed_reservation:0},100,Prediction::Buy,2).unwrap();
  let p=ledger.propose(Offer{direct:10,shared:1,ongoing_reservation:0}).unwrap();assert_eq!(p.decision,Decision::FirstShared);
  let wrong=foreign.compile_at(0,vec![c();H+1],Strategy::Coordinate).unwrap();
  assert!(rt.enter_reduced(wrong,HybridRetention::None).is_err());
  assert_eq!(rt.mode(),HybridMode::Direct);assert_eq!(rt.time(),0);assert_eq!(ledger.modeled_spent(),0);
 }
}
