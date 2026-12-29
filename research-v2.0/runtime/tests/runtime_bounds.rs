use std::sync::Arc;
use wsg_dynamic_observation::{Rat,Matrix,Model,Timeline,ObservationPlan};
use wsg_dynamic_observation::runtime::{Runtime,BoundMode,Retention,Policy,SwitchOptions,SwitchRoute,RuntimeError,Observation};
fn q(n:i128)->Rat{Rat::new(n,1).unwrap()}
fn m(r:usize,c:usize,vals:&[i128])->Matrix{Matrix::new(r,c,vals.iter().copied().map(q).collect()).unwrap()}
fn timeline()->Arc<Timeline>{
    // Known actual input B u uses signed cancellation, not |B| |u|.
    // |x_0|=[2,3], inputs [4,4] give Bu=[0,0], |x_1|<=[2,6].
    Timeline::new(Model::new(vec![m(2,2,&[1,0,0,2]);2],
        vec![m(2,2,&[1,-1,-1,1]);2],vec![m(0,2,&[]);3]).unwrap())
}
fn p(t:&Arc<Timeline>,row:&[i128])->Arc<ObservationPlan>{
    t.compile(vec![m(row.len()/2,2,row);3]).unwrap()
}
fn opts(policy:Policy,tol:i128)->SwitchOptions{
    SwitchOptions{policy,tolerance:q(tol),max_work:u64::MAX}
}
fn snapshot(r:&Runtime)->(usize,u64,usize,usize,usize,Rat,Observation){
    (r.time(),r.generation(),r.retained_input_slots(),r.retained_checkpoint_slots(),
        r.retained_bound_slots(),r.tolerance(),r.observe().unwrap())
}
#[test]
fn eager_and_lazy_approximation_same_unrefreshed_trajectory(){
    let t=timeline();let old=p(&t,&[1,0]);let new=p(&t,&[0,1]);
    let mut eager=Runtime::start(old.clone(),&[q(2),q(3)],Retention::Replay).unwrap();
    let mut lazy=Runtime::start_with_bound_mode(old,&[q(2),q(3)],Retention::Replay,BoundMode::Lazy).unwrap();
    assert_eq!(eager.bound_mode(),BoundMode::Eager);
    assert_eq!(lazy.bound_mode(),BoundMode::Lazy);
    assert_eq!(eager.retained_bound_slots(),2);assert_eq!(lazy.retained_bound_slots(),0);
    for r in [&mut eager,&mut lazy]{r.advance(&[q(4),q(4)]).unwrap();}
    let eager_before=snapshot(&eager);let lazy_before=snapshot(&lazy);
    for r in [&mut eager,&mut lazy]{
        // Current error=6; future doubled cap=12, so reject 11.
        assert_eq!(r.switch(new.clone(),opts(Policy::ApproxOnly,11)),Err(RuntimeError::UncertifiedTolerance));
    }
    assert_eq!(snapshot(&eager),eager_before);assert_eq!(snapshot(&lazy),lazy_before);
    let e=eager.switch(new.clone(),opts(Policy::ApproxOnly,12)).unwrap();
    let l=lazy.switch(new.clone(),opts(Policy::ApproxOnly,12)).unwrap();
    assert!(l.work>e.work,"lazy replay preparation is separately charged");
    assert_eq!(l.max_observation_error,e.max_observation_error);
    assert_eq!(eager.observe().unwrap(),lazy.observe().unwrap());
    assert_eq!(lazy.observe().unwrap().abs_error,[q(6)]);
    assert_eq!(lazy.retained_bound_slots(),0);
    for r in [&mut eager,&mut lazy]{
        let o=r.observe().unwrap();
        let report=r.switch(new.clone(),opts(Policy::RebindOnly,12)).unwrap();
        assert_eq!(report.route,SwitchRoute::BoundedRebind);
        assert!(!report.exact_state);assert_eq!(r.observe().unwrap(),o);
        r.advance(&[q(1),q(1)]).unwrap();
    }
    assert_eq!(eager.observe().unwrap(),lazy.observe().unwrap());
    assert_eq!(lazy.observe().unwrap().abs_error,[q(12)]);
    let l=lazy.switch(new,opts(Policy::PartialReplayOnly,0)).unwrap();
    assert!(l.exact_state);assert_eq!(lazy.observe().unwrap().abs_error,[Rat::ZERO]);
    assert_eq!(lazy.observe().unwrap().values,[q(12)]);
}
#[test]
fn disabled_and_missing_sources_never_assume_zero(){
    let t=timeline();let old=p(&t,&[1,0]);let new=p(&t,&[0,1]);
    for (mode,retention,expected) in [
        (BoundMode::Disabled,Retention::Replay,RuntimeError::BoundsUnavailable),
        (BoundMode::Disabled,Retention::None,RuntimeError::BoundsUnavailable),
        (BoundMode::Lazy,Retention::None,RuntimeError::NoReplaySource),
        (BoundMode::Lazy,Retention::CheckpointOnly,RuntimeError::NoReplaySource),
    ]{
        let mut r=Runtime::start_with_bound_mode(old.clone(),&[q(2),q(3)],retention,mode).unwrap();
        r.advance(&[q(4),q(4)]).unwrap();
        let before=snapshot(&r);
        assert_eq!(r.switch(new.clone(),opts(Policy::ApproxOnly,1000)),Err(expected));
        assert_eq!(snapshot(&r),before);
        let identity=r.switch(old.clone(),opts(Policy::RebindOnly,0)).unwrap();
        assert!(identity.exact_state);
        assert_eq!(r.retained_bound_slots(),0);
    }
    // With a legitimate retained exact source, Disabled still admits an exact path.
    let mut r=Runtime::start_with_bound_mode(old,&[q(2),q(3)],Retention::Replay,BoundMode::Disabled).unwrap();
    r.advance(&[q(4),q(4)]).unwrap();
    assert!(r.switch(new,SwitchOptions::default()).unwrap().exact_state);
    assert_eq!(r.observe().unwrap().values,[q(6)]);
}
#[test]
fn lazy_checkpoint_only_approx_at_origin_and_nonzero_error_transport_after_loss(){
    let t=timeline();let old=p(&t,&[1,0]);let new=p(&t,&[0,1]);
    let mut r=Runtime::start_with_bound_mode(old.clone(),&[q(2),q(3)],Retention::CheckpointOnly,BoundMode::Lazy).unwrap();
    let first=r.switch(new.clone(),opts(Policy::ApproxOnly,12)).unwrap();
    assert!(!first.exact_state);assert_eq!(r.observe().unwrap().abs_error,[q(3)]);
    r.advance(&[q(4),q(4)]).unwrap();
    let before=snapshot(&r);
    assert_eq!(r.switch(old,opts(Policy::ApproxOnly,1000)),Err(RuntimeError::NoReplaySource));
    assert_eq!(snapshot(&r),before);
    // No full bound now, but already certified coordinate errors remain valid.
    assert_eq!(r.switch(new.clone(),opts(Policy::RebindOnly,12)).unwrap().route,SwitchRoute::BoundedRebind);
    assert_eq!(r.observe().unwrap().abs_error,[q(6)]);
    assert_eq!(r.switch(new,opts(Policy::RebindOnly,0)),Err(RuntimeError::UncertifiedTolerance));
    assert_eq!(r.observe().unwrap().abs_error,[q(6)]);
}
#[test]
fn unobserved_overflow_does_not_block_exact_only_and_later_approx_fails_atomic(){
    let t=timeline();let old=p(&t,&[1,0]);let new=p(&t,&[0,1]);
    let initial=[q(2),q(1i128<<110)];
    let mut eager=Runtime::start(old.clone(),&initial,Retention::Replay).unwrap();
    let before=snapshot(&eager);
    assert!(eager.advance(&[q(0),q(0)]).is_err());
    assert_eq!(snapshot(&eager),before);
    for mode in [BoundMode::Disabled,BoundMode::Lazy]{
        let mut r=Runtime::start_with_bound_mode(old.clone(),&initial,Retention::Replay,mode).unwrap();
        // Hidden x2 magnitude grows beyond numeric storage; observed x1 does not.
        r.advance(&[q(0),q(0)]).unwrap();
        assert_eq!(r.observe().unwrap().values,[q(2)]);
        let before=snapshot(&r);
        let err=r.switch(new.clone(),opts(Policy::ApproxOnly,1000)).unwrap_err();
        if mode==BoundMode::Disabled{assert_eq!(err,RuntimeError::BoundsUnavailable)}
        else{assert!(matches!(err,RuntimeError::Computation(_)))}
        assert_eq!(snapshot(&r),before);
        assert!(r.switch(old.clone(),opts(Policy::RebindOnly,0)).unwrap().exact_state);
        assert_eq!(r.observe().unwrap().abs_error,[Rat::ZERO]);
    }
}
#[test]
fn refreshed_checkpoint_bound_is_current_not_stale(){
    let t=timeline();let old=p(&t,&[1,0]);let new=p(&t,&[0,1]);
    let mut r=Runtime::start_with_bound_mode(old,&[q(2),q(3)],Retention::Replay,BoundMode::Lazy).unwrap();
    r.advance(&[q(7),q(1)]).unwrap(); // true x1=8,x2=0; old lazy bound x2=12
    assert_eq!(r.switch(new.clone(),opts(Policy::ApproxOnly,0)),Err(RuntimeError::UncertifiedTolerance));
    r.refresh_checkpoint().unwrap(); // trusted exact current state; x2 proven zero
    let report=r.switch(new,opts(Policy::ApproxOnly,0)).unwrap();
    assert!(report.exact_state);
    assert_eq!(r.observe().unwrap().values,[Rat::ZERO]);
    assert_eq!(r.observe().unwrap().abs_error,[Rat::ZERO]);
    assert_eq!(r.retained_bound_slots(),0);
}
#[test]
fn zero_error_optimization_preserves_observation_preflight(){
    let t=Timeline::new(Model::new(vec![m(1,1,&[2])],vec![m(1,0,&[])],
        vec![m(0,1,&[]);2]).unwrap());
    let plan=t.compile(vec![m(1,1,&[1]);2]).unwrap();
    let mut r=Runtime::start_with_bound_mode(plan,&[q(1i128<<110)],Retention::Replay,BoundMode::Disabled).unwrap();
    let before=snapshot(&r);
    assert!(r.advance(&[]).is_err());
    assert_eq!(snapshot(&r),before);
    let t=Timeline::new(Model::new(vec![m(1,1,&[1])],vec![m(1,0,&[])],
        vec![m(0,1,&[]);2]).unwrap());
    let plan=t.compile(vec![m(1,1,&[1]),m(1,1,&[2])]).unwrap();
    let mut r=Runtime::start_with_bound_mode(plan,&[q(1i128<<110)],Retention::Replay,BoundMode::Disabled).unwrap();
    let before=snapshot(&r);
    // Reduced coordinate itself still representable; output 2x overflows.
    assert!(r.advance(&[]).is_err());assert_eq!(snapshot(&r),before);
}
