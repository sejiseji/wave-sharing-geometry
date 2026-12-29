use wsg_predictive_exact::*;
fn q(x:i128)->Rat{Rat::new(x,1).unwrap()}
fn run(budget:u64)->PredictiveExact {
 let a=Matrix::new(2,2,vec![q(1),q(0),q(0),q(1)]).unwrap();
 let b=Matrix::new(2,1,vec![q(1),q(0)]).unwrap();
 let c=Matrix::new(1,2,vec![q(1),q(0)]).unwrap();
 let r=GuardedRolling::start(vec![a],vec![b],vec![2,2],vec![vec![c.clone()],vec![c]],&[q(5),q(2)],Limits{max_logical_slots:16,max_replay_steps:2,max_replay_scalar_ops:1000}).unwrap();
 PredictiveExact::start(r,FixedCosts{setup:4,exit_reserve:3,fixed_reservation:2},Prediction::Buy,2,budget,Strategy::Coordinate,HybridRetention::Replay).unwrap()
}
#[test]
fn fixed_and_ongoing_reservation_budget_boundary() {
 let offer=Offer{direct:10,shared:2,ongoing_reservation:1};
 for budget in [14,15]{
  let mut r=run(budget);let a=r.select(0,offer).unwrap();assert_eq!(a.admitted_mode,HybridMode::Reduced);assert_eq!(a.charge,12);
  assert_eq!(r.reveal(0,0).unwrap(),vec![q(5)]);r.advance(&[q(3)]).unwrap();
  let before=r.receipt().unwrap();assert_eq!(r.modeled_admission_total(),12);
  if budget==15{
   let s=r.select(1,offer).unwrap();assert_eq!(s.charge,3);assert_eq!(s.admission_total,15);
   assert_eq!(r.reveal(1,0).unwrap(),vec![q(8)]);
  }else{
   assert!(r.select(1,offer).is_err());assert_eq!(r.receipt().unwrap(),before);assert_eq!(r.modeled_admission_total(),12);assert!(r.last_admission().is_none());assert!(!r.restricted_scope_active());
  }
 }
}
