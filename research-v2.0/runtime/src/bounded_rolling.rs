//! Finite predeclared observation families with explicit bounded replacement.
//! This is not unknown-dynamics prediction or an all-future viability planner.
use super::*;
use crate::runtime::{BoundMode,Observation,Policy,Retention,Runtime,RuntimeError,SwitchOptions,SwitchReport};
use std::ops::Range;

const CANDIDATE_MAX:usize=64;

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum RollingError {
    Compilation(DynamicError), Runtime(RuntimeError), InvalidEpoch, WrongTimeline,
    EmptyFamily, CandidateLimit, InvalidCandidate, AlreadyRevealed, RevealRequired,
    ContractMismatch,
}
impl From<DynamicError> for RollingError{fn from(e:DynamicError)->Self{Self::Compilation(e)}}
impl From<RuntimeError> for RollingError{fn from(e:RuntimeError)->Self{Self::Runtime(e)}}
impl From<Error> for RollingError{fn from(e:Error)->Self{Self::Compilation(e.into())}}
type RResult<T>=std::result::Result<T,RollingError>;

/// Immutable, internally compiled union; never accepts external certificates.
/// At each absolute epoch the caller declares all supported alternatives.
/// Row order and duplicate rows are preserved, including explicit zero-row candidates.
#[derive(Debug)]
pub struct BoundedFamily {
    plan:Arc<ObservationPlan>,
    at:usize,
    ranges:Vec<Vec<Range<usize>>>,
}
impl BoundedFamily {
    pub fn compile(timeline:&Arc<Timeline>,at:usize,candidates:Vec<Vec<Matrix>>,strategy:Strategy)->RResult<Arc<Self>>{
        let h=timeline.horizon();
        if at>h || candidates.len()!=h-at+1{return Err(RollingError::InvalidEpoch)}
        let mut union=Vec::with_capacity(candidates.len());
        let mut ranges=Vec::with_capacity(candidates.len());
        for (offset,epoch) in candidates.into_iter().enumerate(){
            if epoch.is_empty(){return Err(RollingError::EmptyFamily)}
            if epoch.len()>CANDIDATE_MAX{return Err(RollingError::CandidateLimit)}
            let n=timeline.baseline.n[at+offset];
            let mut rows=0usize;
            let mut cells=Vec::new();
            let mut spans=Vec::with_capacity(epoch.len());
            for candidate in epoch{
                if candidate.cols()!=n{return Err(Error::Shape.into())}
                let end=rows.checked_add(candidate.rows()).ok_or(Error::SizeLimit)?;
                if end>DIM_MAX{return Err(Error::SizeLimit.into())}
                spans.push(rows..end);
                cells.extend(candidate.data);
                rows=end;
            }
            union.push(Matrix::new(rows,n,cells)?);
            ranges.push(spans);
        }
        // Existing compiler enforces model-entry and preparation limits including A/B.
        let plan=timeline.compile_at(at,union,strategy)?;
        Ok(Arc::new(Self{plan,at,ranges}))
    }
    pub fn valid_from(&self)->usize{self.at}
    pub fn count_at(&self,at:usize)->Option<usize>{self.ranges.get(at.checked_sub(self.at)?).map(Vec::len)}
    pub fn rank_at(&self,at:usize)->Option<usize>{self.plan.rank_at(at)}
}

/// Explicit permission for the route class, not a caller-supplied proof.
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Replacement {
    /// Only a verified exact state is accepted; may use authentic partial or full replay.
    Exact{max_work:u64},
    /// Verified linear rebind only. Retains existing uncertainty and existing tolerance.
    Preserve{max_work:u64},
    /// Authorize a new approximation, subject to Runtime's full suffix bound.
    ApproveApprox{tolerance:Rat,max_work:u64},
    /// Require replay from the private exact source; no other route is substituted.
    ReplayExact{max_work:u64},
}
impl Replacement {
    fn options(self,current:Rat)->SwitchOptions{
        match self{
            Self::Exact{max_work}=>SwitchOptions{policy:Policy::AutoExact,tolerance:Rat::ZERO,max_work},
            Self::Preserve{max_work}=>SwitchOptions{policy:Policy::RebindOnly,tolerance:current,max_work},
            Self::ApproveApprox{tolerance,max_work}=>SwitchOptions{policy:Policy::ApproxOnly,tolerance,max_work},
            Self::ReplayExact{max_work}=>SwitchOptions{policy:Policy::DirectReplayOnly,tolerance:Rat::ZERO,max_work},
        }
    }
}

/// Owns the Runtime; no public mutation or access to reduced state/provenance.
/// The union (not only the revealed row subset) must pass all bound checks.
pub struct BoundedRolling {
    family:Arc<BoundedFamily>,
    runtime:Runtime,
    revealed:Option<usize>,
}
impl BoundedRolling {
    pub fn start(family:Arc<BoundedFamily>,x0:&[Rat],retention:Retention,mode:BoundMode)->RResult<Self>{
        if family.at!=0{return Err(RollingError::InvalidEpoch)}
        let runtime=Runtime::start_with_bound_mode(family.plan.clone(),x0,retention,mode)?;
        Ok(Self{family,runtime,revealed:None})
    }
    pub fn time(&self)->usize{self.runtime.time()}
    pub fn generation(&self)->u64{self.runtime.generation()}
    pub fn rank(&self)->usize{self.runtime.rank()}
    pub fn tolerance(&self)->Rat{self.runtime.tolerance()}
    pub fn has_replay_source(&self)->bool{self.runtime.has_replay_source()}
    pub fn retained_bound_slots(&self)->usize{self.runtime.retained_bound_slots()}
    pub fn retained_input_slots(&self)->usize{self.runtime.retained_input_slots()}
    pub fn retained_checkpoint_slots(&self)->usize{self.runtime.retained_checkpoint_slots()}
    pub fn bound_mode(&self)->BoundMode{self.runtime.bound_mode()}
    pub fn revealed(&self)->Option<usize>{self.revealed}
    pub fn candidate_count(&self)->usize{self.family.count_at(self.time()).expect("committed epoch belongs to family")}
    /// Replaces the entire unconsumed suffix, only before delivering this epoch's observation.
    /// Compilation is separate; no plan/family mutation occurs if any switch check fails.
    pub fn replace_family(&mut self,new:Arc<BoundedFamily>,approval:Replacement)->RResult<SwitchReport>{
        if self.revealed.is_some(){return Err(RollingError::AlreadyRevealed)}
        if !Arc::ptr_eq(&self.family.plan.origin,&new.plan.origin){return Err(RollingError::WrongTimeline)}
        if new.at!=self.time(){return Err(RollingError::InvalidEpoch)}
        if new.count_at(self.time()).is_none(){return Err(RollingError::ContractMismatch)}
        let report=self.runtime.switch(new.plan.clone(),approval.options(self.runtime.tolerance()))?;
        // Runtime preflights output and all suffix errors before its commit. No fallible
        // operation after that commit: range table was validated while compiling the union.
        self.family=new;
        Ok(report)
    }
    /// Delivers only one declared candidate at the current epoch. The same
    /// index may be read again, but a different candidate is not exposed.
    pub fn reveal(&mut self,epoch:usize,index:usize)->RResult<Observation>{
        if epoch!=self.time(){return Err(RollingError::InvalidEpoch)}
        if self.revealed.is_some_and(|i|i!=index){return Err(RollingError::AlreadyRevealed)}
        let offset=self.time().checked_sub(self.family.at).ok_or(RollingError::ContractMismatch)?;
        let span=self.family.ranges.get(offset).and_then(|v|v.get(index)).ok_or(RollingError::InvalidCandidate)?.clone();
        let all=self.runtime.observe()?;
        let values=all.values.get(span.clone()).ok_or(RollingError::ContractMismatch)?.to_vec();
        let abs_error=all.abs_error.get(span).ok_or(RollingError::ContractMismatch)?.to_vec();
        self.revealed=Some(index);
        Ok(Observation{values,abs_error})
    }
    /// Advance only after revealing this epoch. Failed input/overflow checks
    /// preserve both the existing reveal and all private runtime evidence.
    pub fn advance(&mut self,input:&[Rat])->RResult<()>{
        if self.revealed.is_none(){return Err(RollingError::RevealRequired)}
        self.runtime.advance(input)?;
        self.revealed=None;
        Ok(())
    }
}

/// Limited guard policy: exact first, then only explicitly approved bounded
/// reconstruction, with a caller-declared nonnegative reserve subtracted from
/// the requested tolerance. Limits are per-attempt Runtime work proxies, not
/// a total wall-time, peak-memory, or future replay-capacity guarantee.
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum GuardedApproval {
    ExactOnly{exact_max_work:u64},
    Bounded{tolerance:Rat,reserve:Rat,exact_max_work:u64,approx_max_work:u64},
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum GuardedError {
    InvalidReserve,
    Arithmetic(Error),
    Rejected(RollingError),
    BothRejected{exact:RollingError,approximate:RollingError},
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct GuardedReport {
    pub report:SwitchReport,
    /// The stricter admitted cap, if explicit bounded permission was supplied.
    /// An exact route still commits tolerance zero.
    pub approved_cap:Option<Rat>,
    /// Present only if an atomic exact attempt failed before bounded success.
    pub exact_rejection:Option<RollingError>,
}

impl BoundedRolling {
    /// Force authentic direct replay into the existing union plan without
    /// changing the candidate family. No source, work limit, or checked
    /// arithmetic failure can be bypassed. Delivery/reveal remains pending.
    pub fn recover_exact_current(&mut self,epoch:usize,max_work:u64)->RResult<SwitchReport>{
        if epoch!=self.time(){return Err(RollingError::InvalidEpoch)}
        if self.revealed.is_some(){return Err(RollingError::AlreadyRevealed)}
        Ok(self.runtime.switch(self.family.plan.clone(),SwitchOptions{
            tolerance:Rat::ZERO,policy:Policy::DirectReplayOnly,max_work,
        })?)
    }
    /// Safe exact-first replacement. No proof is inferred from forecast,
    /// retained slots or declared reserve. If exact fails atomically and
    /// approximation is authorized, Runtime must independently certify
    /// every observation in the new suffix under the stricter cap.
    pub fn guarded_replace(&mut self,new:Arc<BoundedFamily>,approval:GuardedApproval)
        ->std::result::Result<GuardedReport,GuardedError>{
        // Validate all approval data before any potential successful commit.
        let (exact_max_work, fallback)=match approval{
            GuardedApproval::ExactOnly{exact_max_work}=>(exact_max_work,None),
            GuardedApproval::Bounded{tolerance,reserve,exact_max_work,approx_max_work}=>{
                if tolerance.num<0 || reserve.num<0{return Err(GuardedError::InvalidReserve)}
                let cap=tolerance.minus(reserve).map_err(GuardedError::Arithmetic)?;
                if cap.num<0{return Err(GuardedError::InvalidReserve)}
                (exact_max_work,Some((cap,approx_max_work)))
            }
        };
        // Structural failures are final, not retried through another route.
        if self.revealed.is_some(){return Err(GuardedError::Rejected(RollingError::AlreadyRevealed))}
        if !Arc::ptr_eq(&self.family.plan.origin,&new.plan.origin){
            return Err(GuardedError::Rejected(RollingError::WrongTimeline))
        }
        if new.at!=self.time(){return Err(GuardedError::Rejected(RollingError::InvalidEpoch))}
        match self.replace_family(new.clone(),Replacement::Exact{max_work:exact_max_work}){
            Ok(report)=>Ok(GuardedReport{report,approved_cap:fallback.map(|(cap,_)|cap),exact_rejection:None}),
            Err(exact)=>{
                let Some((cap,max_work))=fallback else{return Err(GuardedError::Rejected(exact))};
                match self.replace_family(new,Replacement::ApproveApprox{tolerance:cap,max_work}){
                    Ok(report)=>Ok(GuardedReport{report,approved_cap:Some(cap),exact_rejection:Some(exact)}),
                    Err(approximate)=>Err(GuardedError::BothRejected{exact,approximate})
                }
            }
        }
    }
}
