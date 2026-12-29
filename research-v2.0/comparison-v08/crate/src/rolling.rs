//! Exact rolling observation choice from a declared finite, time-indexed family.
//! Dynamics are fixed and known; actual observation choices are revealed online.
use super::*;
use super::hybrid::{HybridRuntime,HybridError,HybridMode,HybridRetention,HybridSwitch};
use std::ops::Range;

pub const MAX_CANDIDATES_PER_EPOCH:usize=64;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RollingError {
    Shape,
    EmptyFamily { epoch:usize },
    CandidateLimit { epoch:usize },
    UnionRowLimit { epoch:usize },
    ModelLimit,
    WrongTimeline,
    EpochMismatch { expected:usize, actual:usize },
    InvalidCandidate { epoch:usize, id:usize },
    AlreadyRevealed { epoch:usize, chosen:usize, requested:usize },
    NotRevealed { epoch:usize },
    Compile(DynamicError),
    Hybrid(HybridError),
}
impl From<HybridError> for RollingError{
    fn from(e:HybridError)->Self{Self::Hybrid(e)}
}
pub type RollingResult<T>=std::result::Result<T,RollingError>;

#[derive(Debug)]
struct Layer {
    candidates:Vec<Matrix>,
    blocks:Vec<Range<usize>>,
    union:Matrix,
}
/// Immutable declared family. Candidate IDs are zero-based and epoch-local.
/// Concatenating all allowed C row blocks creates a sufficient exact contract
/// for arbitrary admissible future reveals, not a chosen future sequence.
#[derive(Debug)]
pub struct CandidateBank {
    timeline:Arc<Timeline>,
    layers:Vec<Layer>,
}
impl CandidateBank {
    pub fn new(timeline:Arc<Timeline>,families:Vec<Vec<Matrix>>)->RollingResult<Arc<Self>>{
        let base=&timeline.baseline;
        if families.len()!=base.h()+1{return Err(RollingError::Shape)}
        let mut entries=base.a.iter().chain(base.b.iter()).map(|m|m.data.len()).sum::<usize>();
        let mut layers=Vec::with_capacity(families.len());
        for(epoch,candidates) in families.into_iter().enumerate(){
            if candidates.is_empty(){return Err(RollingError::EmptyFamily{epoch})}
            if candidates.len()>MAX_CANDIDATES_PER_EPOCH{return Err(RollingError::CandidateLimit{epoch})}
            let n=base.n[epoch];
            let mut blocks=Vec::with_capacity(candidates.len());
            let mut data=Vec::new();
            let mut rows=0usize;
            for c in &candidates{
                if c.cols!=n{return Err(RollingError::Shape)}
                let next=rows.checked_add(c.rows).ok_or(RollingError::UnionRowLimit{epoch})?;
                if next>DIM_MAX{return Err(RollingError::UnionRowLimit{epoch})}
                entries=entries.checked_add(c.data.len()).ok_or(RollingError::ModelLimit)?;
                if entries>MODEL_ENTRIES_MAX{return Err(RollingError::ModelLimit)}
                blocks.push(rows..next);
                data.extend_from_slice(&c.data);
                rows=next;
            }
            layers.push(Layer{candidates,blocks,union:Matrix::new(rows,n,data).map_err(|_|RollingError::Shape)?});
        }
        Ok(Arc::new(Self{timeline,layers}))
    }
    pub fn horizon(&self)->usize{self.timeline.horizon()}
    pub fn belongs_to(&self,timeline:&Arc<Timeline>)->bool{Arc::ptr_eq(&self.timeline,timeline)}
    pub fn candidate_count(&self,epoch:usize)->Option<usize>{self.layers.get(epoch).map(|l|l.candidates.len())}
    pub fn candidate_rows(&self,epoch:usize,id:usize)->Option<usize>{
        self.layers.get(epoch)?.candidates.get(id).map(Matrix::rows)
    }
    pub fn union_rows(&self,epoch:usize)->Option<usize>{self.layers.get(epoch).map(|l|l.union.rows)}
    /// Number of rational entries in the union matrices, which equals the
    /// candidate matrix rational entries. This bank stores both copies.
    pub fn union_entries(&self)->usize{self.layers.iter().map(|l|l.union.data.len()).sum()}
    pub(crate) fn timeline(&self)->&Arc<Timeline>{&self.timeline}
    pub(crate) fn union_at(&self,epoch:usize)->Option<&Matrix>{Some(&self.layers.get(epoch)?.union)}
    pub(crate) fn candidate_at(&self,epoch:usize,id:usize)->Option<&Matrix>{self.layers.get(epoch)?.candidates.get(id)}
    pub(crate) fn block_at(&self,epoch:usize,id:usize)->Option<Range<usize>>{self.layers.get(epoch)?.blocks.get(id).cloned()}
    pub(crate) fn compile(&self,at:usize,strategy:Strategy)->RollingResult<Arc<ObservationPlan>>{
        if at>self.horizon(){return Err(RollingError::Compile(DynamicError::InvalidTime))}
        self.timeline.compile_at(at,self.layers[at..].iter().map(|l|l.union.clone()).collect(),strategy)
            .map_err(RollingError::Compile)
    }
}
/// Exact online run. The hybrid engine is private: public observations can
/// only be a selected current-family row block. No API for arbitrary C, direct
/// state import, future reveal, or caller-provided checkpoint/replay.
pub struct RollingRuntime {
    bank:Arc<CandidateBank>,
    hybrid:HybridRuntime,
    revealed:Option<usize>,
}
impl RollingRuntime {
    pub fn start(bank:Arc<CandidateBank>,x0:&[Rat])->RollingResult<Self>{
        Self::start_on(bank.timeline().clone(),bank,x0)
    }
    /// Optional explicit timeline binding. A separately created but numerically
    /// identical timeline is not the same run authority.
    pub fn start_on(timeline:Arc<Timeline>,bank:Arc<CandidateBank>,x0:&[Rat])->RollingResult<Self>{
        if !bank.belongs_to(&timeline){return Err(RollingError::WrongTimeline)}
        let hybrid=HybridRuntime::start(timeline,x0)?;
        Ok(Self{bank,hybrid,revealed:None})
    }
    pub fn time(&self)->usize{self.hybrid.time()}
    pub fn horizon(&self)->usize{self.bank.horizon()}
    pub fn mode(&self)->HybridMode{self.hybrid.mode()}
    pub fn rank(&self)->usize{self.hybrid.rank()}
    pub fn generation(&self)->u64{self.hybrid.generation()}
    pub fn retention(&self)->HybridRetention{self.hybrid.retention()}
    pub fn has_replay_source(&self)->bool{self.hybrid.has_replay_source()}
    pub fn retained_checkpoint_slots(&self)->usize{self.hybrid.retained_checkpoint_slots()}
    pub fn retained_input_slots(&self)->usize{self.hybrid.retained_input_slots()}
    pub fn logical_slots(&self)->usize{self.hybrid.logical_slots()}
    pub fn revealed_candidate(&self)->Option<usize>{self.revealed}
    pub fn active_strategy(&self)->Option<Strategy>{self.hybrid.active_plan().map(|p|p.strategy())}

    fn value(&self,id:usize)->RollingResult<Vec<Rat>>{
        let epoch=self.time();
        let c=self.bank.candidate_at(epoch,id).ok_or(RollingError::InvalidCandidate{epoch,id})?;
        match self.mode(){
            HybridMode::Direct=>Ok(self.hybrid.observe(c)?),
            HybridMode::Reduced=>{
                let union=self.hybrid.observe(self.bank.union_at(epoch).ok_or(RollingError::Shape)?)?;
                // Block boundaries are checked by private bank construction.
                Ok(union[self.bank.block_at(epoch,id).ok_or(RollingError::Shape)?].to_vec())
            }
        }
    }
    /// Reveal exactly one observation choice for this epoch. Repeating that
    /// choice is idempotent, but changing it is refused. Failed observation
    /// arithmetic does not commit the ID.
    pub fn reveal(&mut self,epoch:usize,id:usize)->RollingResult<Vec<Rat>>{
        let expected=self.time();
        if epoch!=expected{return Err(RollingError::EpochMismatch{expected,actual:epoch})}
        if id>=self.bank.layers[epoch].candidates.len(){return Err(RollingError::InvalidCandidate{epoch,id})}
        if let Some(chosen)=self.revealed{
            if chosen!=id{return Err(RollingError::AlreadyRevealed{epoch,chosen,requested:id})}
        }
        let result=self.value(id)?;
        self.revealed=Some(id);
        Ok(result)
    }
    pub fn observe(&self)->RollingResult<Vec<Rat>>{
        self.value(self.revealed.ok_or(RollingError::NotRevealed{epoch:self.time()})?)
    }
    /// Consume actual input only after the current candidate was revealed.
    /// A failed Hybrid advance keeps the current epoch and reveal intact.
    pub fn advance(&mut self,input:&[Rat])->RollingResult<()>{
        let at=self.time();
        if self.revealed.is_none(){return Err(RollingError::NotRevealed{epoch:at})}
        if at>=self.horizon(){return Err(HybridError::InvalidTime.into())}
        if input.len()!=self.bank.timeline().baseline.m[at]{
            return Err(HybridError::Computation(Error::Shape).into())
        }
        self.hybrid.advance(input)?;
        self.revealed=None;
        Ok(())
    }
    /// Compile an exact union suffix, not a selected future sequence.
    /// The genuine hybrid admission owns projection and recovery. Both the
    /// representation and any current revealed ID remain unchanged on failure.
    pub fn enter_reduced(&mut self,strategy:Strategy,retention:HybridRetention)->RollingResult<HybridSwitch>{
        let plan=self.bank.compile(self.time(),strategy)?;
        Ok(self.hybrid.enter_reduced(plan,retention)?)
    }
    pub fn enter_direct(&mut self)->RollingResult<HybridSwitch>{
        Ok(self.hybrid.enter_direct()?)
    }
}
impl std::fmt::Debug for RollingRuntime{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.debug_struct("RollingRuntime").field("hybrid",&self.hybrid)
            .field("revealed",&self.revealed).finish_non_exhaustive()
    }
}
