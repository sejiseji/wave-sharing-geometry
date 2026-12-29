//! Opt-in v0.5 adaptive strategy recommendation and execution wrapper.
//!
//! Structural metrics and workload hints select a preference order, NEVER a
//! certificate. Every attempt compiles an exact-key plan on the one immutable
//! Timeline and executes through the actual Runtime API. A failed switch leaves
//! the active Runtime unchanged; structural index/cache warming, LRU order and
//! diagnostic counters can change. Bound mode changes are separate operations.
use super::{CacheStats, DynamicError, Error, Matrix, ObservationCache, ObservationPlan, Rat,
    Strategy, SuffixEstimate, Timeline};
use super::runtime::{BoundIntent, BoundMode, Observation, Policy, Retention, Runtime,
    RuntimeError, SwitchOptions, SwitchReport};
use std::sync::Arc;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct AdaptiveConfig {
    pub retention: Retention,
    /// Declared expected full-envelope use, not permission for approximation.
    pub bound_intent: BoundIntent,
    /// Number of retained immutable plans (at most 64); not a byte budget.
    pub cache_capacity: usize,
    /// Logical per-active-plan owned payload cap. Includes C, certified basis
    /// and pivots, sparse factor entries, initial map; excludes shared A/B,
    /// baseline C, cache entries, trajectory, temporary and container overhead.
    /// Checked after successful plan compilation, not a hard allocation ceiling.
    pub max_owned_plan_payload_bytes: usize,
}
impl Default for AdaptiveConfig {
    fn default()->Self{
        Self{retention:Retention::Replay,bound_intent:BoundIntent::ExactOnly,
             cache_capacity:8,max_owned_plan_payload_bytes:usize::MAX}
    }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Accuracy {
    /// Only proved zero-coordinate-error state, not merely zero current output error.
    Exact,
    /// Explicit authorization to admit a conservative nonzero approximation
    /// (the actual Runtime still proves all required suffix observation bounds).
    Bounded { tolerance: Rat },
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct AdaptiveRequest {
    /// Expected same-contract uses, including this request. Cost hint only;
    /// no future actual input/trace/cost is received or assumed.
    pub expected_reuse: usize,
    pub accuracy: Accuracy,
    /// Selected-route work proxy budget, not total preparation/CPU limit.
    pub max_work: u64,
}
impl Default for AdaptiveRequest {
    fn default()->Self{Self{expected_reuse:1,accuracy:Accuracy::Exact,max_work:u64::MAX}}
}
impl AdaptiveRequest {
    fn switch_options(self)->std::result::Result<SwitchOptions,RuntimeError>{
        let (policy,tolerance)=match self.accuracy{
            Accuracy::Exact=>(Policy::FastExact,Rat::ZERO),
            Accuracy::Bounded{tolerance}=>(Policy::AutoBounded,tolerance),
        };
        if tolerance.parts().0<0{return Err(RuntimeError::InvalidTolerance)}
        Ok(SwitchOptions{policy,tolerance,max_work:self.max_work})
    }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DecisionReason {
    EmptyState,
    SparseClosure,
    RepeatedMixedRows,
    DenseOrLowReuse,
    CachedLowReuse,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AttemptOutcome {
    CompileRejected(DynamicError),
    PayloadOverflow,
    PayloadRejected { owned_bytes:usize, cap_bytes:usize },
    ExecutionRejected(RuntimeError),
    Selected,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Attempt {
    pub strategy: Strategy,
    pub cache_hit: bool,
    pub owned_plan_payload_bytes: Option<usize>,
    pub outcome: AttemptOutcome,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Decision {
    pub epoch: usize,
    /// Deterministic order head, before actual compiler/runtime admission.
    pub preferred: Strategy,
    pub chosen: Strategy,
    pub reason: DecisionReason,
    pub bound_mode: BoundMode,
    pub expected_reuse: usize,
    pub estimate: SuffixEstimate,
    pub attempts: Vec<Attempt>,
    pub cache_hit: bool,
    pub owned_plan_payload_bytes: usize,
    /// None at initial construction.
    pub switch: Option<SwitchReport>,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum AdaptiveError {
    Configuration(Error),
    Estimate(DynamicError),
    InvalidRequest(RuntimeError),
    NoSafePlan{epoch:usize,preferred:Strategy,reason:DecisionReason,attempts:Vec<Attempt>},
}
type AResult<T>=std::result::Result<T,AdaptiveError>;

/// Fixed, predeclared heuristic. 25% structural savings, or repeated (>=4)
/// mixed-row evidence with <=1/2 nonduplicate rows vs coordinate state slots.
/// Counts are structural proxies, not actual rank or latency predictions.
pub fn recommend_strategy(e:&SuffixEstimate,expected_reuse:usize)->(Strategy,DecisionReason){
    if e.full_state_slots==0{return (Strategy::Full,DecisionReason::EmptyState)}
    let saved=|part:usize,whole:usize|whole>0 && (part as u128)*4<=(whole as u128)*3;
    if saved(e.coordinate_state_slots,e.full_state_slots)
      || saved(e.coordinate_runtime_nonzero,e.full_runtime_nonzero){
        return (Strategy::Coordinate,DecisionReason::SparseClosure)
    }
    // Exact duplicate counting is merely structural evidence. Forged/eagerly
    // constructed estimates can affect this recommendation only, not admission.
    let unique_nonzero_rows=e.observation_rows
        .saturating_sub(e.zero_observation_rows).saturating_sub(e.duplicate_observation_rows);
    if expected_reuse>=4 && e.mixed_observation_rows>0 &&
        (unique_nonzero_rows as u128)*2<=e.coordinate_state_slots as u128{
        (Strategy::RowSpace,DecisionReason::RepeatedMixedRows)
    }else{(Strategy::Full,DecisionReason::DenseOrLowReuse)}
}
fn order(preferred:Strategy)->[Strategy;3]{
    match preferred{
        Strategy::Full=>[Strategy::Full,Strategy::Coordinate,Strategy::RowSpace],
        Strategy::Coordinate=>[Strategy::Coordinate,Strategy::Full,Strategy::RowSpace],
        Strategy::RowSpace=>[Strategy::RowSpace,Strategy::Coordinate,Strategy::Full],
    }
}
fn choose_preference(e:&SuffixEstimate,suffix:&[Matrix],cache:&ObservationCache,
                     expected_reuse:usize,active:Option<Strategy>)->(Strategy,DecisionReason){
    let (pref,reason)=recommend_strategy(e,expected_reuse);
    // At low declared reuse prefer a known exact cache hit over another
    // construction. Prefer active strategy, then structural preference order.
    // Neither cache hit nor hint says that Runtime can safely install the plan.
    if expected_reuse<=1 && !cache.contains(e.at,suffix,pref){
        if let Some(a)=active.filter(|&s|cache.contains(e.at,suffix,s)){
            return (a,DecisionReason::CachedLowReuse)
        }
        for s in order(pref){
            if cache.contains(e.at,suffix,s){return (s,DecisionReason::CachedLowReuse)}
        }
    }
    (pref,reason)
}
fn owned_plan_bytes(p:&ObservationPlan)->Option<usize>{
    let s=p.stats();
    p.observation_entries().checked_mul(std::mem::size_of::<Rat>())?
        .checked_add(s.cert_payload_bytes)?.checked_add(s.runtime_coeff_payload_bytes)?
        .checked_add(s.initial_payload_bytes)
}
fn prepare(cache:&mut ObservationCache,epoch:usize,suffix:&[Matrix],strategy:Strategy,
           cap:usize,attempts:&mut Vec<Attempt>)->Option<(Arc<ObservationPlan>,bool,usize)>{
    let cache_hit=cache.contains(epoch,suffix,strategy);
    let p=match cache.compile_at(epoch,suffix.to_vec(),strategy){
        Ok(p)=>p,
        Err(e)=>{
            attempts.push(Attempt{strategy,cache_hit,owned_plan_payload_bytes:None,
              outcome:AttemptOutcome::CompileRejected(e)});
            return None
        }
    };
    let bytes=match owned_plan_bytes(&p){
        Some(b)=>b,None=>{
            attempts.push(Attempt{strategy,cache_hit,owned_plan_payload_bytes:None,
              outcome:AttemptOutcome::PayloadOverflow});
            return None
        }
    };
    if bytes>cap{
        attempts.push(Attempt{strategy,cache_hit,owned_plan_payload_bytes:Some(bytes),
         outcome:AttemptOutcome::PayloadRejected{owned_bytes:bytes,cap_bytes:cap}});
        return None
    }
    Some((p,cache_hit,bytes))
}
/// The wrapper owns exactly one Runtime; callers cannot replace its plan,
/// checkpoint, coordinate error/provenance, history, or cache with forged data.
pub struct AdaptiveRuntime {
    timeline:Arc<Timeline>,
    cache:ObservationCache,
    runtime:Runtime,
    config:AdaptiveConfig,
    strategy:Strategy,
    active_owned_plan_payload_bytes:usize,
}
impl std::fmt::Debug for AdaptiveRuntime{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.debug_struct("AdaptiveRuntime").field("runtime",&self.runtime)
            .field("strategy",&self.strategy).field("config",&self.config)
            .field("cache_stats",&self.cache.stats()).finish_non_exhaustive()
    }
}
impl AdaptiveRuntime {
    /// Start exactly from caller input x0. No approximation is performed at start.
    pub fn start(timeline:Arc<Timeline>,observations:Vec<Matrix>,x0:&[Rat],
                 config:AdaptiveConfig,initial_expected_reuse:usize)->AResult<(Self,Decision)>{
        let estimate=timeline.estimate_suffix(0,&observations).map_err(AdaptiveError::Estimate)?;
        let mut cache=ObservationCache::new(timeline.clone(),config.cache_capacity)
            .map_err(AdaptiveError::Configuration)?;
        let (preferred,reason)=recommend_strategy(&estimate,initial_expected_reuse);
        let mut attempts=Vec::with_capacity(3);
        for strategy in order(preferred){
            let Some((p,hit,bytes))=prepare(&mut cache,0,&observations,strategy,
                    config.max_owned_plan_payload_bytes,&mut attempts) else{continue};
            match Runtime::start_with_bound_intent(p,x0,config.retention,config.bound_intent){
                Ok(runtime)=>{
                    attempts.push(Attempt{strategy,cache_hit:hit,owned_plan_payload_bytes:Some(bytes),
                     outcome:AttemptOutcome::Selected});
                    let d=Decision{epoch:0,preferred,chosen:strategy,reason,bound_mode:runtime.bound_mode(),
                        expected_reuse:initial_expected_reuse,estimate,attempts,cache_hit:hit,
                        owned_plan_payload_bytes:bytes,switch:None};
                    return Ok((Self{timeline,cache,runtime,config,strategy,
                        active_owned_plan_payload_bytes:bytes},d))
                }
                Err(e)=>attempts.push(Attempt{strategy,cache_hit:hit,owned_plan_payload_bytes:Some(bytes),
                    outcome:AttemptOutcome::ExecutionRejected(e)}),
            }
        }
        Err(AdaptiveError::NoSafePlan{epoch:0,preferred,reason,attempts})
    }

    /// A complete suffix of requested observation matrices from current epoch
    /// to horizon. Bound mode remains unchanged during the whole request.
    pub fn switch(&mut self,suffix:Vec<Matrix>,request:AdaptiveRequest)->AResult<Decision>{
        let opts=request.switch_options().map_err(AdaptiveError::InvalidRequest)?;
        let epoch=self.runtime.time();
        let estimate=self.timeline.estimate_suffix(epoch,&suffix).map_err(AdaptiveError::Estimate)?;
        let (preferred,reason)=choose_preference(&estimate,&suffix,&self.cache,
                 request.expected_reuse,Some(self.strategy));
        let mut attempts=Vec::with_capacity(3);
        for strategy in order(preferred){
            let Some((p,hit,bytes))=prepare(&mut self.cache,epoch,&suffix,strategy,
                    self.config.max_owned_plan_payload_bytes,&mut attempts) else{continue};
            match self.runtime.switch(p,opts){
                Ok(report)=>{
                    // Runtime::switch has already committed atomically. Only now
                    // install successful wrapper metadata.
                    self.strategy=strategy;
                    self.active_owned_plan_payload_bytes=bytes;
                    attempts.push(Attempt{strategy,cache_hit:hit,owned_plan_payload_bytes:Some(bytes),
                        outcome:AttemptOutcome::Selected});
                    return Ok(Decision{epoch,preferred,chosen:strategy,reason,
                       bound_mode:self.runtime.bound_mode(),expected_reuse:request.expected_reuse,
                       estimate,attempts,cache_hit:hit,owned_plan_payload_bytes:bytes,switch:Some(report)})
                }
                Err(e)=>attempts.push(Attempt{strategy,cache_hit:hit,owned_plan_payload_bytes:Some(bytes),
                    outcome:AttemptOutcome::ExecutionRejected(e)}),
            }
        }
        Err(AdaptiveError::NoSafePlan{epoch,preferred,reason,attempts})
    }
    /// Separate explicit cost-mode transition. Never changes coordinate error.
    /// If reconstruction required for the new mode fails, both mode and intent
    /// remain unchanged. This is not coupled transactionally to a later switch.
    pub fn change_bound_intent(&mut self,intent:BoundIntent)->std::result::Result<(),RuntimeError>{
        self.runtime.change_bound_mode(intent.recommended_mode(self.config.retention))?;
        self.config.bound_intent=intent;
        Ok(())
    }
    pub fn runtime(&self)->&Runtime{&self.runtime}
    pub fn config(&self)->AdaptiveConfig{self.config}
    pub fn strategy(&self)->Strategy{self.strategy}
    pub fn active_owned_plan_payload_bytes(&self)->usize{self.active_owned_plan_payload_bytes}
    pub fn time(&self)->usize{self.runtime.time()}
    pub fn rank(&self)->usize{self.runtime.rank()}
    pub fn generation(&self)->u64{self.runtime.generation()}
    pub fn bound_mode(&self)->BoundMode{self.runtime.bound_mode()}
    pub fn tolerance(&self)->Rat{self.runtime.tolerance()}
    pub fn has_replay_source(&self)->bool{self.runtime.has_replay_source()}
    pub fn can_reconstruct_bound(&self)->bool{self.runtime.can_reconstruct_bound()}
    pub fn retained_bound_slots(&self)->usize{self.runtime.retained_bound_slots()}
    pub fn retained_input_slots(&self)->usize{self.runtime.retained_input_slots()}
    pub fn retained_checkpoint_slots(&self)->usize{self.runtime.retained_checkpoint_slots()}
    pub fn cache_stats(&self)->CacheStats{self.cache.stats()}
    pub fn clear_cache(&mut self){self.cache.clear()}
    pub fn observe(&self)->std::result::Result<Observation,RuntimeError>{self.runtime.observe()}
    pub fn advance(&mut self,input:&[Rat])->std::result::Result<(),RuntimeError>{self.runtime.advance(input)}
    pub fn refresh_checkpoint(&mut self)->std::result::Result<(),RuntimeError>{self.runtime.refresh_checkpoint()}
}
