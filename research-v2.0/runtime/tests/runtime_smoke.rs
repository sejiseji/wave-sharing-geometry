use std::sync::Arc;
use wsg_dynamic_observation::{Rat,Matrix,Model,Timeline,ObservationPlan};
use wsg_dynamic_observation::runtime::{Runtime,Retention,Policy,SwitchOptions,SwitchRoute,RuntimeError};
fn q(n:i128)->Rat{Rat::new(n,1).unwrap()}
fn m(r:usize,c:usize,vals:&[i128])->Matrix{
    Matrix::new(r,c,vals.iter().copied().map(q).collect()).unwrap()
}
fn timeline()->Arc<Timeline>{
    let a=m(2,2,&[1,0,0,2]);let b=m(2,1,&[1,1]);
    Timeline::new(Model::new(vec![a;2],vec![b;2],vec![m(0,2,&[]);3]).unwrap())
}
fn p(t:&Arc<Timeline>,row:&[i128])->Arc<ObservationPlan>{
    t.compile(vec![m(row.len()/2,2,row);3]).unwrap()
}
fn opts(policy:Policy,tol:i128)->SwitchOptions{
    SwitchOptions{policy,tolerance:q(tol),max_work:u64::MAX}
}
#[test]fn approximate_future_and_transport_then_exact_replay(){
    let t=timeline();let first=p(&t,&[1,0]);let second=p(&t,&[0,1]);
    let mut r=Runtime::start(first,&[q(2),q(3)],Retention::Replay).unwrap();
    let prior=r.observe().unwrap();
    // At t=0 cap=3, at the future terminal t=2 cap=12.
    assert_eq!(r.switch(second.clone(),opts(Policy::ApproxOnly,11)),Err(RuntimeError::UncertifiedTolerance));
    assert_eq!(r.observe().unwrap(),prior);assert_eq!(r.generation(),0);
    let s=r.switch(second.clone(),opts(Policy::ApproxOnly,12)).unwrap();
    assert_eq!(s.route,SwitchRoute::ApproxRebind);assert!(!s.exact_state);
    assert_eq!(s.max_observation_error,q(12));assert_eq!(r.observe().unwrap().abs_error,[q(3)]);
    r.advance(&[q(1)]).unwrap();let o=r.observe().unwrap();
    assert_eq!(o.values,[q(1)]);assert_eq!(o.abs_error,[q(6)]);
    // Algebraically identical basis cannot silently reset inherited nonzero error.
    let s=r.switch(second.clone(),opts(Policy::RebindOnly,12)).unwrap();
    assert_eq!(s.route,SwitchRoute::BoundedRebind);assert!(!s.exact_state);
    assert_eq!(r.observe().unwrap(),o);assert_eq!(r.tolerance(),q(12));
    let before_gen=r.generation();
    assert_eq!(r.switch(second.clone(),opts(Policy::RebindOnly,5)),Err(RuntimeError::UncertifiedTolerance));
    assert_eq!(r.generation(),before_gen);
    // This trajectory retains exact full initial state and actual input, so restore.
    let s=r.switch(second,opts(Policy::DirectReplayOnly,0)).unwrap();
    assert_eq!(s.route,SwitchRoute::DirectReplay);assert!(s.exact_state);
    let obs=r.observe().unwrap();assert_eq!(obs.values,[q(7)]);assert_eq!(obs.abs_error,[q(0)]);
    r.advance(&[q(-2)]).unwrap();assert_eq!(r.observe().unwrap().values,[q(12)]);
}
#[test]fn forced_partial_and_direct_agree_on_moving_receiver(){
    let t=timeline();let first=p(&t,&[1,0]);let second=p(&t,&[0,1]);
    let mut r=Runtime::start(first.clone(),&[q(-4),q(7)],Retention::Replay).unwrap();
    r.advance(&[q(3)]).unwrap();r.advance(&[q(-2)]).unwrap();
    let s=r.switch(second.clone(),opts(Policy::PartialReplayOnly,0)).unwrap();
    assert_eq!(s.route,SwitchRoute::PartialReplay);
    let o=r.observe().unwrap();assert_eq!(o.values,[q(32)]);assert_eq!(o.abs_error,[q(0)]);
    let s=r.switch(second,opts(Policy::DirectReplayOnly,0)).unwrap();
    assert_eq!(s.route,SwitchRoute::DirectReplay);assert_eq!(r.observe().unwrap(),o);
    assert_eq!(r.advance(&[q(1)]),Err(RuntimeError::InvalidTime));
    assert_eq!(r.time(),2);
}
#[test]fn unsupported_routes_and_budget_and_context_are_atomic(){
    let t=timeline();let old=p(&t,&[1,0]);let new=p(&t,&[0,1]);let foreign=p(&timeline(),&[1,0]);
    let mut r=Runtime::start(old.clone(),&[q(2),q(3)],Retention::None).unwrap();
    let o=r.observe().unwrap();
    assert_eq!(r.switch(foreign,SwitchOptions::default()),Err(RuntimeError::WrongTimeline));
    assert_eq!(r.switch(new.clone(),opts(Policy::DirectReplayOnly,0)),Err(RuntimeError::NoReplaySource));
    assert_eq!(r.switch(new.clone(),opts(Policy::PartialReplayOnly,0)),Err(RuntimeError::NoReplaySource));
    assert_eq!(r.switch(new.clone(),opts(Policy::RebindOnly,0)),Err(RuntimeError::NeedsRecovery));
    assert_eq!(r.switch(new.clone(),opts(Policy::ApproxOnly,-1)),Err(RuntimeError::InvalidTolerance));
    assert_eq!(r.switch(new,SwitchOptions{max_work:0,..opts(Policy::ApproxOnly,12)}),Err(RuntimeError::WorkLimit));
    assert!(r.advance(&[]).is_err());
    assert_eq!(r.time(),0);assert_eq!(r.generation(),0);assert_eq!(r.observe().unwrap(),o);
    assert_eq!(r.retained_input_slots(),0);assert_eq!(r.retained_checkpoint_slots(),0);
    let s=r.switch(old,SwitchOptions::default()).unwrap();assert_eq!(s.route,SwitchRoute::ExactRebind);
}
#[test]fn checkpoint_only_has_no_unrecorded_input_fallback(){
    let t=timeline();let old=p(&t,&[1,0]);let new=p(&t,&[0,1]);
    let mut r=Runtime::start(old.clone(),&[q(2),q(3)],Retention::CheckpointOnly).unwrap();
    assert_eq!(r.retained_checkpoint_slots(),2);
    let s=r.switch(new.clone(),opts(Policy::PartialReplayOnly,0)).unwrap();
    assert!(s.exact_state);assert_eq!(r.observe().unwrap().values,[q(3)]);
    r.advance(&[q(4)]).unwrap();assert_eq!(r.retained_input_slots(),0);
    let g=r.generation();assert_eq!(r.refresh_checkpoint(),Err(RuntimeError::NoReplaySource));
    assert_eq!(r.switch(old,opts(Policy::DirectReplayOnly,0)),Err(RuntimeError::NoReplaySource));
    assert_eq!(r.generation(),g);assert_eq!(r.observe().unwrap().values,[q(10)]);
}
#[test]fn refresh_and_error_envelope_overflow_are_conservative(){
    let t=timeline();let old=p(&t,&[1,0]);let new=p(&t,&[0,1]);
    let mut r=Runtime::start(old,&[q(2),q(3)],Retention::Replay).unwrap();
    r.advance(&[q(2)]).unwrap();let g=r.generation();r.refresh_checkpoint().unwrap();
    assert_eq!(r.generation(),g+1);r.advance(&[q(-1)]).unwrap();
    assert!(r.switch(new,opts(Policy::PartialReplayOnly,0)).unwrap().exact_state);
    assert_eq!(r.observe().unwrap().values,[q(15)]);
    let none=p(&t,&[]);
    let mut rankzero=Runtime::start(none,&[q(0),q(1i128<<110)],Retention::Replay).unwrap();
    assert_eq!(rankzero.rank(),0);
    assert!(rankzero.advance(&[q(0)]).is_err()); // full magnitude envelope overflows, not reduced state
    assert_eq!((rankzero.time(),rankzero.generation(),rankzero.retained_input_slots()),(0,0,0));
}
#[test]
fn observation_arithmetic_unrepresentable_is_transactional(){
    let t=Timeline::new(Model::new(vec![],vec![],vec![m(0,1,&[])]).unwrap());
    let a=t.compile(vec![m(1,1,&[1])]).unwrap();let b=t.compile(vec![m(1,1,&[2])]).unwrap();
    let x=[q(1i128<<110)];
    assert!(Runtime::start(b.clone(),&x,Retention::None).is_err());
    let mut r=Runtime::start(a,&x,Retention::None).unwrap();
    assert!(r.switch(b,opts(Policy::RebindOnly,0)).is_err());
    assert_eq!(r.generation(),0);assert_eq!(r.observe().unwrap().values,x);
}
