use wsg_predictive_exact::*;
fn q(n:i128)->Rat{Rat::new(n,1).unwrap()}
fn m(r:usize,c:usize,v:&[i128])->Matrix{Matrix::new(r,c,v.iter().map(|&x|q(x)).collect()).unwrap()}
fn lim(slots:u64,steps:u64)->Limits{Limits{max_logical_slots:slots,max_replay_steps:steps,max_replay_scalar_ops:100_000}}
fn make(l:Limits,h:usize,hidden:i128)->GuardedRolling{
 GuardedRolling::start(vec![m(2,2,&[1,0,0,2]);h],vec![m(2,1,&[1,0]);h],vec![2;h+1],
 vec![vec![m(1,2,&[1,0]),m(0,2,&[])];h+1],&[q(3),q(hidden)],l).unwrap()
}
fn f(k:u64)->FixedCosts{FixedCosts{setup:k,exit_reserve:0,fixed_reservation:0}}
fn o(d:u64,s:u64)->Offer{Offer{direct:d,shared:s,ongoing_reservation:0}}
fn start(l:Limits,k:u64,p:Prediction,m:u64,b:u64)->PredictiveExact{
 PredictiveExact::start(make(l,4,2),f(k),p,m,b,Strategy::Coordinate,HybridRetention::Replay).unwrap()
}
#[test]
fn exhaustive_actual_admission_and_offline_oracle(){
 let mut count=0;
 for code in 0..6usize.pow(4){
   let mut x=code;
   let mut rates=Vec::new();for _ in 0..4{let i=x%6;x/=6;rates.push(o((i/3+i%3) as u64,(i/3) as u64));}
   for k in [0,1,5,9]{for trust in [1,2,4]{for pred in [Prediction::Buy,Prediction::Rent]{
      let mut r=start(lim(100,10),k,pred,trust,10_000);
      let mut modeled_total=0;
      let mut rented=0;
      let mut bought=false;
      let tau=match pred{Prediction::Buy=>(k+trust-1)/trust,Prediction::Rent=>k*trust};
      let mut truth=3;
      for (at,&offer) in rates.iter().enumerate(){
         let delta=offer.direct-offer.shared;
         let (mode,charge)=if bought{(HybridMode::Reduced,offer.shared)}
         else if rented+delta>=tau{bought=true;(HybridMode::Reduced,k+offer.shared)}
         else{rented+=delta;(HybridMode::Direct,offer.direct)};
         let s=r.select(at,offer).unwrap();
         modeled_total+=charge;
         assert_eq!((s.admitted_mode,s.charge,s.admission_total),(mode,charge,modeled_total));
         assert_eq!(r.receipt().unwrap().mode,mode);assert!(r.restricted_scope_active());
         assert_eq!(r.select(at,offer),Err(AutoError::Phase));
         assert_eq!(r.modeled_admission_total(),modeled_total);
         let id=at%2;
         let expected=if id==0{vec![q(truth)]}else{vec![]};
         assert_eq!(r.reveal(at,id).unwrap(),expected);
         assert_eq!(r.reveal(at,id).unwrap(),expected);
         assert_eq!(r.modeled_admission_total(),modeled_total);
         r.advance(&[q(2)]).unwrap();truth+=2;
      }
      let direct:u64=rates.iter().map(|v|v.direct).sum();
      let opt=(0..rates.len()).map(|j|rates[..j].iter().map(|v|v.direct).sum::<u64>()+k+rates[j..].iter().map(|v|v.shared).sum::<u64>()).fold(direct,u64::min);
      assert!(modeled_total>=opt && modeled_total<=(trust+1)*opt);
      let saving:u64=rates.iter().map(|v|v.direct-v.shared).sum();
      if (saving>=k)==(pred==Prediction::Buy){assert!(trust*modeled_total<=(trust+1)*opt)}
      count+=1;
   }}}
 }
 assert_eq!(count,31_104);
}
#[test]
fn wrong_epoch_duplicate_and_recovery_admission_history(){
 let mut r=start(lim(100,0),0,Prediction::Buy,1,100);
 assert_eq!(r.select(1,o(10,1)),Err(AutoError::WrongEpoch));assert_eq!(r.modeled_admission_total(),0);
 let s=r.select(0,o(10,1)).unwrap();
 assert_eq!(s.admitted_mode,HybridMode::Reduced);assert_eq!(s.charge,1);
 assert!(r.advance(&[q(1)]).is_err());assert_eq!(r.last_admission(),Some(s));
 r.reveal(0,0).unwrap();assert!(r.advance(&[q(1)]).is_err());
 r.recover_current().unwrap();assert_eq!(r.receipt().unwrap().mode,HybridMode::Direct);assert!(!r.restricted_scope_active());
 // Admission record still has its historic attributes: not live status.
 assert_eq!(r.last_admission(),Some(s));assert_eq!(r.modeled_admission_total(),1);
 r.advance(&[q(1)]).unwrap();assert_eq!(r.last_admission(),None);
 assert_eq!(r.select(1,o(10,1)).unwrap().admitted_mode,HybridMode::Direct);assert_eq!(r.modeled_admission_total(),11);
}
#[test]
fn scope_leak_failed_purchase_then_unaffordable_direct(){
 let mut r=start(lim(2,10),10,Prediction::Buy,1,11);
 // Actual reduction is refused because checkpoint+rank needs 3 slots.
 // Purchase charge 11 fits, direct fallback charge 100 does not.
 let before=r.receipt().unwrap();
 assert!(r.select(0,o(100,1)).is_err());assert_eq!(r.receipt().unwrap(),before);
 assert_eq!(r.modeled_admission_total(),0);assert_eq!(r.last_admission(),None);
 // Expected monotone scope invalidation stated in module docs.
 assert!(!r.restricted_scope_active(),"failed shared admission left competitive scope active");
}
#[test]
fn scope_leak_negative_saving_fallback_budget(){
 let mut r=start(lim(100,10),0,Prediction::Buy,1,5);
 r.select(0,o(10,1)).unwrap();r.reveal(0,0).unwrap();r.advance(&[q(0)]).unwrap();
 let before=r.receipt().unwrap();
 assert!(r.select(1,o(10,11)).is_err());assert_eq!(r.receipt().unwrap(),before);assert_eq!(r.modeled_admission_total(),1);
 assert!(!r.restricted_scope_active(),"negative-saving refusal left competitive scope active");
}
#[test]
fn scope_leak_budget_and_failed_recovery(){
 let mut r=start(lim(100,10),1,Prediction::Buy,1,1);
 assert!(r.select(0,o(10,1)).is_err());assert_eq!(r.modeled_admission_total(),0);
 assert!(!r.restricted_scope_active(),"unaffordable ledger proposal left competitive scope active");
}
#[test]
fn scope_leak_actual_recovery_arithmetic(){
 let run=make(lim(100,10),2,1i128<<110);
 let mut r=PredictiveExact::start(run,f(0),Prediction::Buy,1,100,Strategy::Coordinate,HybridRetention::Replay).unwrap();
 r.select(0,o(10,1)).unwrap();r.reveal(0,0).unwrap();r.advance(&[q(0)]).unwrap();
 let before=r.receipt().unwrap();assert!(r.recover_current().is_err());assert_eq!(r.receipt().unwrap(),before);
 assert!(!r.restricted_scope_active(),"failed native recovery contradicts feasibility assumption");
}
#[test]
fn negative_saving_successful_reversal_and_retry_scope_monotone(){
 let mut r=start(lim(100,10),0,Prediction::Buy,1,100);
 r.select(0,o(10,1)).unwrap();r.reveal(0,0).unwrap();r.advance(&[q(2)]).unwrap();
 let s=r.select(1,o(3,4)).unwrap();assert_eq!(s.admitted_mode,HybridMode::Direct);
 assert_eq!(s.charge,3);assert_eq!(s.admission_total,4);assert!(!s.scope_active_at_admission);
 assert!(!r.restricted_scope_active());assert_eq!(r.reveal(1,0).unwrap(),vec![q(5)]);
 r.advance(&[q(1)]).unwrap();
 let s=r.select(2,o(10,0)).unwrap();assert_eq!(s.admitted_mode,HybridMode::Direct);
 assert_eq!(s.charge,10);assert_eq!(s.admission_total,14);assert!(!s.scope_active_at_admission);
}
#[test]
fn actual_reveal_refusal_and_accounting_overflow(){
 let mut r=start(lim(100,10),0,Prediction::Buy,1,u64::MAX);
 let s=r.select(0,o(1,0)).unwrap();assert_eq!(s.charge,0);
 let before=r.receipt().unwrap();assert!(r.reveal(0,9).is_err());
 assert_eq!(r.receipt().unwrap(),before);assert_eq!(r.last_admission(),Some(s));
 assert!(!r.restricted_scope_active());r.reveal(0,0).unwrap();r.advance(&[q(1)]).unwrap();
 let s=r.select(1,o(u64::MAX,0)).unwrap();assert_eq!(s.admitted_mode,HybridMode::Direct);
 assert_eq!(r.modeled_admission_total(),u64::MAX);r.reveal(1,0).unwrap();r.advance(&[q(0)]).unwrap();
 let before=r.receipt().unwrap();assert_eq!(r.select(2,o(1,0)),Err(AutoError::Overflow));
 assert_eq!(r.receipt().unwrap(),before);assert_eq!(r.modeled_admission_total(),u64::MAX);assert_eq!(r.last_admission(),None);
}
