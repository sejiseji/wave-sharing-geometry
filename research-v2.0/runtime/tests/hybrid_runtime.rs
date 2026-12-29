use std::sync::Arc;
use wsg_dynamic_observation::{Matrix,Model,Timeline,Rat,Strategy,Error};
use wsg_dynamic_observation::hybrid::*;

fn q(n:i128)->Rat{Rat::new(n,1).unwrap()}
fn m(r:usize,c:usize,v:&[i128])->Matrix{Matrix::new(r,c,v.iter().map(|&n|q(n)).collect()).unwrap()}
fn timeline(h:usize)->Arc<Timeline>{
    Timeline::new(Model::new(vec![m(2,2,&[1,0,0,2]);h],
        vec![m(2,1,&[1,1]);h],vec![m(0,2,&[]);h+1]).unwrap())
}
fn c(i:usize)->Matrix{if i==0 {m(1,2,&[1,0])}else{m(1,2,&[0,1])}}
fn plan(t:&Arc<Timeline>,at:usize,mat:Matrix,s:Strategy)->Arc<wsg_dynamic_observation::ObservationPlan>{
    t.compile_at(at,vec![mat;t.horizon()-at+1],s).unwrap()
}
#[test]
fn direct_observation_is_current_arbitrary_and_no_history(){
    let t=timeline(3);let mut s=HybridRuntime::start(t,&[q(2),q(3)]).unwrap();
    assert_eq!(s.mode(),HybridMode::Direct);assert!(s.active_plan().is_none());
    assert_eq!(s.observe(&c(0)).unwrap(),vec![q(2)]);
    assert_eq!(s.observe(&c(1)).unwrap(),vec![q(3)]);
    s.advance(&[q(4)]).unwrap();
    assert_eq!(s.observe(&m(1,2,&[2,3])).unwrap(),vec![q(42)]);
    assert_eq!(s.logical_slots(),2);assert_eq!(s.retained_input_slots(),0);
    assert_eq!(s.enter_direct().unwrap().route,HybridRoute::AlreadyDirect);
    assert_eq!(s.generation(),0);
}
#[test]
fn current_epoch_checkpoint_actual_segment_and_recovery_compaction(){
    let t=timeline(5);let mut s=HybridRuntime::start(t.clone(),&[q(2),q(3)]).unwrap();
    s.advance(&[q(4)]).unwrap();s.advance(&[q(1)]).unwrap(); // x=[7,21]
    let a=plan(&t,2,c(0),Strategy::Coordinate);
    let b=plan(&t,3,c(1),Strategy::RowSpace);
    assert_eq!(s.enter_reduced(a,HybridRetention::Replay).unwrap().route,HybridRoute::Project);
    assert_eq!(s.logical_slots(),3);
    s.advance(&[q(-2)]).unwrap(); // x=[5,40]
    assert_eq!(s.observe(&c(0)).unwrap(),vec![q(5)]);
    assert_eq!(s.retained_input_slots(),1);
    assert_eq!(s.observe(&c(1)),Err(HybridError::ContractMismatch));
    let sw=s.enter_reduced(b,HybridRetention::Replay).unwrap();
    assert_eq!(sw.route,HybridRoute::ReplayProject);assert_eq!(sw.replay_steps,1);
    assert_eq!(s.observe(&c(1)).unwrap(),vec![q(40)]);
    assert_eq!(s.retained_input_slots(),0);
    s.advance(&[q(3)]).unwrap(); // x=[8,83]
    let sw=s.enter_direct().unwrap();assert_eq!(sw.route,HybridRoute::ReplayRecovery);
    assert_eq!(sw.replay_steps,1);assert_eq!(s.logical_slots(),2);
    assert_eq!(s.observe(&m(2,2,&[1,0,0,1])).unwrap(),vec![q(8),q(83)]);
}
#[test]
fn no_source_refusal_then_exact_rebind_cannot_invent_source(){
    let t=timeline(3);let mut s=HybridRuntime::start(t.clone(),&[q(2),q(3)]).unwrap();
    let a=plan(&t,0,c(0),Strategy::RowSpace);
    let b=plan(&t,0,c(1),Strategy::Coordinate);
    let same=plan(&t,0,m(1,2,&[2,0]),Strategy::RowSpace);
    s.enter_reduced(a.clone(),HybridRetention::None).unwrap();
    s.advance(&[q(1)]).unwrap();
    let old_gen=s.generation();
    assert_eq!(s.enter_direct(),Err(HybridError::NeedsRecovery));
    assert_eq!(s.enter_reduced(b,HybridRetention::None),Err(HybridError::NeedsRecovery));
    assert_eq!(s.enter_reduced(same.clone(),HybridRetention::Replay),Err(HybridError::NeedsRecovery));
    assert_eq!(s.generation(),old_gen);assert_eq!(s.time(),1);
    assert!(Arc::ptr_eq(s.active_plan().unwrap(),&a));
    let sw=s.enter_reduced(same,HybridRetention::None).unwrap();
    assert_eq!(sw.route,HybridRoute::ExactRebind);
    assert_eq!(s.observe(&m(1,2,&[2,0])).unwrap(),vec![q(6)]);
    assert_eq!(s.enter_direct(),Err(HybridError::NeedsRecovery));
}
#[test]
fn full_rank_recovery_without_source_and_explicit_drop(){
    let t=timeline(3);let mut s=HybridRuntime::start(t.clone(),&[q(2),q(3)]).unwrap();
    let full=plan(&t,0,c(0),Strategy::Full);
    s.enter_reduced(full,HybridRetention::None).unwrap();
    s.advance(&[q(1)]).unwrap();
    assert_eq!(s.enter_direct().unwrap().route,HybridRoute::FullRankRecovery);
    assert_eq!(s.observe(&c(1)).unwrap(),vec![q(7)]);
    let a=plan(&t,1,c(0),Strategy::Coordinate);
    s.enter_reduced(a.clone(),HybridRetention::Replay).unwrap();
    s.advance(&[q(1)]).unwrap();
    s.enter_reduced(a,HybridRetention::None).unwrap();
    assert!(!s.has_replay_source());assert_eq!(s.enter_direct(),Err(HybridError::NeedsRecovery));
}
#[test]
fn full_rank_to_replay_reduction_preserves_source(){
    let t=timeline(3);let mut s=HybridRuntime::start(t.clone(),&[q(2),q(3)]).unwrap();
    s.enter_reduced(plan(&t,0,c(0),Strategy::Full),HybridRetention::None).unwrap();
    s.advance(&[q(1)]).unwrap();
    s.enter_reduced(plan(&t,1,c(0),Strategy::Coordinate),HybridRetention::Replay).unwrap();
    assert!(s.has_replay_source());assert_eq!(s.retained_input_slots(),0);
    s.advance(&[q(2)]).unwrap();
    assert_eq!(s.enter_direct().unwrap().replay_steps,1);
    assert_eq!(s.observe(&c(1)).unwrap(),vec![q(16)]);
}
#[test]
fn cross_timeline_early_and_invalid_shapes_atomic(){
    let t=timeline(2);let other=timeline(2);
    assert!(matches!(HybridRuntime::start(t.clone(),&[]),Err(HybridError::Computation(Error::Shape))));
    let mut s=HybridRuntime::start(t.clone(),&[q(2),q(3)]).unwrap();
    assert_eq!(s.enter_reduced(plan(&other,0,c(0),Strategy::Full),HybridRetention::None),Err(HybridError::WrongTimeline));
    assert_eq!(s.enter_reduced(plan(&t,1,c(0),Strategy::Full),HybridRetention::None),Err(HybridError::InvalidTime));
    assert_eq!(s.observe(&m(1,1,&[1])),Err(HybridError::Computation(Error::Shape)));
    assert_eq!(s.advance(&[]),Err(HybridError::Computation(Error::Shape)));
    assert_eq!(s.time(),0);assert_eq!(s.generation(),0);
    s.advance(&[q(0)]).unwrap();s.advance(&[q(0)]).unwrap();
    assert_eq!(s.advance(&[q(0)]),Err(HybridError::InvalidTime));
}
#[test]
fn zero_dimensions_and_terminal_contract(){
    let t=Timeline::new(Model::new(vec![m(0,1,&[])],vec![m(0,0,&[])],vec![m(0,1,&[]),m(0,0,&[])]).unwrap());
    let mut s=HybridRuntime::start(t.clone(),&[q(9)]).unwrap();
    s.advance(&[]).unwrap();
    let p=t.compile_at(1,vec![m(2,0,&[])],Strategy::RowSpace).unwrap();
    s.enter_reduced(p,HybridRetention::None).unwrap();
    assert_eq!(s.observe(&m(2,0,&[])).unwrap(),vec![q(0),q(0)]);
    assert_eq!(s.enter_direct().unwrap().route,HybridRoute::FullRankRecovery);
    assert_eq!(s.logical_slots(),0);
}
#[test]
fn arithmetic_errors_atomic_during_projection_direct_and_reduced(){
    let limit=1i128<<110;
    let t=timeline(2);
    let mut s=HybridRuntime::start(t.clone(),&[q(limit),q(1)]).unwrap();
    let bad=plan(&t,0,m(1,2,&[2,0]),Strategy::Coordinate);
    assert_eq!(s.enter_reduced(bad,HybridRetention::Replay),Err(HybridError::Computation(Error::NumeratorLimit)));
    assert_eq!(s.observe(&m(1,2,&[2,0])),Err(HybridError::Computation(Error::NumeratorLimit)));
    assert_eq!(s.advance(&[q(1)]),Err(HybridError::Computation(Error::NumeratorLimit)));
    assert_eq!(s.time(),0);assert_eq!(s.generation(),0);assert_eq!(s.mode(),HybridMode::Direct);
    let p=t.compile_at(0,vec![c(0),m(1,2,&[2,0]),c(0)],Strategy::Coordinate).unwrap();
    s.enter_reduced(p,HybridRetention::Replay).unwrap();
    assert_eq!(s.advance(&[q(0)]),Err(HybridError::Computation(Error::NumeratorLimit)));
    assert_eq!(s.time(),0);assert_eq!(s.retained_input_slots(),0);assert_eq!(s.observe(&c(0)).unwrap(),vec![q(limit)]);
}
#[test]
fn replay_numeric_failure_atomic_hidden_divergence(){
    let t=timeline(2);
    let mut s=HybridRuntime::start(t.clone(),&[q(1),q(1i128<<110)]).unwrap();
    s.enter_reduced(plan(&t,0,c(0),Strategy::Coordinate),HybridRetention::Replay).unwrap();
    s.advance(&[q(0)]).unwrap(); // hidden physical coordinate exceeds checked Rat
    assert_eq!(s.observe(&c(0)).unwrap(),vec![q(1)]);
    let gen=s.generation();
    assert_eq!(s.enter_direct(),Err(HybridError::Computation(Error::NumeratorLimit)));
    assert_eq!(s.generation(),gen);assert_eq!(s.time(),1);
    assert_eq!(s.retained_input_slots(),1);assert!(s.has_replay_source());
}
