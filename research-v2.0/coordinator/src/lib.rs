//! Synchronous exact recovery resource coordinator. Owns its HybridRuntime;
//! cannot import a source, an observation, a replay log, or a cost authorization.
use std::sync::Arc;
use wsg_dynamic_observation::{Matrix,Model,Timeline,ObservationPlan,Rat};
use wsg_dynamic_observation::hybrid::{
    HybridRuntime,HybridRetention,HybridMode,HybridRoute,HybridSwitch,HybridError,
};

/// Each dimension is independent; no conversion to time, RSS, or combined score.
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Limits {
    pub max_logical_slots: u64,
    pub max_replay_steps: u64,
    pub max_replay_scalar_ops: u64,
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Refusal {
    Hybrid(HybridError), Overflow, InvalidEpoch, InvalidInput,
    WouldLoseSource, SourceMismatch, LogicalSlots, ReplaySteps, ReplayWork,
}
impl From<HybridError> for Refusal {
    fn from(e:HybridError)->Self{Self::Hybrid(e)}
}
impl From<wsg_dynamic_observation::Error> for Refusal {
    fn from(e:wsg_dynamic_observation::Error)->Self{Self::Hybrid(HybridError::Computation(e))}
}
type Result<T> = std::result::Result<T,Refusal>;
fn u(x:usize)->Result<u64>{u64::try_from(x).map_err(|_|Refusal::Overflow)}
fn add(a:u64,b:u64)->Result<u64>{a.checked_add(b).ok_or(Refusal::Overflow)}
fn mul(a:u64,b:u64)->Result<u64>{a.checked_mul(b).ok_or(Refusal::Overflow)}
fn sub(a:u64,b:u64)->Result<u64>{a.checked_sub(b).ok_or(Refusal::Overflow)}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Source {
    NativeDirect,
    FullRank,
    /// Private replay source is present. Actual numeric recovery may still fail.
    RetainedReplay{checkpoint_epoch:usize},
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Receipt {
    pub epoch:usize,
    pub generation:u64,
    pub mode:HybridMode,
    pub source:Source,
    pub rank:u64,
    pub logical_slots:u64,
    pub reserved_direct_slots:u64,
    pub replay_steps:u64,
    /// Upper bound on Rat add/multiply calls for full replay and projection
    /// verification, not contract compilation or other transition operations.
    pub replay_scalar_ops:u64,
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
struct Bound {
    rank:u64, logical:u64, direct:u64, steps:u64, ops:u64,
}

/// Private ownership prevents mutations between checked proposal and use.
/// Operations are synchronous: no callback, no exported token, no stale receipt
/// can grant authority. Limits are immutable during one coordinated run.
pub struct Coordinator {
    run:HybridRuntime,
    timeline:Arc<Timeline>,
    dims:Vec<u64>,
    input_prefix:Vec<u64>,
    work_prefix:Vec<u64>,
    anchor:Option<usize>,
    limits:Limits,
}
impl Coordinator {
    pub fn start(a:Vec<Matrix>,b:Vec<Matrix>,c:Vec<Matrix>,x:&[Rat],limits:Limits)->Result<Self>{
        let inputs=b.iter().map(|v|u(v.cols())).collect::<Result<Vec<_>>>()?;
        let model=Model::new(a,b,c)?;
        let dims=model.dims().iter().map(|&v|u(v)).collect::<Result<Vec<_>>>()?;
        let mut ip=vec![0];let mut wp=vec![0];
        for t in 0..model.h(){
            // Each nonzero multiply+add <= two calls; include combining A*x+B*u.
            let w=add(mul(2,mul(dims[t+1],add(dims[t],inputs[t])?)?)?,dims[t+1])?;
            ip.push(add(ip[t],inputs[t])?);
            wp.push(add(wp[t],w)?);
        }
        let timeline=Timeline::new(model);
        if dims[0]>limits.max_logical_slots{return Err(Refusal::LogicalSlots)}
        let run=HybridRuntime::start(timeline.clone(),x)?;
        Ok(Self{run,timeline,dims,input_prefix:ip,work_prefix:wp,anchor:None,limits})
    }
    /// Immutable Timeline can be reused to compile certified plans.
    pub fn timeline(&self)->Arc<Timeline>{self.timeline.clone()}
    pub fn observe(&self,c:&Matrix)->Result<Vec<Rat>>{Ok(self.run.observe(c)?)}
    pub fn limits(&self)->Limits{self.limits}

    fn bound(&self,t:usize,rank:u64,anchor:Option<usize>)->Result<Bound>{
        let n=*self.dims.get(t).ok_or(Refusal::InvalidEpoch)?;
        if rank>n{return Err(Refusal::InvalidEpoch)}
        if anchor.is_none()&&rank<n{return Err(Refusal::WouldLoseSource)}
        if let Some(at)=anchor{
            if at>t{return Err(Refusal::InvalidEpoch)}
            let steps=u(t-at)?;
            let inputs=sub(self.input_prefix[t],self.input_prefix[at])?;
            let logical=add(rank,add(self.dims[at],inputs)?)?;
            // Verification of recovered x: dense basis (rank×n).
            let ops=add(sub(self.work_prefix[t],self.work_prefix[at])?,mul(2,mul(rank,n)?)?)?;
            Ok(Bound{rank,logical,direct:n,steps,ops})
        }else{Ok(Bound{rank,logical:rank,direct:n,steps:0,ops:0})}
    }
    fn check(&self,v:Bound)->Result<()>{
        // Require room for steady full direct state, not just compressed state.
        if v.logical.max(v.direct)>self.limits.max_logical_slots{return Err(Refusal::LogicalSlots)}
        if v.steps>self.limits.max_replay_steps{return Err(Refusal::ReplaySteps)}
        if v.ops>self.limits.max_replay_scalar_ops{return Err(Refusal::ReplayWork)}
        Ok(())
    }
    fn current(&self)->Result<Bound>{
        let t=self.run.time();
        let v=self.bound(t,u(self.run.rank())?,self.anchor)?;
        // Audit the public views of the actual private Hybrid state *before*
        // committing any operation; no caller-provided source assertion.
        let (cp, inputs)=match self.anchor{
            Some(at)=>(self.dims[at],sub(self.input_prefix[t],self.input_prefix[at])?),
            None=>(0,0),
        };
        if self.run.has_replay_source()!=self.anchor.is_some()||
            u(self.run.retained_checkpoint_slots())?!=cp||
            u(self.run.retained_input_slots())?!=inputs||
            u(self.run.logical_slots())?!=v.logical{
            return Err(Refusal::SourceMismatch);
        }
        Ok(v)
    }
    pub fn receipt(&self)->Result<Receipt>{
        let v=self.current()?;
        let source=match (self.run.mode(),self.anchor){
            (HybridMode::Direct,_)=>Source::NativeDirect,
            (_,Some(at))=>Source::RetainedReplay{checkpoint_epoch:at},
            _=>Source::FullRank,
        };
        // These are genuine retained lengths from the private runtime, not
        // caller predictions. Never reinterpret them as recovery success.
        debug_assert_eq!(u(self.run.logical_slots())?,v.logical);
        debug_assert_eq!(self.run.has_replay_source(),self.anchor.is_some());
        Ok(Receipt{epoch:self.run.time(),generation:self.run.generation(),mode:self.run.mode(),
            source,rank:v.rank,logical_slots:v.logical,reserved_direct_slots:v.direct,
            replay_steps:v.steps,replay_scalar_ops:v.ops})
    }

    /// Validate BOTH possible post-transition retained sources (old vs fresh),
    /// conservatively, prior to native call. A refusal leaves the source intact.
    pub fn enter_reduced(&mut self,plan:Arc<ObservationPlan>,retention:HybridRetention)->Result<HybridSwitch>{
        let t=self.run.time();
        self.check(self.current()?)?;
        let rank=u(plan.rank_at(t).ok_or(Refusal::InvalidEpoch)?)?;
        if retention==HybridRetention::None{
            self.check(self.bound(t,rank,None)?)?;
        }else{
            self.check(self.bound(t,rank,Some(t))?)?;
            if let Some(at)=self.anchor {self.check(self.bound(t,rank,Some(at))?)?;}
        }
        let old=self.anchor;
        let sw=self.run.enter_reduced(plan,retention)?;
        self.anchor=if retention==HybridRetention::None{None}else if sw.route==HybridRoute::ExactRebind&&old.is_some(){old}else{Some(t)};
        debug_assert!(self.receipt().is_ok());
        Ok(sw)
    }

    /// All-or-nothing exact recovery. Source presence only allows an attempt.
    /// Hybrid performs numeric replay and projection equality before commit.
    pub fn enter_direct(&mut self)->Result<HybridSwitch>{
        self.check(self.current()?)?;
        let sw=self.run.enter_direct()?;
        self.anchor=None;
        debug_assert!(self.receipt().is_ok());
        Ok(sw)
    }
    /// Advance with known input dimension; refuse before the actual append or
    /// state update would exceed limits, or before losing the last full source.
    pub fn advance(&mut self,input:&[Rat])->Result<()>{
        self.check(self.current()?)?;
        let at=self.run.time();let t=at.checked_add(1).ok_or(Refusal::Overflow)?;
        let n=*self.dims.get(t).ok_or(Refusal::InvalidEpoch)?;
        if u(input.len())?!=sub(self.input_prefix[t],self.input_prefix[at])? {return Err(Refusal::InvalidInput)}
        let rank=match self.run.active_plan(){
            Some(p)=>u(p.rank_at(t).ok_or(Refusal::InvalidEpoch)?)?,
            None=>n,
        };
        self.check(self.bound(t,rank,self.anchor)?)?;
        self.run.advance(input)?;
        debug_assert!(self.receipt().is_ok());
        Ok(())
    }
}
