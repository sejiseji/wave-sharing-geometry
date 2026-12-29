//! Resource-guarded exact online finite-candidate observation facade.
//! All state transitions use the actual synchronous recovery Coordinator.
use std::sync::Arc;
pub use wsg_dynamic_observation::{Matrix,Rat,Strategy,Error as ModelError};
pub use wsg_dynamic_observation::hybrid::{HybridRetention,HybridMode,HybridSwitch,HybridError,HybridRoute};
pub use wsg_dynamic_observation::rolling::{RollingError,CandidateBank};
pub use wsg_recovery_coordinator::{Limits,Receipt,Refusal,Source};
use wsg_recovery_coordinator::Coordinator;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum GuardedError{
    Model(ModelError),
    Family(RollingError),
    Resource(Refusal),
    EpochMismatch{expected:usize,actual:usize},
    InvalidCandidate{epoch:usize,id:usize},
    AlreadyRevealed{epoch:usize,chosen:usize,requested:usize},
    NotRevealed{epoch:usize},
    InconsistentBank,
}
impl From<ModelError> for GuardedError{fn from(e:ModelError)->Self{Self::Model(e)}}
impl From<RollingError> for GuardedError{fn from(e:RollingError)->Self{Self::Family(e)}}
impl From<Refusal> for GuardedError{fn from(e:Refusal)->Self{Self::Resource(e)}}
pub type GuardedResult<T>=std::result::Result<T,GuardedError>;

/// No access to the mutable coordinator, arbitrary observation matrix, caller
/// provided plan, full state, checkpoint, replay inputs, or cost authorization.
pub struct GuardedRolling{
    bank:Arc<CandidateBank>,
    coordinator:Coordinator,
    revealed:Option<usize>,
}
impl GuardedRolling{
    /// Baseline zero-row observations specify time-local state dimensions.
    /// Real observation families are validated against the coordinator's one
    /// exact Timeline; only these families can ever be observed.
    pub fn start(a:Vec<Matrix>,b:Vec<Matrix>,dims:Vec<usize>,
        families:Vec<Vec<Matrix>>,x0:&[Rat],limits:Limits)->GuardedResult<Self>{
        let baseline=dims.into_iter().map(|n|Matrix::zeros(0,n)).collect::<std::result::Result<Vec<_>,_>>()?;
        let coordinator=Coordinator::start(a,b,baseline,x0,limits)?;
        let bank=CandidateBank::new(coordinator.timeline(),families)?;
        Ok(Self{bank,coordinator,revealed:None})
    }
    pub fn receipt(&self)->GuardedResult<Receipt>{Ok(self.coordinator.receipt()?)}
    pub fn limits(&self)->Limits{self.coordinator.limits()}
    pub fn horizon(&self)->usize{self.bank.horizon()}
    pub fn revealed_candidate(&self)->Option<usize>{self.revealed}
    pub fn candidate_count(&self,epoch:usize)->Option<usize>{self.bank.candidate_count(epoch)}
    pub fn union_entries(&self)->usize{self.bank.union_entries()}
    fn value(&self,receipt:Receipt,id:usize)->GuardedResult<Vec<Rat>>{
        let epoch=receipt.epoch;
        let c=self.bank.candidate_at(epoch,id).ok_or(GuardedError::InvalidCandidate{epoch,id})?;
        match receipt.mode{
            HybridMode::Direct=>Ok(self.coordinator.observe(c)?),
            HybridMode::Reduced=>{
                let union=self.bank.union_at(epoch).ok_or(GuardedError::InconsistentBank)?;
                let block=self.bank.block_at(epoch,id).ok_or(GuardedError::InconsistentBank)?;
                let values=self.coordinator.observe(union)?;
                values.get(block).map(|v|v.to_vec()).ok_or(GuardedError::InconsistentBank)
            }
        }
    }
    /// Exactly one current candidate can be committed per epoch.
    /// Failure (including arithmetic failure) commits no new reveal.
    pub fn reveal(&mut self,epoch:usize,id:usize)->GuardedResult<Vec<Rat>>{
        let receipt=self.receipt()?;
        if epoch!=receipt.epoch{return Err(GuardedError::EpochMismatch{expected:receipt.epoch,actual:epoch})}
        if self.bank.candidate_at(epoch,id).is_none(){return Err(GuardedError::InvalidCandidate{epoch,id})}
        if let Some(chosen)=self.revealed{
            if chosen!=id{return Err(GuardedError::AlreadyRevealed{epoch,chosen,requested:id})}
        }
        let values=self.value(receipt,id)?;
        self.revealed=Some(id);
        Ok(values)
    }
    pub fn observe(&self)->GuardedResult<Vec<Rat>>{
        let receipt=self.receipt()?;
        self.value(receipt,self.revealed.ok_or(GuardedError::NotRevealed{epoch:receipt.epoch})?)
    }
    /// Coordinator checks actual source and resource limits before accepting
    /// input. Its synchronous result alone authorizes clearing the reveal.
    pub fn advance(&mut self,input:&[Rat])->GuardedResult<()>{
        let epoch=self.receipt()?.epoch;
        if self.revealed.is_none(){return Err(GuardedError::NotRevealed{epoch})}
        self.coordinator.advance(input)?;
        self.revealed=None;
        Ok(())
    }
    /// Plans are generated internally from all declared future candidates.
    /// Actual future reveals are unknown; no caller can substitute a plan.
    pub fn enter_reduced(&mut self,strategy:Strategy,retention:HybridRetention)->GuardedResult<HybridSwitch>{
        let at=self.receipt()?.epoch;
        let plan=self.bank.compile(at,strategy)?;
        Ok(self.coordinator.enter_reduced(plan,retention)?)
    }
    /// Only the actual coordinator may recover; receipt is informational and
    /// can neither grant future admission nor authenticate a foreign source.
    pub fn enter_direct(&mut self)->GuardedResult<HybridSwitch>{
        Ok(self.coordinator.enter_direct()?)
    }
}
impl std::fmt::Debug for GuardedRolling{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.debug_struct("GuardedRolling").field("receipt",&self.receipt())
            .field("revealed",&self.revealed).finish_non_exhaustive()
    }
}
