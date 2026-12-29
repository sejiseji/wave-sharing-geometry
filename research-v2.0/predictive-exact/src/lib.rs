//! Restricted online cost choice connected to an actual resource-guarded run.
//! Charges are declared modeled admission charges, never measured compute cost.
//! Once admission fails or recovery/negative savings requires reversal, the
//! one-purchase competitive statement is permanently out of scope.
pub use wsg_guarded_rolling::{GuardedRolling,GuardedError,HybridMode,HybridRetention,HybridSwitch,Strategy,Receipt,Matrix,Rat,Limits};
pub use pmws022_cost_gate::{CostLedger,FixedCosts,Offer,Prediction};
use pmws022_cost_gate::{Decision,Error as CostError};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AutoError{Cost(CostError),Run(GuardedError),Phase,WrongEpoch,Overflow,Budget}
impl From<GuardedError> for AutoError{fn from(e:GuardedError)->Self{Self::Run(e)}}
impl From<CostError> for AutoError{fn from(e:CostError)->Self{Self::Cost(e)}}
pub type Result<T>=std::result::Result<T,AutoError>;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Selection{
 pub epoch:usize,pub admitted_mode:HybridMode,pub charge:u64,pub admission_total:u64,
 pub scope_active_at_admission:bool,pub shared_admission_refusal:Option<GuardedError>,
}
pub struct PredictiveExact{
 run:GuardedRolling,ledger:CostLedger,active:bool,budget:u64,spent:u64,
 strategy:Strategy,retention:HybridRetention,selected:Option<Selection>,
}
impl PredictiveExact{
 pub fn start(run:GuardedRolling,fixed:FixedCosts,prediction:Prediction,trust:u64,budget:u64,
    strategy:Strategy,retention:HybridRetention)->Result<Self>{
   let r=run.receipt()?;
   if r.epoch!=0||r.mode!=HybridMode::Direct||run.revealed_candidate().is_some(){return Err(AutoError::Phase)}
   let ledger=CostLedger::new(fixed,budget,prediction,trust)?;
   Ok(Self{run,ledger,active:true,budget,spent:0,strategy,retention,selected:None})
 }
 pub fn receipt(&self)->Result<Receipt>{Ok(self.run.receipt()?)}
 pub fn modeled_admission_total(&self)->u64{self.spent}
 /// No observed invalidator so far. This flag does not certify
 /// feasibility of unattempted counterfactual routes or the competitive ratio.
 pub fn restricted_scope_active(&self)->bool{self.active}
 /// Historical current-event admission, not current mode/scope. See receipt and restricted_scope_active.
 pub fn last_admission(&self)->Option<Selection>{self.selected}
 fn charge_total(&self,charge:u64)->Result<u64>{
   let total=self.spent.checked_add(charge).ok_or(AutoError::Overflow)?;
   if total>self.budget{return Err(AutoError::Budget)} Ok(total)
 }
 /// The decision and any actual mode change precede reveal. A charge is
 /// committed only once admission succeeded, regardless of later query success.
 /// An unaffordable proposal is not permission to run.
 pub fn select(&mut self,epoch:usize,offer:Offer)->Result<Selection>{
   let receipt=self.run.receipt()?;
   if receipt.epoch!=epoch{return Err(AutoError::WrongEpoch)}
   if self.selected.is_some()||self.run.revealed_candidate().is_some(){return Err(AutoError::Phase)}
   let mut refusal=None;
   if self.active {
    match self.ledger.propose(offer) {
     Ok(p)=>{
       let next_total=match self.charge_total(p.charge){Ok(v)=>v,Err(e)=>{self.active=false;return Err(e)}};
       let admitted=match p.decision{
        Decision::Direct=>{if receipt.mode!=HybridMode::Direct{return Err(AutoError::Phase)}true},
        Decision::ContinueShared=>{if receipt.mode!=HybridMode::Reduced{return Err(AutoError::Phase)}true},
        Decision::FirstShared=>{
          if receipt.mode!=HybridMode::Direct{return Err(AutoError::Phase)}
          match self.run.enter_reduced(self.strategy,self.retention){
            Ok(_)=>true,Err(e)=>{self.active=false;refusal=Some(e);false}
          }
        }
       };
       if admitted{
        self.ledger=p.hypothetical_next;self.spent=next_total;
        let mode=self.run.receipt()?.mode;
        let s=Selection{epoch,admitted_mode:mode,charge:p.charge,admission_total:self.spent,scope_active_at_admission:true,shared_admission_refusal:None};
        self.selected=Some(s);return Ok(s)
       }
     },
     Err(CostError::NegativeSaving)=>{self.active=false;},
     Err(e)=>{self.active=false;return Err(e.into())},
    }
   }
   // Cost theorem no longer applies after a refusal/negative saving.
   // Preflight direct accounting before attempting a real exact recovery.
   let next_total=self.charge_total(offer.direct)?;
   if self.run.receipt()?.mode==HybridMode::Reduced{self.run.enter_direct()?;}
   self.active=false;self.spent=next_total;
   let s=Selection{epoch,admitted_mode:HybridMode::Direct,charge:offer.direct,admission_total:self.spent,
     scope_active_at_admission:false,shared_admission_refusal:refusal};
   self.selected=Some(s);Ok(s)
 }
 pub fn reveal(&mut self,epoch:usize,id:usize)->Result<Vec<Rat>>{
   if self.selected.is_none(){return Err(AutoError::Phase)}match self.run.reveal(epoch,id){Ok(v)=>Ok(v),Err(e)=>{self.active=false;Err(e.into())}}
 }
 pub fn advance(&mut self,input:&[Rat])->Result<()>{
   if self.selected.is_none(){return Err(AutoError::Phase)}
   // Refusal is atomic in Coordinator. Caller may then explicitly recover.
   match self.run.advance(input){Ok(())=>{self.selected=None;Ok(())},Err(e)=>{self.active=false;Err(e.into())}}
 }
 /// Recovery is its own transaction, not hidden in a failed advance.
 /// An attempted reduced-state recovery closes the fixed-one-purchase cost episode. The
 /// selected event's admission charge remains an admission record only.
 pub fn recover_current(&mut self)->Result<HybridSwitch>{
   let before=self.run.receipt()?.mode;
   if before==HybridMode::Reduced{self.active=false}
   Ok(self.run.enter_direct()?)
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 fn q(x:i128)->Rat{Rat::new(x,1).unwrap()}
 fn m(r:usize,c:usize,v:&[i128])->Matrix{Matrix::new(r,c,v.iter().map(|&x|q(x)).collect()).unwrap()}
 fn make(limits:Limits)->GuardedRolling{
  GuardedRolling::start(vec![m(2,2,&[1,0,0,1]);3],vec![m(2,1,&[1,0]);3],vec![2;4],vec![vec![m(1,2,&[1,0])];4],&[q(5),q(2)],limits).unwrap()
 }
 fn fixed(k:u64)->FixedCosts{FixedCosts{setup:k,exit_reserve:0,fixed_reservation:0}}
 fn offer()->Offer{Offer{direct:10,shared:2,ongoing_reservation:1}}
 fn lim()->Limits{Limits{max_logical_slots:10,max_replay_steps:10,max_replay_scalar_ops:1000}}
 #[test]fn actual_online_purchase_ledger_and_recovery(){
  let mut r=PredictiveExact::start(make(lim()),fixed(12),Prediction::Buy,2,100,Strategy::Coordinate,HybridRetention::Replay).unwrap();
  let s=r.select(0,offer()).unwrap();assert_eq!(s.admitted_mode,HybridMode::Reduced);assert_eq!(s.charge,15);
  assert!(r.select(0,offer()).is_err());assert_eq!(r.reveal(0,0).unwrap(),[q(5)]);
  r.advance(&[q(3)]).unwrap();assert_eq!(r.select(1,offer()).unwrap().charge,3);
  assert_eq!(r.reveal(1,0).unwrap(),[q(8)]);
  assert!(r.recover_current().is_ok());assert!(!r.restricted_scope_active());
  r.advance(&[q(2)]).unwrap();assert_eq!(r.select(2,offer()).unwrap().admitted_mode,HybridMode::Direct);
  assert_eq!(r.reveal(2,0).unwrap(),[q(10)]);assert_eq!(r.modeled_admission_total(),28);
 }
 #[test]fn admission_failure_keeps_direct_and_does_not_charge_failed_purchase(){
  let mut l=lim();l.max_logical_slots=2;
  let mut r=PredictiveExact::start(make(l),fixed(12),Prediction::Buy,2,100,Strategy::Coordinate,HybridRetention::Replay).unwrap();
  let s=r.select(0,offer()).unwrap();assert_eq!(s.admitted_mode,HybridMode::Direct);assert_eq!(s.charge,10);
  assert!(s.shared_admission_refusal.is_some());assert!(!s.scope_active_at_admission);
  assert_eq!(r.reveal(0,0).unwrap(),[q(5)]);
 }
 #[test]fn budget_and_advance_refusal_are_separate_transactions(){
  let mut l=lim();l.max_replay_steps=0;
  let mut r=PredictiveExact::start(make(l),fixed(0),Prediction::Buy,1,100,Strategy::Coordinate,HybridRetention::Replay).unwrap();
  r.select(0,offer()).unwrap();r.reveal(0,0).unwrap();let before=r.receipt().unwrap();
  assert!(r.advance(&[q(1)]).is_err());assert_eq!(r.receipt().unwrap(),before);
  r.recover_current().unwrap();r.advance(&[q(1)]).unwrap();assert!(!r.restricted_scope_active());
  let mut r=PredictiveExact::start(make(lim()),fixed(100),Prediction::Buy,100,1,Strategy::Coordinate,HybridRetention::Replay).unwrap();
  let before=r.receipt().unwrap();assert!(r.select(0,offer()).is_err());assert_eq!(r.receipt().unwrap(),before);assert_eq!(r.modeled_admission_total(),0);assert!(!r.restricted_scope_active());
 }
 #[test]fn refused_purchase_and_unaffordable_fallback_close_scope_without_charge(){
  let mut l=lim();l.max_logical_slots=2;
  let mut r=PredictiveExact::start(make(l),fixed(1),Prediction::Buy,1,5,Strategy::Coordinate,HybridRetention::Replay).unwrap();
  let before=r.receipt().unwrap();assert!(r.select(0,offer()).is_err());assert_eq!(r.receipt().unwrap(),before);assert_eq!(r.modeled_admission_total(),0);assert!(!r.restricted_scope_active());
  let s=r.select(0,Offer{direct:1,shared:0,ongoing_reservation:0}).unwrap();assert_eq!(s.admitted_mode,HybridMode::Direct);assert!(!s.scope_active_at_admission);
 }
}
