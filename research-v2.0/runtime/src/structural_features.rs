//! Cheap immutable-structure hints; no RREF, arithmetic certificates, state, or admission.
use super::{Timeline,Model,Matrix,Error,DynamicError,DynamicResult,Result,MODEL_ENTRIES_MAX,DIM_MAX};
use std::mem::size_of;

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct LayerEstimate {
    pub epoch:usize,
    pub state_dim:usize,
    pub retained_coordinates:usize,
    /// Bit j corresponds to absolute state coordinate j (<64).
    pub retained_coordinate_mask:u64,
    /// Zero at the terminal epoch (there is no A/B after the horizon).
    pub input_dim:usize,
    pub observation_rows:usize,
    pub observation_entries:usize,
    pub observation_nonzero:usize,
    pub zero_observation_rows:usize,
    pub singleton_observation_rows:usize,
    pub mixed_observation_rows:usize,
    /// Number of nonzero rows exactly equal (including signs and values) to an
    /// earlier nonzero row at this epoch. No proportionality or rank inference.
    pub duplicate_observation_rows:usize,
    pub full_a_nonzero:usize,
    pub full_b_nonzero:usize,
    pub coordinate_a_nonzero:usize,
    pub coordinate_b_nonzero:usize,
    /// Observation row scans plus selected-next A support row lookups.
    pub closure_row_visits:usize,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct SuffixEstimate {
    pub at:usize,
    pub horizon:usize,
    /// Absolute epoch order, layers[i].epoch==at+i. Nonempty.
    pub layers:Vec<LayerEstimate>,
    pub initial_state:usize,
    pub initial_coordinate:usize,
    pub full_state_slots:usize,
    pub coordinate_state_slots:usize,
    pub full_runtime_nonzero:usize,
    pub coordinate_runtime_nonzero:usize,
    pub observation_rows:usize,
    pub observation_entries:usize,
    pub observation_nonzero:usize,
    pub zero_observation_rows:usize,
    pub singleton_observation_rows:usize,
    pub mixed_observation_rows:usize,
    pub duplicate_observation_rows:usize,
    pub closure_row_visits:usize,
    /// Matches the conservative dimension proxy used by RowSpace compile.
    /// This is NOT a forecast of exact rank, runtime or arithmetic feasibility.
    pub rowspace_dense_work_proxy:usize,
    /// Proxy for coordinate compiler's scans, verification and dense selection.
    pub coordinate_dense_work_proxy:usize,
    /// Same proxy with full coordinate dimensions.
    pub full_dense_work_proxy:usize,
    /// Logical A support masks, B counts and per-transition totals. Excludes
    /// Vec headers, allocator, Arc and OnceLock overhead. Whole timeline once.
    pub structural_index_payload_bytes:usize,
}
#[derive(Debug)]
struct TransitionStructure {
    a_support:Vec<u64>,
    b_nnz:Vec<u8>,
    full_a_nnz:usize,
    full_b_nnz:usize,
}
#[derive(Debug)]
pub(super) struct DynamicsStructure {
    transitions:Vec<TransitionStructure>,
    payload_bytes:usize,
    dynamics_entries:usize,
}
fn add(a:usize,b:usize)->Result<usize>{a.checked_add(b).ok_or(Error::SizeLimit)}
fn mul(a:usize,b:usize)->Result<usize>{a.checked_mul(b).ok_or(Error::SizeLimit)}
fn sum(values:impl IntoIterator<Item=usize>)->Result<usize>{
    values.into_iter().try_fold(0usize,add)
}
fn mask(m:&Matrix,i:usize)->u64{
    let mut out=0u64;
    for j in 0..m.cols{if !m.at(i,j).is_zero(){out|=1u64<<j}}
    out
}
fn for_bits(mut mask:u64,mut visit:impl FnMut(usize)->Result<()>)->Result<()>{
    while mask!=0{
        let i=mask.trailing_zeros() as usize;mask&=mask-1;visit(i)?;
    }
    Ok(())
}
impl DynamicsStructure {
    fn build(base:&Model)->Self {
        // Every Model is immutable and its dimension/entry budgets are checked
        // at construction. DIM_MAX<=64, so all following index widths, total
        // counts and multiplications are bounded statically by the model budget.
        debug_assert!(DIM_MAX<=64);
        let mut transitions=Vec::with_capacity(base.h());
        let mut payload_bytes=0usize;
        let mut dynamics_entries=0usize;
        for t in 0..base.h() {
            let a=&base.a[t];let b=&base.b[t];
            let a_support=(0..a.rows).map(|i|mask(a,i)).collect::<Vec<_>>();
            let b_nnz=(0..b.rows).map(|i|mask(b,i).count_ones() as u8).collect::<Vec<_>>();
            let full_a_nnz=a_support.iter().map(|m|m.count_ones() as usize).sum::<usize>();
            let full_b_nnz=b_nnz.iter().map(|&n|n as usize).sum::<usize>();
            payload_bytes+=a_support.len()*size_of::<u64>()+b_nnz.len()*size_of::<u8>()+2*size_of::<usize>();
            dynamics_entries+=a.data.len()+b.data.len();
            transitions.push(TransitionStructure{a_support,b_nnz,full_a_nnz,full_b_nnz});
        }
        debug_assert!(dynamics_entries<=MODEL_ENTRIES_MAX);
        Self{transitions,payload_bytes,dynamics_entries}
    }
}
fn rowspace_proxy(obs:usize,n:usize,next:usize,inp:usize)->Result<usize>{
    // Same as Plan::certified_suffix(Strategy::RowSpace) guard, with no rank guess.
    sum([mul(mul(mul(6,add(obs,next)?)?,n)?,n)?,
         mul(mul(mul(2,next)?,next)?,n)?,
         mul(mul(next,next)?,inp)?])
}
fn coordinate_proxy(obs:usize,n:usize,kept:usize,next:usize,inp:usize)->Result<usize>{
    // v0.4 construction counts dense visits to C and selected A (closure and
    // verification), factor select and Sparse::from visits, unit basis writes.
    // The last n+kept+next adds mask/coordinate row overhead as a distinct
    // scalar visit hint; it does not model alloc or runtime factor switching.
    sum([mul(2,add(mul(obs,n)?,mul(next,n)?)?)?,
         mul(2,sum([mul(obs,kept)?,mul(next,kept)?,mul(next,inp)?])?)?,
         mul(kept,n)?,n,kept,next])
}
impl Timeline {
    /// Is the immutable, per-timeline structural index already warm?
    pub fn structural_index_ready(&self)->bool{self.structure.get().is_some()}
    /// Derive exact structural counts for an absolute suffix and cheap work
    /// hints from those counts. Invalid requests are rejected before touching
    /// the index, and no plan/cache entry/reduced-state is created. Index
    /// construction is paid on the first successful estimator call and reused
    /// for every request on this immutable timeline, not across other timelines.
    pub fn estimate_suffix(&self,at:usize,suffix:&[Matrix])->DynamicResult<SuffixEstimate>{
        let base=&self.baseline;let h=base.h();
        if at>h{return Err(DynamicError::InvalidTime)}
        if suffix.len()!=h-at+1||suffix.iter().zip(&base.n[at..]).any(|(c,&n)|c.cols!=n){
            return Err(Error::Shape.into())
        }
        // Match compile_at model payload guard; check before index creation.
        let obs_entries=sum(suffix.iter().map(|c|c.data.len()))?;
        let dyn_entries=sum(base.a.iter().chain(base.b.iter()).map(|m|m.data.len()))?;
        if add(obs_entries,dyn_entries)?>MODEL_ENTRIES_MAX{return Err(Error::SizeLimit.into())}
        let index=self.structure.get_or_init(||DynamicsStructure::build(base));
        debug_assert_eq!(index.dynamics_entries,dyn_entries);
        let mut layers=Vec::with_capacity(suffix.len());
        let mut next_mask=0u64;
        let mut est=SuffixEstimate{
            at,horizon:h,layers:Vec::new(),initial_state:base.n[at],initial_coordinate:0,
            full_state_slots:0,coordinate_state_slots:0,full_runtime_nonzero:0,coordinate_runtime_nonzero:0,
            observation_rows:0,observation_entries:0,observation_nonzero:0,zero_observation_rows:0,
            singleton_observation_rows:0,mixed_observation_rows:0,duplicate_observation_rows:0,
            closure_row_visits:0,rowspace_dense_work_proxy:0,coordinate_dense_work_proxy:0,
            full_dense_work_proxy:0,structural_index_payload_bytes:index.payload_bytes,
        };
        for t in (at..=h).rev(){
            let c=&suffix[t-at];let n=base.n[t];
            let mut kept=0u64;
            let mut obs_nnz=0usize;
            let(mut zero,mut singleton,mut mixed,mut duplicate)=(0usize,0usize,0usize,0usize);
            // Exact equality after support match: no hash collision and no
            // rational work; retain only distinct nonzero rows in the scratch.
            let mut distinct=Vec::<(u64,usize)>::new();
            for i in 0..c.rows{
                let m=mask(c,i);kept|=m;
                let nnz=m.count_ones() as usize;obs_nnz=add(obs_nnz,nnz)?;
                if nnz==0{zero=add(zero,1)?;continue}
                if nnz==1{singleton=add(singleton,1)?;}else{mixed=add(mixed,1)?;}
                let row=&c.data[i*n..(i+1)*n];
                if distinct.iter().any(|&(m0,i0)|m0==m&&&c.data[i0*n..(i0+1)*n]==row){
                    duplicate=add(duplicate,1)?;
                }else{distinct.push((m,i));}
            }
            let(mut full_a,mut full_b,mut coord_a,mut coord_b,mut inp,mut visits)=(0usize,0usize,0usize,0usize,0usize,c.rows);
            let next_count=next_mask.count_ones() as usize;
            if t<h{
                let d=&index.transitions[t];
                full_a=d.full_a_nnz;full_b=d.full_b_nnz;inp=base.m[t];
                visits=add(visits,next_count)?;
                for_bits(next_mask,|i|{
                    let support=d.a_support[i];kept|=support;
                    coord_a=add(coord_a,support.count_ones() as usize)?;
                    coord_b=add(coord_b,d.b_nnz[i] as usize)?;
                    Ok(())
                })?;
            }
            let retained=kept.count_ones() as usize;
            debug_assert!(retained<=n);
            let layer=LayerEstimate{
                epoch:t,state_dim:n,retained_coordinates:retained,retained_coordinate_mask:kept,
                input_dim:inp,observation_rows:c.rows,observation_entries:c.data.len(),
                observation_nonzero:obs_nnz,zero_observation_rows:zero,singleton_observation_rows:singleton,
                mixed_observation_rows:mixed,duplicate_observation_rows:duplicate,full_a_nonzero:full_a,
                full_b_nonzero:full_b,coordinate_a_nonzero:coord_a,coordinate_b_nonzero:coord_b,closure_row_visits:visits,
            };
            macro_rules! acc {($f:ident,$v:expr)=>{est.$f=add(est.$f,$v)?}}
            acc!(full_state_slots,n);acc!(coordinate_state_slots,retained);
            acc!(full_runtime_nonzero,sum([full_a,full_b,obs_nnz])?);
            acc!(coordinate_runtime_nonzero,sum([coord_a,coord_b,obs_nnz])?);
            acc!(observation_rows,c.rows);acc!(observation_entries,c.data.len());acc!(observation_nonzero,obs_nnz);
            acc!(zero_observation_rows,zero);acc!(singleton_observation_rows,singleton);
            acc!(mixed_observation_rows,mixed);acc!(duplicate_observation_rows,duplicate);acc!(closure_row_visits,visits);
            let next_dim=if t<h{base.n[t+1]}else{0};
            acc!(rowspace_dense_work_proxy,rowspace_proxy(c.rows,n,next_dim,inp)?);
            acc!(coordinate_dense_work_proxy,coordinate_proxy(c.rows,n,retained,next_count,inp)?);
            acc!(full_dense_work_proxy,coordinate_proxy(c.rows,n,n,next_dim,inp)?);
            layers.push(layer);next_mask=kept;
        }
        layers.reverse();est.initial_coordinate=layers[0].retained_coordinates;est.layers=layers;
        Ok(est)
    }
}
