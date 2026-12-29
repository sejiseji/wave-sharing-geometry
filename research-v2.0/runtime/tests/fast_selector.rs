use std::sync::Arc;
use wsg_dynamic_observation::{Rat,Matrix,Model,Timeline,ObservationPlan};
use wsg_dynamic_observation::runtime::{Runtime,Retention,Policy,SwitchOptions,SwitchRoute,RuntimeError};
fn q(n:i128)->Rat { Rat::new(n,1).unwrap() }
fn mat(r:usize,c:usize,vals:&[i128])->Matrix { Matrix::new(r,c,vals.iter().copied().map(q).collect()).unwrap() }
fn opts(policy:Policy)->SwitchOptions{SwitchOptions{policy,tolerance:Rat::ZERO,max_work:u64::MAX}}
fn tline(n:usize,h:usize)->Arc<Timeline>{
    let mut a=vec![0;n*n];for i in 0..n{a[i*n+i]=1}
    Timeline::new(Model::new(vec![mat(n,n,&a);h],vec![mat(n,0,&[]);h],vec![mat(0,n,&[]);h+1]).unwrap())
}
fn plan(t:&Arc<Timeline>,n:usize,h:usize,row:&[i128])->Arc<ObservationPlan>{
    t.compile(vec![mat(row.len()/n,n,row);h+1]).unwrap()
}
#[test] fn identity_same_arc_and_distinct_equal_basis(){
    let t=tline(2,2);
    let a=plan(&t,2,2,&[1,0]);
    let b=plan(&t,2,2,&[3,0]);
    let mut r=Runtime::start(a.clone(),&[q(7),q(5)],Retention::None).unwrap();
    let s=r.switch(a.clone(),opts(Policy::FastExact)).unwrap();
    assert_eq!(s.route,SwitchRoute::ExactRebind);assert!(s.exact_state);
    assert_eq!(s.work,4);assert_eq!(r.observe().unwrap().values,[q(7)]);
    let s=r.switch(b,opts(Policy::FastExact)).unwrap();
    assert_eq!(s.route,SwitchRoute::ExactRebind);assert!(s.exact_state);
    assert_eq!(s.work,6);assert_eq!(r.observe().unwrap().values,[q(21)]);
    r.advance(&[]).unwrap();
    assert_eq!(r.observe().unwrap().values,[q(21)]);
    assert_eq!(r.observe().unwrap().abs_error,[q(0)]);
    assert_eq!(r.generation(),3);
}
#[test] fn exact_factor_preference_is_non_optimal_and_bounded_budget_fallback(){
    let t=tline(4,1);
    let a=plan(&t,4,1,&[1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1]);
    let b=plan(&t,4,1,&[1,1,0,0]);
    let new=||Runtime::start(a.clone(),&[q(1),q(2),q(3),q(4)],Retention::Replay).unwrap();
    let mut fast=new();
    let sf=fast.switch(b.clone(),opts(Policy::FastExact)).unwrap();
    assert_eq!(sf.route,SwitchRoute::ExactRebind);assert_eq!(fast.observe().unwrap().values,[q(3)]);
    let mut auto=new();
    let sa=auto.switch(b.clone(),opts(Policy::AutoExact)).unwrap();
    assert!(sa.work<sf.work,"strict benchmark counterexample: auto={sa:?}, fast={sf:?}");
    assert_ne!(sa.route,SwitchRoute::ExactRebind);
    assert_eq!(auto.observe().unwrap(),fast.observe().unwrap());
    let mut bounded=new();
    let sb=bounded.switch(b,SwitchOptions{max_work:sa.work,..opts(Policy::FastExact)}).unwrap();
    assert_eq!(sb.route,sa.route);assert_eq!(sb.work,sa.work);assert_eq!(bounded.observe().unwrap(),auto.observe().unwrap());
}
#[test] fn incompatible_replays_only_when_real_source_available(){
    let t=tline(2,2);let a=plan(&t,2,2,&[1,0]);let b=plan(&t,2,2,&[0,1]);
    let mut r=Runtime::start(a.clone(),&[q(3),q(5)],Retention::Replay).unwrap();
    r.advance(&[]).unwrap();
    let s=r.switch(b.clone(),opts(Policy::FastExact)).unwrap();
    assert!(matches!(s.route,SwitchRoute::DirectReplay|SwitchRoute::PartialReplay));
    assert_eq!(r.observe().unwrap().values,[q(5)]);
    let mut r=Runtime::start(a,&[q(3),q(5)],Retention::None).unwrap();
    let prior=r.observe().unwrap();
    assert!(r.switch(b,opts(Policy::FastExact)).is_err());
    assert_eq!(r.observe().unwrap(),prior);assert_eq!(r.generation(),0);
}
#[test] fn nonzero_error_cannot_be_certified_as_exact_identity(){
    let t=tline(2,2);let a=plan(&t,2,2,&[1,0]);let b=plan(&t,2,2,&[0,1]);
    let mut r=Runtime::start(a.clone(),&[q(3),q(5)],Retention::None).unwrap();
    r.switch(b.clone(),SwitchOptions{policy:Policy::ApproxOnly,tolerance:q(9),max_work:u64::MAX}).unwrap();
    let prior=r.observe().unwrap();
    assert_eq!(prior.abs_error,[q(5)]);
    assert!(r.switch(b.clone(),opts(Policy::FastExact)).is_err());
    assert_eq!(r.observe().unwrap(),prior);assert_eq!(r.generation(),1);
    let mut r=Runtime::start(a,&[q(3),q(5)],Retention::Replay).unwrap();
    r.switch(b.clone(),SwitchOptions{policy:Policy::ApproxOnly,tolerance:q(9),max_work:u64::MAX}).unwrap();
    let s=r.switch(b,opts(Policy::FastExact)).unwrap();
    assert!(matches!(s.route,SwitchRoute::PartialReplay|SwitchRoute::DirectReplay));
    assert_eq!(r.observe().unwrap().values,[q(5)]);assert_eq!(r.observe().unwrap().abs_error,[q(0)]);
}
#[test] fn zero_rank_budget_preflight_and_foreign_timeline(){
    let t=tline(2,2);let a=plan(&t,2,2,&[]);
    let mut r=Runtime::start(a.clone(),&[q(3),q(5)],Retention::None).unwrap();
    let s=r.switch(a,SwitchOptions{max_work:0,..opts(Policy::FastExact)}).unwrap();
    assert!(s.exact_state);assert_eq!(s.route,SwitchRoute::ExactRebind);assert_eq!(s.work,0);
    let foreign=plan(&tline(2,2),2,2,&[]);
    assert_eq!(r.switch(foreign,opts(Policy::FastExact)),Err(RuntimeError::WrongTimeline));
    let t=tline(1,0);let a=plan(&t,1,0,&[1]);let b=plan(&t,1,0,&[2]);
    let x=[q(1i128<<110)];let mut r=Runtime::start(a,&x,Retention::None).unwrap();
    assert!(r.switch(b,opts(Policy::FastExact)).is_err());assert_eq!(r.generation(),0);
    assert_eq!(r.observe().unwrap().values,x);
}
