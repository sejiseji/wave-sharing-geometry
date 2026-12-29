//! Native direct execution and explicit exact-only hybrid transitions.
//! No public state import: checkpoint and actual history are private to a run.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HybridRetention { None, Replay }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HybridMode { Direct, Reduced }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HybridRoute { Project, ExactRebind, ReplayProject, FullRankRecovery, ReplayRecovery, AlreadyDirect }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HybridError {
    Computation(Error), WrongTimeline, InvalidTime, ContractMismatch,
    NeedsRecovery, ReplayMismatch, GenerationLimit,
}
impl From<Error> for HybridError {
    fn from(value: Error) -> Self { Self::Computation(value) }
}
pub type HybridResult<T> = std::result::Result<T, HybridError>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HybridSwitch {
    pub route: HybridRoute,
    pub mode_before: HybridMode,
    pub mode_after: HybridMode,
    pub rank_before: usize,
    pub rank_after: usize,
    pub generation: u64,
    /// Number of actual input steps replayed in this transition.
    pub replay_steps: usize,
    /// Retention of a genuine full checkpoint and actual input segment.
    pub retention: HybridRetention,
}
#[derive(Debug)]
struct Replay {
    at: usize,
    x: Vec<Rat>,
    actual_inputs: Vec<Vec<Rat>>,
}
#[derive(Debug)]
enum State {
    Direct(Vec<Rat>),
    Reduced { plan: Arc<ObservationPlan>, z: Vec<Rat>, replay: Option<Replay> },
}
/// A run cannot accept caller-created reduced coordinates or replay inputs.
pub struct HybridRuntime {
    timeline: Arc<Timeline>,
    a: Vec<Sparse>,
    b: Vec<Sparse>,
    at: usize,
    generation: u64,
    state: State,
}
impl HybridRuntime {
    /// Compile sparse immutable dynamics once, without certifying any observations.
    pub fn start(timeline: Arc<Timeline>, x0: &[Rat]) -> HybridResult<Self> {
        if x0.len()!=timeline.baseline.n[0] {return Err(Error::Shape.into())}
        let a=timeline.baseline.a.iter().map(Sparse::from).collect();
        let b=timeline.baseline.b.iter().map(Sparse::from).collect();
        Ok(Self{timeline,a,b,at:0,generation:0,state:State::Direct(x0.to_vec())})
    }
    pub fn mode(&self)->HybridMode {
        match self.state {State::Direct(_)=>HybridMode::Direct,State::Reduced{..}=>HybridMode::Reduced}
    }
    pub fn time(&self)->usize {self.at}
    pub fn generation(&self)->u64 {self.generation}
    pub fn rank(&self)->usize {
        match &self.state {State::Direct(x)=>x.len(),State::Reduced{z,..}=>z.len()}
    }
    pub fn retention(&self)->HybridRetention {
        match &self.state {State::Reduced{replay:Some(_),..}=>HybridRetention::Replay,_=>HybridRetention::None}
    }
    pub fn retained_checkpoint_slots(&self)->usize {
        match &self.state {State::Reduced{replay:Some(r),..}=>r.x.len(),_=>0}
    }
    pub fn retained_input_slots(&self)->usize {
        match &self.state {State::Reduced{replay:Some(r),..}=>r.actual_inputs.iter().map(Vec::len).sum(),_=>0}
    }
    /// Counts state, checkpoint and input rational slots only, not dynamics,
    /// observations, plan certificates, allocation overhead or peak workspace.
    pub fn logical_slots(&self)->usize {self.rank()+self.retained_checkpoint_slots()+self.retained_input_slots()}
    pub fn has_replay_source(&self)->bool {
        matches!(&self.state,State::Reduced{replay:Some(_),..})
    }
    pub fn active_plan(&self)->Option<&Arc<ObservationPlan>> {
        match &self.state {State::Direct(_)=>None,State::Reduced{plan,..}=>Some(plan)}
    }
    /// Direct observations can change without plan construction. Reduced mode
    /// accepts only the exact current matrix in its immutable contract.
    pub fn observe(&self,c:&Matrix)->HybridResult<Vec<Rat>> {
        match &self.state {
            State::Direct(x)=>Ok(dense_mv(c,x)?),
            State::Reduced{plan,z,..}=>{
                if *c!=plan.quotient.origin.c[self.at] {return Err(HybridError::ContractMismatch)}
                Ok(plan.quotient.c[self.at].mv(z)?)
            }
        }
    }
    /// Direct mode does not retain inputs. Reduced mode preflights the known
    /// next observation and records only actual successfully applied inputs.
    pub fn advance(&mut self,input:&[Rat])->HybridResult<()> {
        if self.at>=self.timeline.horizon(){return Err(HybridError::InvalidTime)}
        let next=match &self.state {
            State::Direct(x)=>sum_vectors(self.a[self.at].mv(x)?,self.b[self.at].mv(input)?)?,
            State::Reduced{plan,z,..}=>{
                let next=sum_vectors(plan.quotient.a[self.at].mv(z)?,plan.quotient.b[self.at].mv(input)?)?;
                plan.quotient.c[self.at+1].mv(&next)?;
                next
            }
        };
        match &mut self.state {
            State::Direct(x)=>*x=next,
            State::Reduced{z,replay,..}=>{
                if let Some(r)=replay {r.actual_inputs.push(input.to_vec());}
                *z=next;
            }
        }
        self.at+=1;
        Ok(())
    }
    fn next_generation(&self)->HybridResult<u64>{
        self.generation.checked_add(1).ok_or(HybridError::GenerationLimit)
    }
    fn check_plan(&self,plan:&ObservationPlan)->HybridResult<()>{
        if !Arc::ptr_eq(&plan.origin,&self.timeline){return Err(HybridError::WrongTimeline)}
        if self.at<plan.valid_from()||self.at>self.timeline.horizon(){return Err(HybridError::InvalidTime)}
        Ok(())
    }
    fn verify_projection(&self,plan:&ObservationPlan,z:&[Rat],x:&[Rat])->HybridResult<()>{
        let basis=plan.basis(self.at).ok_or(HybridError::InvalidTime)?;
        if dense_mv(basis,x)?!=z{return Err(HybridError::ReplayMismatch)}
        Ok(())
    }
    fn full_rank_recovery(&self,plan:&ObservationPlan,z:&[Rat])->HybridResult<Vec<Rat>>{
        let n=self.timeline.baseline.n[self.at];
        let basis=plan.basis(self.at).ok_or(HybridError::InvalidTime)?;
        if basis.rows!=n {return Err(HybridError::NeedsRecovery)}
        let piv=plan.quotient.pivots(self.at).ok_or(HybridError::InvalidTime)?;
        let mut identity=Matrix::raw(n,n);
        for i in 0..n {identity.set(i,i,Rat::ONE);}
        let t=factor(&identity,basis,piv)?;
        let x=dense_mv(&t,z)?;
        self.verify_projection(plan,z,&x)?;
        Ok(x)
    }
    fn replay_recovery(&self,plan:&ObservationPlan,z:&[Rat],r:&Replay)->HybridResult<Vec<Rat>>{
        if r.at>self.at||r.actual_inputs.len()!=self.at-r.at||
            r.x.len()!=self.timeline.baseline.n[r.at]{return Err(HybridError::ReplayMismatch)}
        let mut x=r.x.clone();
        for(t,u) in (r.at..self.at).zip(&r.actual_inputs){
            x=sum_vectors(self.a[t].mv(&x)?,self.b[t].mv(u)?)?;
        }
        self.verify_projection(plan,z,&x)?;
        Ok(x)
    }
    fn recover(&self,plan:&ObservationPlan,z:&[Rat],r:Option<&Replay>)->HybridResult<(Vec<Rat>,HybridRoute,usize)>{
        match self.full_rank_recovery(plan,z){
            Ok(x)=>Ok((x,HybridRoute::FullRankRecovery,0)),
            Err(HybridError::NeedsRecovery)=>{
                let r=r.ok_or(HybridError::NeedsRecovery)?;
                Ok((self.replay_recovery(plan,z,r)?,HybridRoute::ReplayRecovery,self.at-r.at))
            },
            Err(e)=>Err(e),
        }
    }
    /// Install an immutable exact contract; any lost coordinate information
    /// must be recovered from the same run, never a new user-provided state.
    pub fn enter_reduced(&mut self,plan:Arc<ObservationPlan>,retention:HybridRetention)->HybridResult<HybridSwitch>{
        self.check_plan(&plan)?;
        let generation=self.next_generation()?;
        let rank_before=self.rank();let mode_before=self.mode();
        let basis=plan.basis(self.at).ok_or(HybridError::InvalidTime)?;
        // Keep replay unchanged without copying its entire history when feasible.
        let mut fresh=None;
        let mut keep_old=false;
        let (z,route,replay_steps)=match &self.state{
            State::Direct(x)=>{
                let z=dense_mv(basis,x)?;
                if retention==HybridRetention::Replay{
                    fresh=Some(Replay{at:self.at,x:x.clone(),actual_inputs:Vec::new()});
                }
                (z,HybridRoute::Project,0)
            },
            State::Reduced{plan:old,z,replay}=>{
                let old_basis=old.basis(self.at).ok_or(HybridError::InvalidTime)?;
                let piv=old.quotient.pivots(self.at).ok_or(HybridError::InvalidTime)?;
                let transformed=if old_basis==basis {Ok(z.clone())}
                    else {factor(basis,old_basis,piv).and_then(|t|dense_mv(&t,z))};
                match transformed{
                    Ok(new_z)=>{
                        if retention==HybridRetention::Replay{
                            if replay.is_some(){keep_old=true;}
                            else{
                                let (x,_,_)=self.recover(old,z,None)?;
                                fresh=Some(Replay{at:self.at,x,actual_inputs:Vec::new()});
                            }
                        }
                        (new_z,HybridRoute::ExactRebind,0)
                    },
                    Err(Error::FactorMismatch)=>{
                        let (x,_,steps)=self.recover(old,z,replay.as_ref())?;
                        let new_z=dense_mv(basis,&x)?;
                        if retention==HybridRetention::Replay{
                            fresh=Some(Replay{at:self.at,x,actual_inputs:Vec::new()});
                        }
                        (new_z,HybridRoute::ReplayProject,steps)
                    },
                    Err(e)=>return Err(e.into()),
                }
            }
        };
        // A contract is only installed if its current observation is evaluable.
        plan.quotient.c[self.at].mv(&z)?;
        let replay=if keep_old {
            match &mut self.state {State::Reduced{replay,..}=>replay.take(),_=>unreachable!()}
        }else{fresh};
        let rank_after=z.len();
        self.state=State::Reduced{plan,z,replay};
        self.generation=generation;
        Ok(HybridSwitch{route,mode_before,mode_after:HybridMode::Reduced,rank_before,rank_after,generation,replay_steps,retention})
    }
    /// Recover whole state, then drop redundant checkpoint/log. An incomplete
    /// reduced state has no native-direct fallback without genuine recovery.
    pub fn enter_direct(&mut self)->HybridResult<HybridSwitch>{
        let rank_before=self.rank();
        let (x,route,replay_steps)=match &self.state{
            State::Direct(_)=>return Ok(HybridSwitch{route:HybridRoute::AlreadyDirect,
                mode_before:HybridMode::Direct,mode_after:HybridMode::Direct,rank_before,
                rank_after:rank_before,generation:self.generation,replay_steps:0,retention:HybridRetention::None}),
            State::Reduced{plan,z,replay}=>self.recover(plan,z,replay.as_ref())?,
        };
        let generation=self.next_generation()?;
        let rank_after=x.len();
        self.state=State::Direct(x);self.generation=generation;
        Ok(HybridSwitch{route,mode_before:HybridMode::Reduced,mode_after:HybridMode::Direct,
            rank_before,rank_after,generation,replay_steps,retention:HybridRetention::None})
    }
}

impl std::fmt::Debug for HybridRuntime {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {
        f.debug_struct("HybridRuntime")
            .field("mode",&self.mode())
            .field("time",&self.time())
            .field("rank",&self.rank())
            .field("generation",&self.generation())
            .field("retention",&self.retention())
            .field("retained_checkpoint_slots",&self.retained_checkpoint_slots())
            .field("retained_input_slots",&self.retained_input_slots())
            .finish_non_exhaustive()
    }
}
