use std::sync::Arc;
use wsg_dynamic_observation::{Matrix,Model,Timeline,Strategy,Rat,DynamicError,Error};
use wsg_dynamic_observation::runtime::{Retention,BoundIntent,BoundMode,RuntimeError,SwitchRoute};
use wsg_dynamic_observation::adaptive::*;
fn q(n:i128)->Rat{Rat::new(n,1).unwrap()}
fn matrix(r:usize,c:usize,a:&[i128])->Matrix{
 Matrix::new(r,c,a.iter().copied().map(q).collect()).unwrap()
}
fn identity(n:usize,h:usize)->Arc<Timeline>{
 let mut ident=vec![0;n*n];for i in 0..n{ident[i*n+i]=1}
 Timeline::new(Model::new(vec![matrix(n,n,&ident);h],vec![matrix(n,0,&[]);h],
                        vec![matrix(0,n,&[]);h+1]).unwrap())
}
fn observation(n:usize,h:usize,row:&[i128])->Vec<Matrix>{vec![matrix(row.len()/n,n,row);h+1]}
fn unit(n:usize,i:usize)->Vec<i128>{let mut row=vec![0;n];row[i]=1;row}
fn start_config(retention:Retention,intent:BoundIntent)->AdaptiveConfig{
 AdaptiveConfig{retention,bound_intent:intent,..AdaptiveConfig::default()}
}
fn exact(reuse:usize)->AdaptiveRequest{
 AdaptiveRequest{expected_reuse:reuse,..AdaptiveRequest::default()}
}
fn bounded(tol:i128)->AdaptiveRequest{
 AdaptiveRequest{accuracy:Accuracy::Bounded{tolerance:q(tol)},..AdaptiveRequest::default()}
}
fn state(r:&AdaptiveRuntime)->(usize,u64,usize,Strategy,BoundMode,Rat,usize,wsg_dynamic_observation::runtime::Observation){
 (r.time(),r.generation(),r.rank(),r.strategy(),r.bound_mode(),r.tolerance(),
 r.active_owned_plan_payload_bytes(),r.observe().unwrap())
}
fn owned(p:&wsg_dynamic_observation::ObservationPlan)->usize{
 let s=p.stats();
 p.observation_entries()*std::mem::size_of::<Rat>()+s.cert_payload_bytes+
 s.runtime_coeff_payload_bytes+s.initial_payload_bytes
}
#[test]
fn sparse_online_coordinate_cache_exact_keys(){
 let n=8;let h=3;let tl=identity(n,h);
 let row=unit(n,0);let other=unit(n,1);let x=(1..=n as i128).map(q).collect::<Vec<_>>();
 let (mut r,d)=AdaptiveRuntime::start(tl,observation(n,h,&row),&x,AdaptiveConfig::default(),1).unwrap();
 assert_eq!(d.preferred,Strategy::Coordinate);assert_eq!(d.chosen,Strategy::Coordinate);
 assert_eq!(d.reason,DecisionReason::SparseClosure);assert_eq!(r.bound_mode(),BoundMode::Disabled);
 assert_eq!(r.rank(),1);assert_eq!(r.retained_bound_slots(),0);
 assert_eq!(r.observe().unwrap().values,[q(1)]);
 r.advance(&[]).unwrap();
 let d=r.switch(observation(n,h-1,&other),exact(1)).unwrap();
 assert_eq!(d.chosen,Strategy::Coordinate);assert!(!d.cache_hit);
 assert!(matches!(d.switch.unwrap().route,SwitchRoute::DirectReplay|SwitchRoute::PartialReplay));
 assert_eq!(r.observe().unwrap().values,[q(2)]);
 let d=r.switch(observation(n,h-1,&other),exact(1)).unwrap();
 assert!(d.cache_hit);assert_eq!(d.switch.unwrap().route,SwitchRoute::ExactRebind);
 let mut doubled=other.clone();doubled[1]=2;
 let d=r.switch(observation(n,h-1,&doubled),exact(1)).unwrap();
 assert!(!d.cache_hit);assert_eq!(r.observe().unwrap().values,[q(4)]);
 r.advance(&[]).unwrap();
 let d=r.switch(observation(n,h-2,&doubled),exact(1)).unwrap();
 assert!(!d.cache_hit);assert_eq!(r.observe().unwrap().values,[q(4)]);
}
#[test]
fn dense_unknown_churn_full_and_repeated_mixed_rowspace(){
 let n=8;let h=3;let tl=identity(n,h);let row=vec![1;n];let x=vec![q(2);n];
 let (rt,d)=AdaptiveRuntime::start(tl.clone(),observation(n,h,&row),&x,AdaptiveConfig::default(),0).unwrap();
 assert_eq!(d.preferred,Strategy::Full);assert_eq!(d.chosen,Strategy::Full);
 assert_eq!(d.reason,DecisionReason::DenseOrLowReuse);assert_eq!(rt.rank(),n);
 let (mut r,d)=AdaptiveRuntime::start(tl,observation(n,h,&row),&x,
                     start_config(Retention::None,BoundIntent::ExactOnly),usize::MAX).unwrap();
 assert_eq!(d.preferred,Strategy::RowSpace);assert_eq!(d.chosen,Strategy::RowSpace);
 assert_eq!(d.reason,DecisionReason::RepeatedMixedRows);assert_eq!(r.rank(),1);
 assert_eq!(r.observe().unwrap().values,[q(16)]);
 // The same epoch+key was cached; low-reuse preference is Full structurally,
 // but a checked exact cached alternate avoids compiling a new plan.
 let d=r.switch(observation(n,h,&row),exact(1)).unwrap();
 assert_eq!(d.reason,DecisionReason::CachedLowReuse);assert!(d.cache_hit);
 // Scaled observation is different exact cache key but same row space.
 let twice=vec![2;n];let d=r.switch(observation(n,h,&twice),exact(1)).unwrap();
 assert_eq!(d.preferred,Strategy::Full);assert_eq!(d.chosen,Strategy::RowSpace);
 assert!(!d.cache_hit);assert_eq!(d.attempts.len(),3);
 assert!(d.attempts[..2].iter().all(|a| matches!(a.outcome,AttemptOutcome::ExecutionRejected(_))));
 assert_eq!(r.observe().unwrap().values,[q(32)]);
}
#[test]
fn unavailable_fallback_budget_bad_tolerance_and_input_are_atomic(){
 let n=8;let h=2;let tl=identity(n,h);let old=unit(n,0);let target=unit(n,1);
 let (mut r,_)=AdaptiveRuntime::start(tl,observation(n,h,&old),&vec![q(3);n],
                   start_config(Retention::None,BoundIntent::ExactOnly),1).unwrap();
 let before=state(&r);
 let e=r.switch(observation(n,h,&target),exact(usize::MAX)).unwrap_err();
 assert!(matches!(e,AdaptiveError::NoSafePlan{attempts,..} if attempts.len()==3));
 assert_eq!(state(&r),before);
 // Bounded request alone does not promote Disabled into approximate mode.
 assert!(r.switch(observation(n,h,&target),bounded(9)).is_err());
 assert_eq!(state(&r),before);
 let cache_before=r.cache_stats();
 assert_eq!(r.switch(observation(n,h,&old),bounded(-1)),Err(AdaptiveError::InvalidRequest(RuntimeError::InvalidTolerance)));
 assert_eq!(r.cache_stats(),cache_before);
 let e=r.switch(observation(n,h-1,&target),exact(1)).unwrap_err();
 assert_eq!(e,AdaptiveError::Estimate(DynamicError::Computation(Error::Shape)));
 assert!(r.advance(&[q(1)]).is_err());assert_eq!(state(&r),before);
 let e=r.switch(observation(n,h,&old),AdaptiveRequest{max_work:0,..exact(1)}).unwrap_err();
 assert!(matches!(e,AdaptiveError::NoSafePlan{..}));assert_eq!(state(&r),before);
 assert!(r.change_bound_intent(BoundIntent::FrequentApprox).is_err());
 assert_eq!(r.config().bound_intent,BoundIntent::ExactOnly);assert_eq!(state(&r),before);
}
#[test]
fn explicit_approx_permission_and_no_silent_error_reset(){
 let n=8;let h=2;let tl=identity(n,h);let old=unit(n,0);let target=unit(n,1);
 let (mut r,_)=AdaptiveRuntime::start(tl,observation(n,h,&old),&vec![q(5);n],
                 start_config(Retention::None,BoundIntent::FrequentApprox),1).unwrap();
 assert_eq!(r.bound_mode(),BoundMode::Eager);
 let before=state(&r);assert!(r.switch(observation(n,h,&target),exact(usize::MAX)).is_err());
 assert_eq!(state(&r),before);
 let d=r.switch(observation(n,h,&target),bounded(6)).unwrap();
 let sr=d.switch.unwrap();assert_eq!(sr.route,SwitchRoute::ApproxRebind);assert!(!sr.exact_state);
 let o=r.observe().unwrap();assert_eq!(o.abs_error,[q(5)]);
 let generation=r.generation();r.change_bound_intent(BoundIntent::ExactOnly).unwrap();
 assert_eq!(r.generation(),generation+1);assert_eq!(r.bound_mode(),BoundMode::Disabled);
 assert_eq!(r.observe().unwrap(),o);assert_eq!(r.retained_bound_slots(),0);
 let before=state(&r);
 assert!(r.switch(observation(n,h,&target),exact(1)).is_err());assert_eq!(state(&r),before);
 // Explicit bounded rebind of already-certified error needs no new envelope.
 let d=r.switch(observation(n,h,&target),bounded(6)).unwrap();
 assert_eq!(d.switch.unwrap().route,SwitchRoute::BoundedRebind);assert_eq!(r.observe().unwrap(),o);
 r.advance(&[]).unwrap();
 assert_eq!(r.observe().unwrap(),o);
}
#[test]
fn rare_bound_mode_reconstruction_and_no_cache_authority(){
 let n=8;let h=2;let tl=identity(n,h);let old=unit(n,0);let target=unit(n,1);
 let (mut r,_)=AdaptiveRuntime::start(tl,observation(n,h,&old),&vec![q(7);n],
      AdaptiveConfig{cache_capacity:1,..start_config(Retention::Replay,BoundIntent::RareApprox)},1).unwrap();
 assert_eq!(r.bound_mode(),BoundMode::Lazy);assert!(r.can_reconstruct_bound());assert_eq!(r.retained_bound_slots(),0);
 r.advance(&[]).unwrap();
 let d=r.switch(observation(n,h-1,&target),exact(0)).unwrap();assert!(d.switch.unwrap().exact_state);
 assert_eq!(r.observe().unwrap().values,[q(7)]);
 assert_eq!(r.cache_stats().entries,1);
 let g=r.generation();r.change_bound_intent(BoundIntent::FrequentApprox).unwrap();
 assert_eq!(r.generation(),g+1);assert_eq!(r.retained_bound_slots(),n);
 let before=state(&r);r.clear_cache();assert_eq!(r.cache_stats().entries,0);
 assert_eq!(state(&r),before);
}
#[test]
fn logical_payload_budget_rejects_and_falls_back_without_claiming_rss(){
 let n=8;let h=2;let tl=identity(n,h);let row=vec![1;n];let x=vec![q(3);n];
 let rs=tl.compile_at(0,observation(n,h,&row),Strategy::RowSpace).unwrap();
 let co=tl.compile_at(0,observation(n,h,&row),Strategy::Coordinate).unwrap();
 let full=tl.compile_at(0,observation(n,h,&row),Strategy::Full).unwrap();
 let cap=owned(&rs);assert!(cap<owned(&co)&&cap<owned(&full));
 let (r,d)=AdaptiveRuntime::start(tl.clone(),observation(n,h,&row),&x,
    AdaptiveConfig{max_owned_plan_payload_bytes:cap,..AdaptiveConfig::default()},1).unwrap();
 assert_eq!(d.preferred,Strategy::Full);assert_eq!(d.chosen,Strategy::RowSpace);
 assert_eq!(d.attempts.len(),3);assert!(matches!(d.attempts[0].outcome,AttemptOutcome::PayloadRejected{..}));
 assert_eq!(r.active_owned_plan_payload_bytes(),cap);assert_eq!(r.observe().unwrap().values,[q(24)]);
 let e=AdaptiveRuntime::start(tl.clone(),observation(n,h,&row),&x,
   AdaptiveConfig{max_owned_plan_payload_bytes:0,..AdaptiveConfig::default()},1).unwrap_err();
 assert!(matches!(e,AdaptiveError::NoSafePlan{attempts,..} if attempts.iter().all(|a|matches!(a.outcome,AttemptOutcome::PayloadRejected{..}))));
 let e=AdaptiveRuntime::start(tl,observation(n,h,&row),&x,
   AdaptiveConfig{cache_capacity:65,..AdaptiveConfig::default()},1).unwrap_err();
 assert_eq!(e,AdaptiveError::Configuration(Error::SizeLimit));
}
#[test]
fn numerical_rowspace_compile_rejected_coordinate_fallback(){
 let n=8;let tl=identity(n,0);let mut row=vec![q(1);n];row[0]=q(1i128<<100);
 let c=vec![Matrix::new(1,n,row).unwrap()];
 assert_eq!(tl.compile_at(0,c.clone(),Strategy::RowSpace).unwrap_err(),
    DynamicError::Computation(Error::DenominatorLimit));
 let mut x=vec![q(1);n];x[0]=q(0);
 let (r,d)=AdaptiveRuntime::start(tl,c,&x,AdaptiveConfig::default(),8).unwrap();
 assert_eq!(d.preferred,Strategy::RowSpace);assert_eq!(d.chosen,Strategy::Coordinate);
 assert!(matches!(d.attempts[0].outcome,AttemptOutcome::CompileRejected(_)));
 assert_eq!(r.observe().unwrap().values,[q(7)]);assert_eq!(r.observe().unwrap().abs_error,[q(0)]);
}
