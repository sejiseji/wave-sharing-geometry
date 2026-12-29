//! Integrated experimental WSG runtime, with v0.5 dynamic bound maintenance. All certification inputs originate
//! from private state or immutable, compiled plans; no external proof token API.
use super::*;
use std::cmp::Ordering;
mod dispatch;
mod runtime_approx;
mod runtime_partial;
use dispatch::{DispatchScope,Route,ValidatedCandidate,WorkEstimate};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Retention{None,CheckpointOnly,Replay}
/// Full physical-state magnitude envelope maintenance policy.
/// Reduced-coordinate error is always maintained, independently of this choice.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub enum BoundMode {
    /// Retain the envelope and propagate it on every committed advance (v0.3).
    #[default]
    Eager,
    /// Reconstruct a temporary envelope only for approximate admission, from
    /// the private exact checkpoint and a complete actual input history.
    Lazy,
    /// No full-state envelope; refuses new approximate reconstruction.
    Disabled,
}
/// Declared expected use frequency. A recommendation changes only the cost
/// policy, never the evidence required for an approximate operation.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BoundIntent { ExactOnly,RareApprox,FrequentApprox }
impl BoundIntent{
    pub fn recommended_mode(self,retention:Retention)->BoundMode{
        match self{
            Self::ExactOnly=>BoundMode::Disabled,
            // Without complete input retention, late reconstruction is not
            // possible. Keep the eager envelope if approximate use is planned.
            Self::RareApprox if retention==Retention::Replay=>BoundMode::Lazy,
            Self::RareApprox|Self::FrequentApprox=>BoundMode::Eager,
        }
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Policy{RebindOnly,DirectReplayOnly,PartialReplayOnly,ApproxOnly,AutoExact,AutoBounded,FastExact}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SwitchOptions{pub tolerance:Rat,pub policy:Policy,pub max_work:u64}
impl Default for SwitchOptions{fn default()->Self{Self{tolerance:Rat::ZERO,policy:Policy::AutoExact,max_work:u64::MAX}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SwitchRoute{ExactRebind,BoundedRebind,PartialReplay,DirectReplay,ApproxRebind}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum RuntimeError {
    Computation(Error), WrongTimeline, InvalidTime, InvalidTolerance, NoReplaySource,
    NeedsRecovery, UncertifiedTolerance, NoEligibleRoute, WorkLimit, ContractMismatch,
    GenerationLimit, BoundsUnavailable,
}
impl From<Error> for RuntimeError{fn from(e:Error)->Self{Self::Computation(e)}}
type RResult<T>=std::result::Result<T,RuntimeError>;
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct Observation{pub values:Vec<Rat>,pub abs_error:Vec<Rat>}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct SwitchReport{
    pub route:SwitchRoute,pub rank_before:usize,pub rank_after:usize,pub work:u64,
    /// All new reduced coordinates have a certified zero error (possibly overconservative).
    pub exact_state:bool,pub max_observation_error:Rat,pub generation:u64,
}
#[derive(Debug)]
struct RunIdentity;
#[derive(Debug)]
struct RetainedCheckpoint{epoch:Arc<RunIdentity>,at:usize,x:Vec<Rat>}
/// No constructor from reduced state, certificates, or checkpoint data. Not Clone.
pub struct Runtime {
    plan:Arc<ObservationPlan>, epoch:Arc<RunIdentity>, at:usize, generation:u64,
    z:Vec<Rat>, error:Vec<Rat>, bound_mode:BoundMode,
    state_bound:Option<Vec<Rat>>, tolerance:Rat,
    checkpoint:Option<RetainedCheckpoint>, history:Option<Vec<Vec<Rat>>>,
}
#[derive(Debug)]
struct Certified{z:Vec<Rat>,error:Vec<Rat>,max_observation_error:Rat}
enum Prepared<'m>{Rebind(Certified),Approx(Certified),Partial(runtime_partial::PartialPlan<'m>),Direct}
fn admit<'m>(
    scope:&DispatchScope,available:&mut Vec<ValidatedCandidate<Prepared<'m>>>,
    last_error:&mut RuntimeError,route:Route,preparation:RResult<(Prepared<'m>,WorkEstimate)>
){
    match preparation{
        Ok((p,estimate))=>match ValidatedCandidate::new(scope,route,estimate,p){
            Some(c)=>available.push(c),None=>*last_error=RuntimeError::WorkLimit
        },
        Err(e)=>*last_error=e,
    }
}
impl Policy {
    fn includes(self,r:Route)->bool{match self{
        Self::RebindOnly=>r==Route::ExactRebind,Self::DirectReplayOnly=>r==Route::DirectReplay,
        Self::PartialReplayOnly=>r==Route::PartialReplay,Self::ApproxOnly=>r==Route::ApproxRebind,
        Self::AutoExact|Self::FastExact=>r!=Route::ApproxRebind,Self::AutoBounded=>true,
    }}
    fn requires_exact_state(self)->bool{matches!(self,Self::AutoExact|Self::FastExact)}
}
fn absolute(a:Rat)->Rat{Rat{num:a.num.abs(),den:a.den}}
fn cmp_nonnegative(a:Rat,b:Rat)->RResult<Ordering>{
    if a.num<0||b.num<0{return Err(RuntimeError::ContractMismatch)}
    // Continued-fraction comparison without cross-products or intermediate overflow.
    let(mut an,mut ad,mut bn,mut bd)=(a.num,a.den,b.num,b.den);
    let mut reverse=false;
    loop {
        let ord=(an/ad).cmp(&(bn/bd));
        if ord!=Ordering::Equal{return Ok(if reverse{ord.reverse()}else{ord})}
        let(ar,br)=(an%ad,bn%bd);
        if ar==0||br==0{
            let ord=ar.cmp(&br);
            return Ok(if reverse{ord.reverse()}else{ord})
        }
        (an,ad,bn,bd)=(ad,ar,bd,br);
        reverse=!reverse;
    }
}
fn max_checked(values:&[Rat])->RResult<Rat>{
    let mut m=Rat::ZERO;
    for &v in values{if cmp_nonnegative(v,m)?==Ordering::Greater{m=v}}
    Ok(m)
}
fn limit(v:Rat,tol:Rat)->RResult<()>{
    if cmp_nonnegative(v,tol)?==Ordering::Greater{return Err(RuntimeError::UncertifiedTolerance)}
    Ok(())
}
fn suffix_max(plan:&Plan,at:usize,error:&[Rat],tol:Rat)->RResult<Rat>{
    if at>plan.origin.h(){return Err(RuntimeError::InvalidTime)}
    if plan.dims.get(at).copied()!=Some(error.len()) {
        return Err(RuntimeError::ContractMismatch)
    }
    if tol.num<0{return Err(RuntimeError::InvalidTolerance)}
    // Verified linear factors map zero error to zero at every future epoch.
    if error.iter().all(|r|r.is_zero()){return Ok(Rat::ZERO)}
    let(mut e,mut m)=(error.to_vec(),Rat::ZERO);
    for t in at..=plan.origin.h(){
        let v=runtime_approx::observation_error(plan,t,&e)?;
        let local=max_checked(&v)?;
        limit(local,tol)?;
        if cmp_nonnegative(local,m)?==Ordering::Greater{m=local}
        if t<plan.origin.h(){e=runtime_approx::propagate_error(plan,t,&e)?;}
    }
    Ok(m)
}
fn work(prepare:u64,fixed:u64)->WorkEstimate{WorkEstimate{prepare,fixed,steps:0,per_step:0}}
fn add(a:u64,b:u64)->RResult<u64>{a.checked_add(b).ok_or(RuntimeError::WorkLimit)}
fn mul(a:u64,b:u64)->RResult<u64>{a.checked_mul(b).ok_or(RuntimeError::WorkLimit)}
fn size(a:&Matrix)->RResult<u64>{mul(a.rows as u64,a.cols as u64)}
fn bound_work(plan:&Plan,at:usize)->RResult<u64>{
    let mut w=0;
    // Proxy: observation and propagation coefficient visits plus row overhead.
    for t in at..=plan.origin.h(){
        let c=&plan.c[t];w=add(w,add(c.nnz() as u64,c.rows.len() as u64)?)?;
        if t<plan.origin.h(){let a=&plan.a[t];w=add(w,add(a.nnz() as u64,a.rows.len() as u64)?)?;}
    }
    // Current observation value is also preflighted before commit.
    let c=&plan.c[at];
    add(w,add(c.nnz() as u64,c.rows.len() as u64)?)
}
impl Runtime{
    pub fn start(plan:Arc<ObservationPlan>,x0:&[Rat],retention:Retention)->RResult<Self>{
        Self::start_with_bound_mode(plan,x0,retention,BoundMode::Eager)
    }
    /// Choose only a maintenance policy from the declared intent. All normal
    /// arithmetic, provenance, error and tolerance checks remain in force.
    pub fn start_with_bound_intent(plan:Arc<ObservationPlan>,x0:&[Rat],retention:Retention,intent:BoundIntent)->RResult<Self>{
        Self::start_with_bound_mode(plan,x0,retention,intent.recommended_mode(retention))
    }
    /// Starts with the chosen policy. A later policy change must pass
    /// change_bound_mode; a discarded envelope is never interpreted as zero.
    pub fn start_with_bound_mode(plan:Arc<ObservationPlan>,x0:&[Rat],retention:Retention,bound_mode:BoundMode)->RResult<Self>{
        let basis=plan.quotient.basis(0).ok_or(RuntimeError::InvalidTime)?;
        let z=dense_mv(basis,x0)?;
        let _=plan.quotient.c[0].mv(&z)?;
        let error=vec![Rat::ZERO;z.len()];
        let epoch=Arc::new(RunIdentity);
        let checkpoint=match retention{
            Retention::None=>None,
            _=>Some(RetainedCheckpoint{epoch:epoch.clone(),at:0,x:x0.to_vec()}),
        };
        let history=(retention==Retention::Replay).then(Vec::new);
        // Initial coordinate uncertainty is exactly zero. An eager full-state
        // envelope is distinct from this coordinate error.
        let state_bound=(bound_mode==BoundMode::Eager)
            .then(||x0.iter().copied().map(absolute).collect());
        Ok(Self{plan,epoch,at:0,generation:0,z,error,bound_mode,state_bound,
            tolerance:Rat::ZERO,checkpoint,history})
    }
    pub fn time(&self)->usize{self.at}
    pub fn rank(&self)->usize{self.z.len()}
    pub fn generation(&self)->u64{self.generation}
    pub fn tolerance(&self)->Rat{self.tolerance}
    pub fn bound_mode(&self)->BoundMode{self.bound_mode}
    /// Same-run exact checkpoint and the actual committed input suffix required
    /// for replay are retained and structurally valid. This says nothing about
    /// representability of the ensuing replay computations.
    pub fn has_replay_source(&self)->bool{self.source().is_ok()}
    /// Availability prerequisite for reconstructing a discarded magnitude
    /// envelope; not a promise that checked arithmetic will succeed.
    pub fn can_reconstruct_bound(&self)->bool{self.has_replay_source()}
    /// Change only the maintenance of the physical magnitude envelope.
    /// Existing coordinate errors, tolerance, observation plan, reduced state,
    /// checkpoint and actual input history remain exactly as they were.
    /// Promotion to Eager derives an envelope from retained exact provenance;
    /// it cannot invent zero or use a stale/discarded upper bound.
    /// A real mode change increments generation. The same mode is a no-op.
    pub fn change_bound_mode(&mut self,new:BoundMode)->RResult<()>{
        if self.bound_mode==new{return Ok(())}
        let generation=self.next_generation()?;
        let state_bound=match new{
            BoundMode::Eager=>Some(self.reconstruct_bound()?.0),
            BoundMode::Lazy|BoundMode::Disabled=>None,
        };
        // Commit only after reconstruction and generation checks succeed.
        self.state_bound=state_bound;
        self.bound_mode=new;
        self.generation=generation;
        Ok(())
    }
    /// Logical retained Rat slots for the physical-state magnitude envelope
    /// only; excludes coordinate error, checkpoints, history and temporary work.
    pub fn retained_bound_slots(&self)->usize{
        self.state_bound.as_ref().map_or(0,Vec::len)
    }
    pub fn retained_input_slots(&self)->usize{self.history.as_ref().map(|h|h.iter().map(Vec::len).sum()).unwrap_or(0)}
    pub fn retained_checkpoint_slots(&self)->usize{self.checkpoint.as_ref().map(|c|c.x.len()).unwrap_or(0)}
    pub fn observe(&self)->RResult<Observation>{
        let q=&self.plan.quotient;
        let values=q.c.get(self.at).ok_or(RuntimeError::InvalidTime)?.mv(&self.z)?;
        let abs_error=if self.error.iter().all(|r|r.is_zero()){
            if self.error.len()!=self.z.len(){return Err(RuntimeError::ContractMismatch)}
            vec![Rat::ZERO;values.len()]
        }else{runtime_approx::observation_error(q,self.at,&self.error)?};
        limit(max_checked(&abs_error)?,self.tolerance)?;
        if abs_error.len()!=values.len(){return Err(RuntimeError::ContractMismatch)}
        Ok(Observation{values,abs_error})
    }
    fn next_generation(&self)->RResult<u64>{self.generation.checked_add(1).ok_or(RuntimeError::GenerationLimit)}
    pub fn advance(&mut self,input:&[Rat])->RResult<()>{
        let q=&self.plan.quotient;
        let a=q.a.get(self.at).ok_or(RuntimeError::InvalidTime)?;
        let b=q.b.get(self.at).ok_or(RuntimeError::InvalidTime)?;
        let next=sum_vectors(a.mv(&self.z)?,b.mv(input)?)?;
        let exact_error=self.error.iter().all(|r|r.is_zero());
        if self.error.len()!=self.z.len(){return Err(RuntimeError::ContractMismatch)}
        let next_error=if exact_error{
            vec![Rat::ZERO;next.len()]
        }else{runtime_approx::propagate_error(q,self.at,&self.error)?};
        let next_bound=match self.bound_mode{
            BoundMode::Eager=>Some(runtime_approx::advance_state_bound(
                &self.plan.origin.baseline,self.at,
                self.state_bound.as_deref().ok_or(RuntimeError::ContractMismatch)?,input)?),
            BoundMode::Lazy|BoundMode::Disabled=>None,
        };
        if next.len()!=next_error.len(){return Err(RuntimeError::ContractMismatch)}
        let next_at=self.at+1;
        // Preflight observation arithmetic even when the certified error is zero.
        let _=q.c[next_at].mv(&next)?;
        if !next_error.iter().all(|r|r.is_zero()){
            let obs_error=runtime_approx::observation_error(q,next_at,&next_error)?;
            limit(max_checked(&obs_error)?,self.tolerance)?;
        }
        let generation=self.next_generation()?;
        // Commit only after all checked operations and shape/tolerance guards.
        if let Some(h)=self.history.as_mut(){h.push(input.to_vec());}
        self.z=next;self.error=next_error;self.state_bound=next_bound;self.at=next_at;self.generation=generation;
        Ok(())
    }
    fn source(&self)->RResult<(&RetainedCheckpoint,&[Vec<Rat>])>{
        let cp=self.checkpoint.as_ref().ok_or(RuntimeError::NoReplaySource)?;
        if !Arc::ptr_eq(&cp.epoch,&self.epoch)||cp.at>self.at{
            return Err(RuntimeError::ContractMismatch)
        }
        let model=&self.plan.origin.baseline;
        if cp.x.len()!=*model.n.get(cp.at).ok_or(RuntimeError::ContractMismatch)?{
            return Err(RuntimeError::ContractMismatch)
        }
        let history=match &self.history{
            Some(h)=>{
                if h.len()!=self.at||h.iter().zip(&model.m).any(|(u,&m)|u.len()!=m){
                    return Err(RuntimeError::ContractMismatch)
                }
                h.as_slice()
            }
            None if cp.at==self.at=>&[],
            None=>return Err(RuntimeError::NoReplaySource),
        };
        Ok((cp,history))
    }
    fn replay_full(&self)->RResult<Vec<Rat>>{
        let(cp,h)=self.source()?;
        let model=&self.plan.origin.baseline;
        let mut x=cp.x.clone();
        for t in cp.at..self.at{x=sum_vectors(dense_mv(&model.a[t],&x)?,dense_mv(&model.b[t],&h[t])?)?}
        let old=self.plan.quotient.basis(self.at).ok_or(RuntimeError::InvalidTime)?;
        let certified=dense_mv(old,&x)?;
        if certified.len()!=self.z.len()||self.error.len()!=self.z.len(){return Err(RuntimeError::ContractMismatch)}
        // Check compatibility even when the old coordinates were approximate.
        // Not authentication of arbitrary external buffers (none accepted).
        if !runtime_approx::within_error(&certified,&self.z,&self.error)?{
            return Err(RuntimeError::ContractMismatch)
        }
        Ok(x)
    }
    pub fn refresh_checkpoint(&mut self)->RResult<()>{
        let x=self.replay_full()?;
        let generation=self.next_generation()?;
        self.checkpoint=Some(RetainedCheckpoint{epoch:self.epoch.clone(),at:self.at,x});
        self.generation=generation;
        Ok(())
    }
    /// Same-coordinate fast path: identical immutable plan Arc, or exact
    /// equality of old and new certified basis matrices at this epoch.
    /// None means the bases differ; router then checks the general factor.
    fn identity_exact_candidate(&self,target:&Arc<ObservationPlan>)->Option<RResult<(Certified,WorkEstimate)>>{
        let old=match self.plan.quotient.basis(self.at){
            Some(b)=>b,None=>return Some(Err(RuntimeError::InvalidTime)),
        };
        let new=match target.quotient.basis(self.at){
            Some(b)=>b,None=>return Some(Err(RuntimeError::InvalidTime)),
        };
        let same_arc=Arc::ptr_eq(&self.plan,target);
        if !same_arc && old!=new{return None}
        Some((||{
            let rank=new.rows;
            if self.z.len()!=rank||self.error.len()!=rank{return Err(RuntimeError::ContractMismatch)}
            if self.error.iter().any(|e|!e.is_zero()){return Err(RuntimeError::UncertifiedTolerance)}
            // Zero error transports exactly through every certified factor for the
            // new contract. Current value arithmetic still preflighted at commit.
            let c=&target.quotient.c[self.at];
            let prepare=if same_arc{0}else{size(new)?};
            let fixed=add(mul(rank as u64,2)?,add(c.nnz() as u64,c.rows.len() as u64)?)?;
            Ok((Certified{z:self.z.clone(),error:self.error.clone(),max_observation_error:Rat::ZERO},work(prepare,fixed)))
        })())
    }
    fn rebind_candidate(&self,target:&ObservationPlan,tol:Rat,exact_required:bool)->RResult<(Certified,WorkEstimate)>{
        let old=&self.plan.quotient;
        let r_old=old.basis(self.at).ok_or(RuntimeError::InvalidTime)?;
        let r_new=target.quotient.basis(self.at).ok_or(RuntimeError::InvalidTime)?;
        let coeff=match factor(r_new,r_old,old.pivots(self.at).ok_or(RuntimeError::InvalidTime)?){
            Ok(v)=>v,Err(Error::FactorMismatch)=>return Err(RuntimeError::NeedsRecovery),Err(e)=>return Err(e.into()),
        };
        let z=dense_mv(&coeff,&self.z)?;
        if self.error.len()!=self.z.len(){return Err(RuntimeError::ContractMismatch)}
        let error=if self.error.iter().all(|r|r.is_zero()){
            vec![Rat::ZERO;z.len()]
        }else{runtime_approx::rebind_error(old,&target.quotient,self.at,&self.error)?};
        if exact_required&&error.iter().any(|e|!e.is_zero()){return Err(RuntimeError::UncertifiedTolerance)}
        let m=suffix_max(&target.quotient,self.at,&error,tol)?;
        // Keep the conservative v0.3 proxy for selection compatibility.
        // Zero error now transports without a second exact-factor check.
        let prepare=mul(add(size(r_new)?,mul(size(&coeff)?,r_old.cols as u64)?)?,2)?;
        let fixed=add(mul(size(&coeff)?,2)?,bound_work(&target.quotient,self.at)?)?;
        Ok((Certified{z,error,max_observation_error:m},work(prepare,fixed)))
    }
    /// On-demand forward magnitude-envelope propagation. The source is the
    /// same private exact checkpoint and actual input history used by replay.
    /// No mutation or cache occurs, even if an ensuing admission succeeds.
    fn reconstruct_bound(&self)->RResult<(Vec<Rat>,u64)>{
        let(cp,h)=self.source()?;
        let model=&self.plan.origin.baseline;
        let mut w=cp.x.len() as u64;
        let mut bound=runtime_approx::abs_vector(&cp.x)?;
        for t in cp.at..self.at{
            w=add(w,add(add(size(&model.a[t])?,size(&model.b[t])?)?,model.n[t+1] as u64)?)?;
            bound=runtime_approx::advance_state_bound(model,t,&bound,&h[t])?;
        }
        Ok((bound,w))
    }
    fn approx_candidate(&self,target:&ObservationPlan,tol:Rat)->RResult<(Certified,WorkEstimate)>{
        let old=&self.plan.quotient;let new=&target.quotient;
        let tolerance=(self.at..=new.origin.h()).map(|t|vec![tol;new.c[t].rows.len()]).collect::<Vec<_>>();
        let reconstructed;
        let (bound,lazy_work)=match self.bound_mode{
            BoundMode::Eager=>(self.state_bound.as_deref().ok_or(RuntimeError::ContractMismatch)?,0),
            BoundMode::Lazy=>{
                let (v,w)=self.reconstruct_bound()?;
                reconstructed=v;
                (reconstructed.as_slice(),w)
            },
            BoundMode::Disabled=>return Err(RuntimeError::BoundsUnavailable),
        };
        let (z,error)=match runtime_approx::approximate_switch(old,new,self.at,&self.z,&self.error,bound,&tolerance){
            Ok(v)=>v,Err(Error::FactorMismatch)=>return Err(RuntimeError::UncertifiedTolerance),Err(e)=>return Err(e.into()),
        };
        let m=suffix_max(new,self.at,&error,tol)?;
        let r_old=old.basis(self.at).ok_or(RuntimeError::InvalidTime)?;
        let r_new=new.basis(self.at).ok_or(RuntimeError::InvalidTime)?;
        let transform=mul(r_new.rows as u64,r_old.rows as u64)?;
        let prepare=add(add(mul(transform,r_old.cols as u64)?,mul(size(r_new)?,2)?)?,lazy_work)?;
        let fixed=add(add(mul(transform,2)?,size(r_new)?)?,mul(bound_work(new,self.at)?,2)?)?;
        Ok((Certified{z,error,max_observation_error:m},work(prepare,fixed)))
    }
    fn direct_estimate(&self,target:&ObservationPlan)->RResult<WorkEstimate>{
        let(cp,_)=self.source()?;let m=&self.plan.origin.baseline;
        let mut fixed=0;
        for t in cp.at..self.at{
            fixed=add(fixed,add(add(size(&m.a[t])?,size(&m.b[t])?)?,m.n[t+1] as u64)?)?;
        }
        let r_old=self.plan.quotient.basis(self.at).ok_or(RuntimeError::InvalidTime)?;
        let r_new=target.quotient.basis(self.at).ok_or(RuntimeError::InvalidTime)?;
        fixed=add(fixed,add(size(r_old)?,size(r_new)?)?)?;
        fixed=add(fixed,add(r_old.rows as u64,bound_work(&target.quotient,self.at)?)?)?;
        Ok(work(0,fixed))
    }
    fn prepare_partial(&self,target:&ObservationPlan)->RResult<(runtime_partial::PartialPlan<'_>,WorkEstimate)>{
        let(cp,_)=self.source()?;let m=&self.plan.origin.baseline;
        let r_new=target.quotient.basis(self.at).ok_or(RuntimeError::InvalidTime)?;
        let prepared=runtime_partial::prepare_partial(m,cp.at,self.at,r_new)?;
        let estimate=prepared.work();
        // Include the selected route's own preparation scan once.
        let prepare=estimate.plan_entries as u64;
        let fixed=add(add(estimate.execute_entries as u64,estimate.rows as u64)?,bound_work(&target.quotient,self.at)?)?;
        Ok((prepared,work(prepare,fixed)))
    }
    /// Single atomic call: each candidate is created from internal evidence for
    /// this request/generation; no persistent token or external proof API.
    pub fn switch(&mut self,target:Arc<ObservationPlan>,options:SwitchOptions)->RResult<SwitchReport>{
        if !Arc::ptr_eq(&self.plan.origin,&target.origin){return Err(RuntimeError::WrongTimeline)}
        if options.tolerance.num<0{return Err(RuntimeError::InvalidTolerance)}
        if self.at>self.plan.origin.horizon()||target.quotient.basis(self.at).is_none(){
            return Err(RuntimeError::InvalidTime)
        }
        let scope=DispatchScope::new();
        let mut available=Vec::new();let mut last_error=RuntimeError::NoEligibleRoute;
        let exact=options.policy.requires_exact_state();
        // FastExact is an explicit latency-oriented preference, not a global
        // minimum-cost search. Rebind wins if its verified exact result fits the
        // selected route's work proxy. Otherwise evaluate the normal replay set.
        let mut prefer_rebind=false;
        if options.policy.includes(Route::ExactRebind){
            let prepared=if options.policy==Policy::FastExact{
                self.identity_exact_candidate(&target).unwrap_or_else(||self.rebind_candidate(&target,options.tolerance,exact))
            }else{
                self.rebind_candidate(&target,options.tolerance,exact)
            };
            let route=if prepared.as_ref().is_ok_and(|(c,_)|c.error.iter().any(|r|!r.is_zero())){
                Route::BoundedRebind
            }else{Route::ExactRebind};
            prefer_rebind=options.policy==Policy::FastExact && route==Route::ExactRebind &&
                prepared.as_ref().is_ok_and(|(_,w)|w.checked_total().is_some_and(|cost|cost<=options.max_work));
            admit(&scope,&mut available,&mut last_error,route,prepared.map(|(p,w)|(Prepared::Rebind(p),w)));
        }
        if !prefer_rebind && options.policy.includes(Route::PartialReplay){
            admit(&scope,&mut available,&mut last_error,Route::PartialReplay,self.prepare_partial(&target).map(|(p,w)|(Prepared::Partial(p),w)));
        }
        if !prefer_rebind && options.policy.includes(Route::DirectReplay){
            admit(&scope,&mut available,&mut last_error,Route::DirectReplay,self.direct_estimate(&target).map(|w|(Prepared::Direct,w)));
        }
        if options.policy.includes(Route::ApproxRebind){
            admit(&scope,&mut available,&mut last_error,Route::ApproxRebind,self.approx_candidate(&target,options.tolerance).map(|(p,w)|(Prepared::Approx(p),w)));
        }
        if available.is_empty(){return Err(last_error)}
        let chosen=dispatch::choose(&scope,available,options.max_work).ok_or(RuntimeError::WorkLimit)?;
        let generation=self.next_generation()?;
        let basis=target.quotient.basis(self.at).ok_or(RuntimeError::InvalidTime)?;
        let (route,cert)=match (chosen.route,chosen.prepared){
            (Route::ExactRebind|Route::BoundedRebind,Prepared::Rebind(c))=>{
                let route=if c.error.iter().all(|r|r.is_zero()){SwitchRoute::ExactRebind}else{SwitchRoute::BoundedRebind};
                (route,c)
            }
            (Route::ApproxRebind,Prepared::Approx(c))=>(SwitchRoute::ApproxRebind,c),
            (Route::DirectReplay,Prepared::Direct)=>{
                let x=self.replay_full()?;let z=dense_mv(basis,&x)?;
                let error=vec![Rat::ZERO;z.len()];
                let m=suffix_max(&target.quotient,self.at,&error,options.tolerance)?;
                (SwitchRoute::DirectReplay,Certified{z,error,max_observation_error:m})
            }
            (Route::PartialReplay,Prepared::Partial(prepared))=>{
                let(cp,h)=self.source()?;
                let(z,_)=prepared.execute(&cp.x,h)?;
                let error=vec![Rat::ZERO;z.len()];
                let m=suffix_max(&target.quotient,self.at,&error,options.tolerance)?;
                (SwitchRoute::PartialReplay,Certified{z,error,max_observation_error:m})
            }
            _=>return Err(RuntimeError::ContractMismatch),
        };
        if cert.z.len()!=basis.rows||cert.error.len()!=basis.rows{return Err(RuntimeError::ContractMismatch)}
        let _=target.quotient.c[self.at].mv(&cert.z)?;
        let exact_state=cert.error.iter().all(|v|v.is_zero());
        let result=SwitchReport{route,rank_before:self.rank(),rank_after:cert.z.len(),work:chosen.work,
            exact_state,max_observation_error:cert.max_observation_error,generation};
        self.plan=target;self.z=cert.z;self.error=cert.error;self.tolerance=options.tolerance;self.generation=generation;
        Ok(result)
    }
}

impl std::fmt::Debug for Runtime {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.debug_struct("Runtime").field("time",&self.at).field("generation",&self.generation)
            .field("rank",&self.rank()).field("retained_checkpoint_slots",&self.retained_checkpoint_slots())
            .field("retained_input_slots",&self.retained_input_slots())
            .field("bound_mode",&self.bound_mode()).field("retained_bound_slots",&self.retained_bound_slots())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod dynamic_bound_internal_tests{
    use super::*;
    #[test]
    fn generation_overflow_rejects_real_mode_change_without_mutation(){
        let c=Matrix::new(1,1,vec![Rat::ONE]).unwrap();
        let m=Model::new(vec![],vec![],vec![c.clone()]).unwrap();
        let t=Timeline::new(m);
        let p=t.compile(vec![c]).unwrap();
        let mut r=Runtime::start(p,&[Rat::ONE],Retention::Replay).unwrap();
        r.generation=u64::MAX;
        let obs=r.observe().unwrap();let original_bound=r.state_bound.clone();
        assert_eq!(r.change_bound_mode(BoundMode::Lazy),Err(RuntimeError::GenerationLimit));
        assert_eq!(r.bound_mode,BoundMode::Eager);assert_eq!(r.state_bound,original_bound);
        assert_eq!(r.generation,u64::MAX);assert_eq!(r.observe().unwrap(),obs);
        assert!(r.change_bound_mode(BoundMode::Eager).is_ok()); // true no-op
        assert_eq!(r.generation,u64::MAX);
    }
}
