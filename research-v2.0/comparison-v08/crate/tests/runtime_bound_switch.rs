use std::sync::Arc;
use wsg_dynamic_observation::{Rat,Matrix,Model,Timeline,ObservationPlan};
use wsg_dynamic_observation::runtime::{Runtime,BoundMode,BoundIntent,Retention,Policy,SwitchOptions,RuntimeError,Observation,SwitchRoute};
fn q(n:i128)->Rat{Rat::new(n,1).unwrap()}
fn m(r:usize,c:usize,vals:&[i128])->Matrix{Matrix::new(r,c,vals.iter().copied().map(q).collect()).unwrap()}
fn timeline()->Arc<Timeline>{
    Timeline::new(Model::new(vec![m(2,2,&[1,0,0,2]);2],
        vec![m(2,2,&[1,-1,-1,1]);2],vec![m(0,2,&[]);3]).unwrap())
}
fn p(t:&Arc<Timeline>,row:&[i128])->Arc<ObservationPlan>{
    t.compile(vec![m(row.len()/2,2,row);3]).unwrap()
}
fn opts(policy:Policy,tol:i128)->SwitchOptions{
    SwitchOptions{policy,tolerance:q(tol),max_work:u64::MAX}
}
fn observed_state(r:&Runtime)->(usize,usize,usize,usize,Rat,Observation){
    (r.time(),r.rank(),r.retained_input_slots(),r.retained_checkpoint_slots(),
        r.tolerance(),r.observe().unwrap())
}
fn snapshot(r:&Runtime)->(u64,BoundMode,usize,(usize,usize,usize,usize,Rat,Observation)){
    (r.generation(),r.bound_mode(),r.retained_bound_slots(),observed_state(r))
}
#[test]
fn all_six_transitions_preserve_inherited_coordinate_error_and_provenance(){
    let t=timeline();let old=p(&t,&[1,0]);let new=p(&t,&[0,1]);
    let mut r=Runtime::start(old,&[q(2),q(3)],Retention::Replay).unwrap();
    assert!(!r.switch(new.clone(),opts(Policy::ApproxOnly,12)).unwrap().exact_state);
    assert_eq!(r.observe().unwrap().abs_error,[q(3)]);
    // Every unordered pair, both directions; no state/history mutation.
    for mode in [BoundMode::Lazy,BoundMode::Disabled,BoundMode::Lazy,BoundMode::Eager,BoundMode::Disabled,BoundMode::Eager]{
        let before=observed_state(&r);let g=r.generation();
        r.change_bound_mode(mode).unwrap();
        assert_eq!(r.bound_mode(),mode);assert_eq!(r.generation(),g+1);
        assert_eq!(observed_state(&r),before);assert!(r.has_replay_source());
        assert_eq!(r.retained_bound_slots(),if mode==BoundMode::Eager{2}else{0});
        let before=snapshot(&r);r.change_bound_mode(mode).unwrap();assert_eq!(snapshot(&r),before);
    }
    // Drop the full bound with nonzero inherited error, then evolve.
    r.change_bound_mode(BoundMode::Disabled).unwrap();
    r.advance(&[q(4),q(4)]).unwrap();
    assert_eq!(r.observe().unwrap().abs_error,[q(6)]);
    let before=snapshot(&r);
    assert_eq!(r.switch(new.clone(),opts(Policy::RebindOnly,0)),Err(RuntimeError::UncertifiedTolerance));
    assert_eq!(snapshot(&r),before);
    r.change_bound_mode(BoundMode::Eager).unwrap(); // derived from true source
    assert_eq!(observed_state(&r),before.3);
    let report=r.switch(new.clone(),opts(Policy::RebindOnly,12)).unwrap();
    assert!(matches!(report.route,SwitchRoute::BoundedRebind));
    assert!(!report.exact_state);assert_eq!(r.observe().unwrap().abs_error,[q(6)]);
    let exact=r.switch(new,opts(Policy::DirectReplayOnly,0)).unwrap();
    assert!(exact.exact_state);assert_eq!(r.observe().unwrap().values,[q(6)]);
    assert_eq!(r.observe().unwrap().abs_error,[Rat::ZERO]);
}
#[test]
fn discarded_envelope_without_source_cannot_be_promoted(){
    let t=timeline();let old=p(&t,&[1,0]);let new=p(&t,&[0,1]);
    let mut r=Runtime::start(old.clone(),&[q(2),q(3)],Retention::None).unwrap();
    assert!(!r.has_replay_source());assert!(!r.can_reconstruct_bound());
    r.change_bound_mode(BoundMode::Lazy).unwrap();
    let before=snapshot(&r);
    assert_eq!(r.change_bound_mode(BoundMode::Eager),Err(RuntimeError::NoReplaySource));
    assert_eq!(snapshot(&r),before);
    assert_eq!(r.switch(new.clone(),opts(Policy::ApproxOnly,100)),Err(RuntimeError::NoReplaySource));
    assert_eq!(snapshot(&r),before);
    r.change_bound_mode(BoundMode::Disabled).unwrap();
    r.advance(&[q(4),q(4)]).unwrap();
    let before=snapshot(&r);
    assert_eq!(r.change_bound_mode(BoundMode::Eager),Err(RuntimeError::NoReplaySource));
    assert_eq!(snapshot(&r),before);
    assert_eq!(r.switch(new,opts(Policy::ApproxOnly,100)),Err(RuntimeError::BoundsUnavailable));
}
#[test]
fn checkpoint_only_can_promote_at_checkpoint_but_not_after_unrecorded_input(){
    let t=timeline();let old=p(&t,&[1,0]);
    let mut r=Runtime::start_with_bound_mode(old,&[q(2),q(3)],Retention::CheckpointOnly,BoundMode::Disabled).unwrap();
    assert!(r.can_reconstruct_bound());
    r.change_bound_mode(BoundMode::Eager).unwrap(); assert_eq!(r.retained_bound_slots(),2);
    r.advance(&[q(4),q(4)]).unwrap();
    assert!(!r.can_reconstruct_bound());
    // Existing eager bound remains valid, but loss is irreversible here.
    r.change_bound_mode(BoundMode::Lazy).unwrap();let before=snapshot(&r);
    assert_eq!(r.change_bound_mode(BoundMode::Eager),Err(RuntimeError::NoReplaySource));
    assert_eq!(snapshot(&r),before);
    r.change_bound_mode(BoundMode::Disabled).unwrap();
}
#[test]
fn present_source_does_not_promise_reconstruction_arithmetic(){
    let t=timeline();let old=p(&t,&[1,0]);
    let mut r=Runtime::start_with_bound_mode(old,&[q(2),q(1i128<<110)],Retention::Replay,BoundMode::Disabled).unwrap();
    r.advance(&[q(0),q(0)]).unwrap();
    assert!(r.has_replay_source());assert!(r.can_reconstruct_bound());
    let before=snapshot(&r);
    assert!(matches!(r.change_bound_mode(BoundMode::Eager),Err(RuntimeError::Computation(_))));
    assert_eq!(snapshot(&r),before);
    r.change_bound_mode(BoundMode::Lazy).unwrap();
    assert_eq!(r.observe().unwrap().values,[q(2)]);
    let before=snapshot(&r);
    assert!(matches!(r.change_bound_mode(BoundMode::Eager),Err(RuntimeError::Computation(_))));
    assert_eq!(snapshot(&r),before);
}
#[test]
fn promotion_uses_current_checkpoint_and_signed_actual_input_not_stale_bound(){
    let t=timeline();let old=p(&t,&[1,0]);let new=p(&t,&[0,1]);
    let mut r=Runtime::start(old.clone(),&[q(2),q(3)],Retention::Replay).unwrap();
    r.change_bound_mode(BoundMode::Disabled).unwrap();
    r.advance(&[q(4),q(4)]).unwrap(); // signed B u cancels exactly
    r.change_bound_mode(BoundMode::Lazy).unwrap();
    r.change_bound_mode(BoundMode::Eager).unwrap(); // x2 bound=6; stale x2=3 is wrong
    let before=snapshot(&r);
    assert_eq!(r.switch(new.clone(),opts(Policy::ApproxOnly,11)),Err(RuntimeError::UncertifiedTolerance));
    assert_eq!(snapshot(&r),before);
    let report=r.switch(new,opts(Policy::ApproxOnly,12)).unwrap();
    assert_eq!(report.max_observation_error,q(12));assert_eq!(r.observe().unwrap().abs_error,[q(6)]);
    // A refreshed current checkpoint may genuinely tighten the new envelope.
    let mut r=Runtime::start_with_bound_mode(old,&[q(2),q(3)],Retention::Replay,BoundMode::Disabled).unwrap();
    r.advance(&[q(7),q(1)]).unwrap(); // true x2=0, but propagated cap=12
    r.refresh_checkpoint().unwrap();
    let new=p(&t,&[0,1]);
    r.change_bound_mode(BoundMode::Eager).unwrap();
    assert!(r.switch(new,opts(Policy::ApproxOnly,0)).unwrap().exact_state);
    assert_eq!(r.observe().unwrap().values,[Rat::ZERO]);
}
#[test]
fn intent_recommendation_merely_selects_maintenance_policy(){
    let t=timeline();let old=p(&t,&[1,0]);let new=p(&t,&[0,1]);
    for (intent,retention,mode) in [
        (BoundIntent::ExactOnly,Retention::None,BoundMode::Disabled),
        (BoundIntent::ExactOnly,Retention::Replay,BoundMode::Disabled),
        (BoundIntent::RareApprox,Retention::Replay,BoundMode::Lazy),
        (BoundIntent::RareApprox,Retention::None,BoundMode::Eager),
        (BoundIntent::RareApprox,Retention::CheckpointOnly,BoundMode::Eager),
        (BoundIntent::FrequentApprox,Retention::Replay,BoundMode::Eager),
        (BoundIntent::FrequentApprox,Retention::None,BoundMode::Eager),
    ]{
        assert_eq!(intent.recommended_mode(retention),mode);
        let mut r=Runtime::start_with_bound_intent(old.clone(),&[q(2),q(3)],retention,intent).unwrap();
        assert_eq!(r.bound_mode(),mode);
        r.advance(&[q(4),q(4)]).unwrap();
        let before=snapshot(&r);
        // No intent can bypass guarantee: 11 is insufficient, and disabled
        // modes reject approximation for lack of envelope.
        let result=r.switch(new.clone(),opts(Policy::ApproxOnly,11));
        assert!(result.is_err());assert_eq!(snapshot(&r),before);
        if mode!=BoundMode::Disabled{assert!(r.switch(new.clone(),opts(Policy::ApproxOnly,12)).is_ok())}
    }
}
#[test]
fn empty_state_envelope_mode_is_distinct_from_absence(){
    let t=Timeline::new(Model::new(vec![],vec![],vec![m(0,0,&[])]).unwrap());
    let p=t.compile(vec![m(0,0,&[])]).unwrap();
    let mut r=Runtime::start_with_bound_mode(p.clone(),&[],Retention::Replay,BoundMode::Disabled).unwrap();
    r.change_bound_mode(BoundMode::Eager).unwrap();
    assert_eq!(r.retained_bound_slots(),0);assert_eq!(r.bound_mode(),BoundMode::Eager);
    assert!(r.switch(p,opts(Policy::ApproxOnly,0)).unwrap().exact_state);
}
