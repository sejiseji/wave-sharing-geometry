use std::sync::Arc;
use wsg_dynamic_observation::{Rat,Matrix,Model,Timeline,Strategy};
use wsg_dynamic_observation::runtime::{Retention,BoundMode,RuntimeError,SwitchRoute};
use wsg_dynamic_observation::bounded_rolling::{
 BoundedFamily,BoundedRolling,Replacement,RollingError,GuardedApproval,GuardedError,
};
fn q(n:i128)->Rat{Rat::new(n,1).unwrap()}
fn m(values:&[i128])->Matrix{Matrix::new(values.len()/2,2,values.iter().copied().map(q).collect()).unwrap()}
fn t()->Arc<Timeline>{Timeline::new(Model::new(
 vec![m(&[1,0,0,2]);2],vec![m(&[1,-1,-1,1]);2],vec![m(&[]);3]).unwrap())}
fn f(t:&Arc<Timeline>,at:usize,rows:&[i128])->Arc<BoundedFamily>{
    BoundedFamily::compile(t,at,vec![vec![m(rows)];3-at],Strategy::RowSpace).unwrap()
}
fn snapshot(r:&BoundedRolling)->(usize,u64,usize,Rat,Option<usize>,bool,usize,usize,usize){
 (r.time(),r.generation(),r.rank(),r.tolerance(),r.revealed(),r.has_replay_source(),
 r.retained_bound_slots(),r.retained_checkpoint_slots(),r.retained_input_slots())
}
fn bounded(tolerance:i128,reserve:i128)->GuardedApproval{
 GuardedApproval::Bounded{tolerance:q(tolerance),reserve:q(reserve),exact_max_work:u64::MAX,approx_max_work:u64::MAX}
}
#[test]
fn explicit_margin_rejects_and_approves_only_certified_suffix(){
 let t=t();let mut r=BoundedRolling::start(f(&t,0,&[1,0]),&[q(2),q(3)],Retention::None,BoundMode::Eager).unwrap();
 r.reveal(0,0).unwrap();r.advance(&[q(4),q(4)]).unwrap();
 let before=snapshot(&r);let target=f(&t,1,&[0,1,0,2]);
 assert!(matches!(r.guarded_replace(target.clone(),GuardedApproval::ExactOnly{exact_max_work:u64::MAX}),Err(GuardedError::Rejected(_))));
 assert_eq!(snapshot(&r),before);
 // Cap 23 falls below true certification requirement 24.
 assert!(matches!(r.guarded_replace(target.clone(),bounded(25,2)),Err(GuardedError::BothRejected{approximate:RollingError::Runtime(RuntimeError::UncertifiedTolerance),..})));
 assert_eq!(snapshot(&r),before);
 let report=r.guarded_replace(target,bounded(25,1)).unwrap();
 assert_eq!(report.approved_cap,Some(q(24)));assert!(report.exact_rejection.is_some());
 assert_eq!(report.report.route,SwitchRoute::ApproxRebind);assert_eq!(r.tolerance(),q(24));
 let o=r.reveal(1,0).unwrap();assert_eq!(o.values,[q(0),q(0)]);assert_eq!(o.abs_error,[q(6),q(12)]);
}

#[test]
fn exact_first_recovers_and_invalid_reserve_never_commits(){
 let t=t();let mut r=BoundedRolling::start(f(&t,0,&[1,0]),&[q(2),q(3)],Retention::Replay,BoundMode::Lazy).unwrap();
 let target=f(&t,0,&[0,1]);let before=snapshot(&r);
 for a in [bounded(1,2),bounded(1,-1),bounded(-1,0)]{
  assert_eq!(r.guarded_replace(target.clone(),a),Err(GuardedError::InvalidReserve));assert_eq!(snapshot(&r),before);
 }
 let a=GuardedApproval::Bounded{tolerance:Rat::new(1,1i128<<62).unwrap(),
 reserve:Rat::new(1,(1i128<<62)-1).unwrap(),exact_max_work:u64::MAX,approx_max_work:u64::MAX};
 assert!(r.guarded_replace(target.clone(),a).is_err());assert_eq!(snapshot(&r),before);
 let rep=r.guarded_replace(target,bounded(1,1)).unwrap();
 assert!(rep.report.exact_state);assert_eq!(rep.approved_cap,Some(Rat::ZERO));assert_eq!(rep.exact_rejection,None);
 assert_eq!(r.tolerance(),Rat::ZERO);assert_eq!(r.reveal(0,0).unwrap().values,[q(3)]);
}

#[test]
fn recover_current_uses_actual_source_and_preserves_family(){
 let t=t();let mut r=BoundedRolling::start(f(&t,0,&[1,0]),&[q(2),q(3)],Retention::Replay,BoundMode::Lazy).unwrap();
 r.replace_family(f(&t,0,&[0,1]),Replacement::ApproveApprox{tolerance:q(12),max_work:u64::MAX}).unwrap();
 r.reveal(0,0).unwrap();r.advance(&[q(4),q(4)]).unwrap();
 let before=snapshot(&r);
 assert_eq!(r.recover_exact_current(0,u64::MAX),Err(RollingError::InvalidEpoch));
 assert!(r.recover_exact_current(1,0).is_err());assert_eq!(snapshot(&r),before);
 let rep=r.recover_exact_current(1,u64::MAX).unwrap();
 assert_eq!(rep.route,SwitchRoute::DirectReplay);assert!(rep.exact_state);
 assert_eq!(r.candidate_count(),1);assert_eq!(r.tolerance(),Rat::ZERO);
 let o=r.reveal(1,0).unwrap();assert_eq!(o.values,[q(6)]);assert_eq!(o.abs_error,[Rat::ZERO]);
 assert_eq!(r.recover_exact_current(1,u64::MAX),Err(RollingError::AlreadyRevealed));
}

#[test]
fn no_source_and_hidden_overflow_reject_atomic_replay(){
 let t=t();
 let mut r=BoundedRolling::start(f(&t,0,&[1,0]),&[q(2),q(3)],Retention::CheckpointOnly,BoundMode::Lazy).unwrap();
 r.replace_family(f(&t,0,&[0,1]),Replacement::ApproveApprox{tolerance:q(12),max_work:u64::MAX}).unwrap();
 r.reveal(0,0).unwrap();r.advance(&[q(4),q(4)]).unwrap();
 let before=snapshot(&r);assert_eq!(r.recover_exact_current(1,u64::MAX),Err(RollingError::Runtime(RuntimeError::NoReplaySource)));
 assert_eq!(snapshot(&r),before);assert_eq!(r.reveal(1,0).unwrap().abs_error,[q(6)]);
 let mut r=BoundedRolling::start(f(&t,0,&[1,0]),&[q(2),q(1i128<<110)],Retention::Replay,BoundMode::Disabled).unwrap();
 r.reveal(0,0).unwrap(); r.advance(&[q(0),q(0)]).unwrap();
 assert!(r.has_replay_source()); // structural availability is not arithmetic success.
 let before=snapshot(&r);assert!(matches!(r.recover_exact_current(1,u64::MAX),Err(RollingError::Runtime(RuntimeError::Computation(_)))));
 assert_eq!(snapshot(&r),before);assert_eq!(r.reveal(1,0).unwrap().values,[q(2)]);
}

#[test]
fn two_budget_attempts_failure_and_explicit_bounded_retry(){
 let t=t();let mut r=BoundedRolling::start(f(&t,0,&[1,0]),&[q(2),q(3)],Retention::Replay,BoundMode::Eager).unwrap();
 let target=f(&t,0,&[0,1]);let before=snapshot(&r);
 let a=GuardedApproval::Bounded{tolerance:q(13),reserve:q(1),exact_max_work:0,approx_max_work:0};
 assert!(matches!(r.guarded_replace(target.clone(),a),Err(GuardedError::BothRejected{..})));assert_eq!(snapshot(&r),before);
 let a=GuardedApproval::Bounded{tolerance:q(13),reserve:q(1),exact_max_work:0,approx_max_work:u64::MAX};
 let rep=r.guarded_replace(target,a).unwrap();
 assert_eq!(rep.report.route,SwitchRoute::ApproxRebind);assert!(rep.exact_rejection.is_some());
 assert_eq!(r.tolerance(),q(12));assert_eq!(r.reveal(0,0).unwrap().abs_error,[q(3)]);
}

#[test]
fn guard_rejects_structural_mismatch_before_any_retry(){
 let t=t();let other=crate::t();
 let mut r=BoundedRolling::start(f(&t,0,&[1,0]),&[q(2),q(3)],Retention::Replay,BoundMode::Eager).unwrap();
 let before=snapshot(&r);
 assert_eq!(r.guarded_replace(f(&other,0,&[0,1]),bounded(100,0)),Err(GuardedError::Rejected(RollingError::WrongTimeline)));
 assert_eq!(r.guarded_replace(f(&t,1,&[0,1]),bounded(100,0)),Err(GuardedError::Rejected(RollingError::InvalidEpoch)));
 assert_eq!(snapshot(&r),before);
 let o=r.reveal(0,0).unwrap();let before=snapshot(&r);
 assert_eq!(r.guarded_replace(f(&t,0,&[0,1]),bounded(100,0)),Err(GuardedError::Rejected(RollingError::AlreadyRevealed)));
 assert_eq!(snapshot(&r),before);assert_eq!(r.reveal(0,0).unwrap(),o);
}
