//! Genuine caller-independent replay bridge between native Hybrid and bounded
//! Runtime. Deliberately retains full input history; not a memory optimization.
use std::sync::Arc;
use std::cmp::Ordering;
use wsg_dynamic_observation::{Matrix,Model,Timeline,ObservationPlan,Rat,Strategy,DynamicError,Error};
use wsg_dynamic_observation::hybrid::{HybridRuntime,HybridError};
use wsg_dynamic_observation::runtime::{Runtime,RuntimeError,Retention,BoundMode,SwitchOptions,SwitchReport,Observation};

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Refusal{
    Hybrid(HybridError), Bounded(RuntimeError), Compile(DynamicError), Arithmetic(Error),
    WrongTimeline, InvalidTime, InvalidInput, WrongMode, ContractMismatch, SourceMismatch,
    SourceCap, Overflow, RecoveryObservationMismatch,
}
impl From<HybridError> for Refusal{fn from(e:HybridError)->Self{Self::Hybrid(e)}}
impl From<RuntimeError> for Refusal{fn from(e:RuntimeError)->Self{Self::Bounded(e)}}
impl From<DynamicError> for Refusal{fn from(e:DynamicError)->Self{Self::Compile(e)}}
impl From<Error> for Refusal{fn from(e:Error)->Self{Self::Arithmetic(e)}}
type Result<T>=std::result::Result<T,Refusal>;
fn u(v:usize)->Result<u64>{u64::try_from(v).map_err(|_|Refusal::Overflow)}
fn add(a:u64,b:u64)->Result<u64>{a.checked_add(b).ok_or(Refusal::Overflow)}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Mode{Direct,Bounded}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Receipt{
    pub mode:Mode,pub epoch:usize,pub generation:u64,
    pub history_steps:usize,pub private_source_slots:u64,pub active_source_slots:u64,
    pub total_source_slots:u64,pub rank:usize,
}
/// Exact immutable plan and its declared observations, paired only by compile.
/// No externally constructed contracts, checkpoints or replay logs can enter.
#[derive(Clone)]
pub struct Contract{
    timeline:Arc<Timeline>,plan:Arc<ObservationPlan>,at:usize,obs:Arc<Vec<Matrix>>,
}
impl Contract{
    pub fn valid_from(&self)->usize{self.at}
    pub fn matrix(&self,t:usize)->Option<&Matrix>{
        t.checked_sub(self.at).and_then(|i|self.obs.get(i))
    }
}
enum Branch{
    Direct(HybridRuntime),
    Bounded{run:Runtime,contract:Contract},
}
/// A private run, with serial synchronous operations and a single logical
/// generation. No arbitrary import, history replacement or epoch rewind.
pub struct Bridge{
    timeline:Arc<Timeline>,branch:Branch,x0:Vec<Rat>,history:Vec<Vec<Rat>>,
    input_dims:Vec<usize>,input_prefix:Vec<u64>,at:usize,generation:u64,
    source_cap:u64,
}
impl Bridge{
    pub fn start(a:Vec<Matrix>,b:Vec<Matrix>,c:Vec<Matrix>,x0:&[Rat],max_source_slots:u64)->Result<Self>{
        let input_dims=b.iter().map(Matrix::cols).collect::<Vec<_>>();
        let model=Model::new(a,b,c)?;
        let timeline=Timeline::new(model);
        let mut input_prefix=vec![0];for &d in &input_dims{
            input_prefix.push(add(*input_prefix.last().unwrap(),u(d)?)?);
        }
        if u(x0.len())?>max_source_slots{return Err(Refusal::SourceCap)}
        let run=HybridRuntime::start(timeline.clone(),x0)?;
        Ok(Self{timeline,branch:Branch::Direct(run),x0:x0.to_vec(),history:Vec::new(),
            input_dims,input_prefix,at:0,generation:0,source_cap:max_source_slots})
    }
    pub fn compile(&self,at:usize,suffix:Vec<Matrix>,strategy:Strategy)->Result<Contract>{
        let plan=self.timeline.compile_at(at,suffix.clone(),strategy)?;
        Ok(Contract{timeline:self.timeline.clone(),plan,at,obs:Arc::new(suffix)})
    }
    pub fn mode(&self)->Mode{match self.branch{Branch::Direct(_)=>Mode::Direct,Branch::Bounded{..}=>Mode::Bounded}}
    fn own_slots(&self,at:usize)->Result<u64>{
        add(u(self.x0.len())?,*self.input_prefix.get(at).ok_or(Refusal::InvalidTime)?)
    }
    fn check_cap(&self,at:usize,bounded:bool)->Result<()>{
        let own=self.own_slots(at)?;
        let total=if bounded{add(own,own)?}else{own};
        if total>self.source_cap{Err(Refusal::SourceCap)}else{Ok(())}
    }
    fn new_generation(&self)->Result<u64>{self.generation.checked_add(1).ok_or(Refusal::Overflow)}
    fn audit(&self)->Result<Receipt>{
        let own=self.own_slots(self.at)?;
        if self.history.len()!=self.at{return Err(Refusal::SourceMismatch)}
        let mut inputs=0;
        for (i,h) in self.history.iter().enumerate(){
            if Some(&h.len())!=self.input_dims.get(i){return Err(Refusal::SourceMismatch)}
            inputs=add(inputs,u(h.len())?)?;
        }
        if add(inputs,u(self.x0.len())?)?!=own{return Err(Refusal::SourceMismatch)}
        let (mode, time, active, rank)=match &self.branch{
            Branch::Direct(r)=>(Mode::Direct,r.time(),add(u(r.retained_checkpoint_slots())?,u(r.retained_input_slots())?)?,r.rank()),
            Branch::Bounded{run:r,..}=>{
                if !r.has_replay_source()||u(r.retained_checkpoint_slots())?!=u(self.x0.len())?||
                    u(r.retained_input_slots())?!=inputs{return Err(Refusal::SourceMismatch)}
                (Mode::Bounded,r.time(),add(u(r.retained_checkpoint_slots())?,u(r.retained_input_slots())?)?,r.rank())
            }
        };
        if time!=self.at||(mode==Mode::Direct&&active!=0){return Err(Refusal::SourceMismatch)}
        let total=add(own,active)?;
        if total>self.source_cap{return Err(Refusal::SourceCap)}
        Ok(Receipt{mode,epoch:self.at,generation:self.generation,history_steps:self.history.len(),
            private_source_slots:own,active_source_slots:active,total_source_slots:total,rank})
    }
    pub fn receipt(&self)->Result<Receipt>{self.audit()}
    fn check_contract(&self,c:&Contract)->Result<()>{
        if !Arc::ptr_eq(&self.timeline,&c.timeline){return Err(Refusal::WrongTimeline)}
        if c.matrix(self.at).is_none(){return Err(Refusal::InvalidTime)}
        Ok(())
    }
    pub fn observe(&self,c:&Matrix)->Result<Observation>{
        match &self.branch{
            Branch::Direct(r)=>{
                let values=r.observe(c)?;
                let abs_error=vec![Rat::ZERO;values.len()];
                Ok(Observation{values,abs_error})
            }
            Branch::Bounded{run,contract}=>{
                if contract.matrix(self.at)!=Some(c){return Err(Refusal::ContractMismatch)}
                Ok(run.observe()?)
            }
        }
    }
    /// Every input enters the private log iff the active branch committed it.
    pub fn advance(&mut self,input:&[Rat])->Result<()>{
        self.audit()?;
        let expect=self.input_dims.get(self.at).ok_or(Refusal::InvalidTime)?;
        if *expect!=input.len(){return Err(Refusal::InvalidInput)}
        let next=self.at.checked_add(1).ok_or(Refusal::Overflow)?;
        self.check_cap(next,self.mode()==Mode::Bounded)?;
        match &mut self.branch{
            Branch::Direct(r)=>r.advance(input)?,
            Branch::Bounded{run,..}=>run.advance(input)?,
        }
        self.history.push(input.to_vec());self.at=next;
        debug_assert!(self.audit().is_ok());Ok(())
    }
    /// Initial contract starts at epoch zero. Recreate the entire bounded
    /// branch from the exact private x0 and actual inputs, not reduced state.
    pub fn enter_bounded(&mut self,contract:&Contract,mode:BoundMode)->Result<Receipt>{
        self.audit()?;
        let Branch::Direct(old)=&self.branch else{return Err(Refusal::WrongMode)};
        self.check_contract(contract)?;
        if contract.at!=0{return Err(Refusal::InvalidTime)}
        let gen=self.new_generation()?;
        self.check_cap(self.at,true)?;
        let own=self.own_slots(self.at)?;
        let total=add(own,own)?;
        let mut run=Runtime::start_with_bound_mode(contract.plan.clone(),&self.x0,Retention::Replay,mode)?;
        for input in &self.history{run.advance(input)?;}
        let o=run.observe()?;
        let c=contract.matrix(self.at).ok_or(Refusal::InvalidTime)?;
        let exact=old.observe(c)?;
        if o.values!=exact||o.abs_error.len()!=exact.len()||o.abs_error.iter().any(|v|!v.is_zero()){
            return Err(Refusal::RecoveryObservationMismatch)
        }
        if run.time()!=self.at || !run.has_replay_source() ||
            u(run.retained_checkpoint_slots())?!=u(self.x0.len())? ||
            u(run.retained_input_slots())?!=self.input_prefix[self.at] {
            return Err(Refusal::SourceMismatch)
        }
        let rank=run.rank();
        self.branch=Branch::Bounded{run,contract:contract.clone()};self.generation=gen;
        // Candidate checks all fallible work before commit. Audit is diagnostic.
        debug_assert!(self.audit().is_ok());
        Ok(Receipt{mode:Mode::Bounded,epoch:self.at,generation:gen,history_steps:self.at,
            private_source_slots:own,active_source_slots:own,total_source_slots:total,rank})
    }
    /// Actual Runtime::switch retains its certified inherited error. The
    /// bridge's own generation does not reset when a branch is recreated.
    pub fn replace_bounded(&mut self,contract:&Contract,options:SwitchOptions)->Result<SwitchReport>{
        self.audit()?;self.check_contract(contract)?;
        let gen=self.new_generation()?;
        let Branch::Bounded{run,contract:active}=&mut self.branch else{return Err(Refusal::WrongMode)};
        let mut report=run.switch(contract.plan.clone(),options)?;
        *active=contract.clone();self.generation=gen;report.generation=gen;
        debug_assert!(self.audit().is_ok());Ok(report)
    }
    /// Actual fresh native direct replay. Compatibility check compares native
    /// current observation with the old certified interval component-wise.
    /// No caller assertion or zeroing of old reduced error is used.
    pub fn enter_direct(&mut self)->Result<Receipt>{
        self.audit()?;
        let Branch::Bounded{run,contract}=&self.branch else{return Err(Refusal::WrongMode)};
        let gen=self.new_generation()?;
        let own=self.own_slots(self.at)?;
        let old=run.observe()?;
        let c=contract.matrix(self.at).ok_or(Refusal::InvalidTime)?;
        let mut direct=HybridRuntime::start(self.timeline.clone(),&self.x0)?;
        for input in &self.history{direct.advance(input)?;}
        let exact=direct.observe(c)?;
        verify(&old,&exact)?;
        if direct.time()!=self.at || direct.has_replay_source() ||
            direct.retained_checkpoint_slots()!=0 || direct.retained_input_slots()!=0 {
            return Err(Refusal::SourceMismatch)
        }
        let rank=direct.rank();
        self.branch=Branch::Direct(direct);self.generation=gen;
        debug_assert!(self.audit().is_ok());
        Ok(Receipt{mode:Mode::Direct,epoch:self.at,generation:gen,history_steps:self.at,
            private_source_slots:own,active_source_slots:0,total_source_slots:own,rank})
    }
}
fn cmp_nonnegative(a:Rat,b:Rat)->Result<Ordering>{
    let(mut an,mut ad)=a.parts();let(mut bn,mut bd)=b.parts();
    if an<0||bn<0||ad<=0||bd<=0{return Err(Refusal::RecoveryObservationMismatch)}
    let mut reverse=false;
    loop{
        let ord=(an/ad).cmp(&(bn/bd));
        if ord!=Ordering::Equal{return Ok(if reverse{ord.reverse()}else{ord})}
        let (ar,br)=(an%ad,bn%bd);
        if ar==0||br==0{
            let ord=ar.cmp(&br);return Ok(if reverse{ord.reverse()}else{ord})
        }
        (an,ad,bn,bd)=(ad,ar,bd,br);reverse=!reverse;
    }
}
fn verify(bounded:&Observation,exact:&[Rat])->Result<()>{
    if bounded.values.len()!=exact.len()||bounded.abs_error.len()!=exact.len(){return Err(Refusal::RecoveryObservationMismatch)}
    for ((&v,&e),&x) in bounded.values.iter().zip(&bounded.abs_error).zip(exact){
        let (n,d)=v.minus(x)?.parts();
        let delta=Rat::new(n.checked_abs().ok_or(Refusal::Overflow)?,d)?;
        if cmp_nonnegative(delta,e)?==Ordering::Greater{return Err(Refusal::RecoveryObservationMismatch)}
    }
    Ok(())
}
