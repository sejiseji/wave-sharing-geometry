//! Narrow research facade. Numeric domains are deliberately not interchangeable.
#![forbid(unsafe_code)]
use std::{fmt,sync::atomic::{AtomicU64,Ordering}};
use dcws_exact_trial as exact;
use dcws_exact_trial::difference::{DPlan,Mode,SupportDirect,ExactCache};
use wsg_core as float;
use wsg_temporal_factor as temporal;
const MAX_VERTICES:usize=256;
const MAX_FLOAT_H:usize=256;
const MAX_FLOAT_EVENTS:usize=4096;
const MAX_TEMPLATE_USES:usize=4096;
#[derive(Debug)]
pub enum Error{
 InvalidInput,ContractMismatch,SizeLimit,BudgetExceeded,Overflow,UnsupportedNumericContract,
 Core(float::Error),Exact(exact::Error),Temporal(temporal::Error),EmpiricalToleranceExceeded,
}
impl From<float::Error> for Error{fn from(x:float::Error)->Self{Self::Core(x)}}
impl From<exact::Error> for Error{fn from(x:exact::Error)->Self{Self::Exact(x)}}
impl From<temporal::Error> for Error{fn from(x:temporal::Error)->Self{Self::Temporal(x)}}
impl fmt::Display for Error{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{write!(f,"{self:?}")}}
impl std::error::Error for Error{}
pub type Result<T>=std::result::Result<T,Error>;
fn mul(a:usize,b:usize)->Result<usize>{a.checked_mul(b).ok_or(Error::Overflow)}
fn add(a:usize,b:usize)->Result<usize>{a.checked_add(b).ok_or(Error::Overflow)}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub struct Version(pub u64);
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub struct Stamp{version:Version,instance:u64}
impl Stamp{pub fn version(self)->Version{self.version}}
static NEXT_INSTANCE:AtomicU64=AtomicU64::new(1);
fn stamp(version:Version)->Result<Stamp>{
 let mut instance=NEXT_INSTANCE.load(Ordering::Relaxed);
 loop{
  let next=instance.checked_add(1).ok_or(Error::Overflow)?;
  match NEXT_INSTANCE.compare_exchange_weak(instance,next,Ordering::Relaxed,Ordering::Relaxed){Ok(_)=>break,Err(v)=>instance=v}
 }
 Ok(Stamp{version,instance})
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ObservationSpec{sources:Vec<usize>,receivers:Vec<usize>,horizon:usize}
impl ObservationSpec{
 pub fn new(sources:&[usize],receivers:&[usize],horizon:usize)->Result<Self>{
  if horizon==0||horizon>MAX_FLOAT_H||sources.is_empty()||receivers.is_empty()||sources.len()>MAX_VERTICES||receivers.len()>MAX_VERTICES{return Err(Error::InvalidInput)}
  for x in [sources,receivers]{
   let mut q=x.to_vec();q.sort_unstable();if q.windows(2).any(|w|w[0]==w[1]){return Err(Error::InvalidInput)}
  }
  Ok(Self{sources:sources.to_vec(),receivers:receivers.to_vec(),horizon})
 }
 fn validate(&self,n:usize,limit:usize)->Result<()>{
  if self.horizon>limit||self.sources.iter().chain(&self.receivers).any(|&i|i>=n){return Err(Error::InvalidInput)}
  Ok(())
 }
 pub fn sources(&self)->&[usize]{&self.sources}
 pub fn receivers(&self)->&[usize]{&self.receivers}
 pub fn horizon(&self)->usize{self.horizon}
 pub fn value_count(&self)->usize{self.horizon*self.receivers.len()}
}
/// Candidate admission is domain-specific; no numeric coercion or float certification.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NumericContract{ExactDyadic,CertifiedDyadicInterval,FloatEmpirical,CertifiedFloat}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[allow(non_camel_case_types)]
pub enum Candidate{ExactDirect,ExactSupport,ExactBank,CertifiedDirect,BRR,DCWS,DCWS_BRR,CCR,PublicCQWS,TemporalFloat}
pub fn admit(kind:NumericContract,mode:Candidate)->Result<()>{
 let ok=match kind{
  NumericContract::ExactDyadic=>matches!(mode,Candidate::ExactDirect|Candidate::ExactSupport|Candidate::ExactBank),
  NumericContract::CertifiedDyadicInterval=>matches!(mode,Candidate::CertifiedDirect|Candidate::BRR|Candidate::DCWS|Candidate::DCWS_BRR|Candidate::CCR),
  NumericContract::FloatEmpirical=>matches!(mode,Candidate::PublicCQWS|Candidate::TemporalFloat),
  NumericContract::CertifiedFloat=>false,
 };if ok{Ok(())}else{Err(Error::UnsupportedNumericContract)}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct LogicalBudget(pub usize); // this is not a hard RSS/peak memory budget.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct DyadicBudget{num:i128}
impl DyadicBudget{
 pub fn new_q8(num:i128)->Result<Self>{if !(0..=exact::MAX_BUDGET).contains(&num){return Err(Error::InvalidInput)}Ok(Self{num})}
 pub fn numerator_q8(self)->i128{self.num}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct DyadicEvent{source:usize,delay:usize,gain_q8:i128}
impl DyadicEvent{
 pub fn new(source:usize,delay:usize,gain_q8:i128)->Result<Self>{
  if !(-exact::MAX_GAIN..=exact::MAX_GAIN).contains(&gain_q8){return Err(Error::InvalidInput)}
  Ok(Self{source,delay,gain_q8})
 }
}
fn exact_events(spec:&ObservationSpec,e:&[DyadicEvent])->Result<Vec<exact::Event>>{
 if e.len()>exact::MAX_EVENTS||e.iter().any(|x|x.delay>=spec.horizon||!spec.sources.contains(&x.source)){return Err(Error::InvalidInput)}
 Ok(e.iter().map(|x|exact::Event{source:x.source,delay:x.delay,gain:x.gain_q8}).collect())
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct DyadicSample{num:i128,exp:u32}
impl DyadicSample{
 pub fn numerator(self)->i128{self.num}
 pub fn denominator_exponent(self)->u32{self.exp}
 /// Display-only approximation; never used for certificate decisions.
 pub fn as_f64_approx(self)->f64{self.num as f64/2f64.powi(self.exp as i32)}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct CertifiedInterval{center:DyadicSample,radius:i128}
impl CertifiedInterval{
 pub fn center(self)->DyadicSample{self.center}
 pub fn radius_num(self)->i128{self.radius}
 pub fn lower(self)->Result<DyadicSample>{
  Ok(DyadicSample{num:self.center.num.checked_sub(self.radius).ok_or(Error::Overflow)?,exp:self.center.exp})
 }
 pub fn upper(self)->Result<DyadicSample>{
  Ok(DyadicSample{num:self.center.num.checked_add(self.radius).ok_or(Error::Overflow)?,exp:self.center.exp})
 }
 pub fn is_exact(self)->bool{self.radius==0}
}
fn sample(num:i128,t:usize)->DyadicSample{DyadicSample{num,exp:exact::K*t as u32+exact::G}}
fn samples(v:Vec<i128>,spec:&ObservationSpec)->Vec<DyadicSample>{v.into_iter().enumerate().map(|(i,n)|sample(n,i/spec.receivers.len())).collect()}
#[derive(Debug)]
pub struct ExactOutput{pub values:Vec<DyadicSample>,pub structural_zero_no_solve:bool,pub direct_solves:usize}
#[derive(Debug)]
pub struct CertifiedOutput{pub intervals:Vec<CertifiedInterval>,pub fallback_values:usize}
#[derive(Debug)]
pub struct ExactModel{stamp:Stamp,q:exact::Q}
impl ExactModel{
 pub fn from_q(version:Version,q:exact::Q)->Result<Self>{Ok(Self{stamp:stamp(version)?,q})}
 pub fn ring(version:Version,n:usize,weight_num:i128,edges:&[(usize,usize,i128)],diagonal:&[(usize,i128)])->Result<Self>{
  Self::from_q(version,exact::Q::ring(n,weight_num,edges,diagonal)?)
 }
 pub fn stamp(&self)->Stamp{self.stamp}
 pub fn vertex_count(&self)->usize{self.q.n()}
 pub fn contract(&self,spec:ObservationSpec)->Result<ExactContract>{
  spec.validate(self.q.n(),exact::MAX_H)?;Ok(ExactContract{model:self.stamp,spec})
 }
 pub fn certified_contract(&self,surrogate:&Self,spec:ObservationSpec,budget:DyadicBudget)->Result<CertifiedContract>{
  spec.validate(self.q.n(),exact::MAX_H)?;if self.q.n()!=surrogate.q.n(){return Err(Error::InvalidInput)}
  Ok(CertifiedContract{actual:self.stamp,surrogate:surrogate.stamp,spec,budget})
 }
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ExactContract{model:Stamp,spec:ObservationSpec}
impl ExactContract{pub fn spec(&self)->&ObservationSpec{&self.spec}}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct CertifiedContract{actual:Stamp,surrogate:Stamp,spec:ObservationSpec,budget:DyadicBudget}
impl CertifiedContract{pub fn spec(&self)->&ObservationSpec{&self.spec}pub fn budget(&self)->DyadicBudget{self.budget}}
/// Retained logical data estimate; budget preflight conservative, no RAM/CPU guarantees.
fn bank_upper(spec:&ObservationSpec)->Result<usize>{
 let p=mul(spec.sources.len(),spec.receivers.len())?;
 add(mul(p,add(mul(spec.horizon,16)?,64)?)?,mul(add(spec.sources.len(),spec.receivers.len())?,8)?)
}
fn certified_upper(n:usize,spec:&ObservationSpec)->Result<usize>{
 let h=spec.horizon;let p=mul(spec.sources.len(),spec.receivers.len())?;
 let endpoints=add(spec.sources.len(),spec.receivers.len())?;
 // Sufficient bound for either ECWS/BRR or the dense per-pair CCR logical table.
 add(add(mul(mul(n,h)?,16)?,mul(mul(p,h)?,16)?)?,
  add(add(mul(mul(endpoints+1,h)?,16)?,mul(p,16)?)?,mul(endpoints*3,8)? )?)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ExactMethod{Direct,Support,Cache,AutoSafe}
enum ExactImpl<'a>{Direct,Support(SupportDirect<'a>),Cache(ExactCache<'a>)}
pub struct ExactPlan<'a>{model:&'a ExactModel,contract:ExactContract,inner:ExactImpl<'a>,method:ExactMethod,logical:usize}
impl<'a> ExactPlan<'a>{
 pub fn prepare(model:&'a ExactModel,contract:&ExactContract,method:ExactMethod,logical:LogicalBudget,symmetry:Option<&[usize]>)->Result<Self>{
  if model.stamp!=contract.model{return Err(Error::ContractMismatch)}let s=&contract.spec;
  if symmetry.is_some()&&method!=ExactMethod::Cache{return Err(Error::InvalidInput)}
  let (inner,chosen,held)=match method{
   ExactMethod::Direct=>(ExactImpl::Direct,ExactMethod::Direct,0),
   ExactMethod::Support|ExactMethod::AutoSafe=>{
    let upper=add(mul(mul(s.sources.len(),s.receivers.len())?,8)?,mul(add(s.sources.len(),s.receivers.len())?,8)?)?;
    if upper>logical.0{
     if method==ExactMethod::AutoSafe{(ExactImpl::Direct,ExactMethod::Direct,0)}else{return Err(Error::BudgetExceeded)}
    }else{let p=SupportDirect::prepare(&model.q,&s.sources,&s.receivers,s.horizon)?;let n=p.logical_bytes();(ExactImpl::Support(p),ExactMethod::Support,n)}
   },
   ExactMethod::Cache=>{
    if bank_upper(s)?>logical.0{return Err(Error::BudgetExceeded)}
    let p=ExactCache::prepare(&model.q,&s.sources,&s.receivers,s.horizon,symmetry)?;let n=p.logical_bytes();(ExactImpl::Cache(p),ExactMethod::Cache,n)
   },
  };
  if held>logical.0{return Err(Error::BudgetExceeded)}
  Ok(Self{model,contract:contract.clone(),inner,method:chosen,logical:held})
 }
 pub fn chosen_method(&self)->ExactMethod{self.method}
 pub fn logical_bytes(&self)->usize{self.logical}
 pub fn query(&self,contract:&ExactContract,e:&[DyadicEvent])->Result<ExactOutput>{
  if contract!=&self.contract{return Err(Error::ContractMismatch)}
  let s=&contract.spec;let e=exact_events(s,e)?;
  let (v,zero,solves)=match &self.inner{
   ExactImpl::Direct=>(exact::direct(&self.model.q,s.horizon,&e,&s.receivers)?,false,1),
   ExactImpl::Support(p)=>{let(v,solved)=p.query_values(&e)?;(v,!solved,usize::from(solved))},
   ExactImpl::Cache(p)=>(p.query(&e)?,false,0),
  };
  Ok(ExactOutput{values:samples(v,s),structural_zero_no_solve:zero,direct_solves:solves})
 }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[allow(non_camel_case_types)]
pub enum CertifiedMethod{Direct,BRR,DCWS,DCWS_BRR,CCR,AutoSafe}
enum CertifiedImpl<'a>{Direct,Brr(exact::Plan<'a>),Difference(DPlan<'a>)}
pub struct CertifiedPlan<'a>{
 actual:&'a ExactModel,contract:CertifiedContract,inner:CertifiedImpl<'a>,method:CertifiedMethod,logical:usize,
}
impl<'a> CertifiedPlan<'a>{
 pub fn prepare(actual:&'a ExactModel,surrogate:&'a ExactModel,contract:&CertifiedContract,method:CertifiedMethod,logical:LogicalBudget)->Result<Self>{
  if actual.stamp!=contract.actual||surrogate.stamp!=contract.surrogate{return Err(Error::ContractMismatch)}
  let s=&contract.spec;
  let (inner,chosen,held)=match method{
   CertifiedMethod::Direct|CertifiedMethod::AutoSafe=>(CertifiedImpl::Direct,CertifiedMethod::Direct,0),
   CertifiedMethod::BRR=>{
    if certified_upper(actual.q.n(),s)?>logical.0{return Err(Error::BudgetExceeded)}
    let p=exact::Plan::prepare_bidir(&actual.q,&surrogate.q,&s.sources,&s.receivers,s.horizon)?;
    let l=p.logical_bytes();(CertifiedImpl::Brr(p),method,l)
   },
   _=>{
    if certified_upper(actual.q.n(),s)?>logical.0{return Err(Error::BudgetExceeded)}
    let mode=match method{CertifiedMethod::DCWS=>Mode::Cutoff,CertifiedMethod::DCWS_BRR=>Mode::CutoffBrr,_=>Mode::Cone};
    let p=DPlan::prepare(&actual.q,&surrogate.q,&s.sources,&s.receivers,s.horizon,mode)?;
    let l=p.logical_bytes();(CertifiedImpl::Difference(p),method,l)
   }
  };
  if held>logical.0{return Err(Error::BudgetExceeded)}
  Ok(Self{actual,contract:contract.clone(),inner,method:chosen,logical:held})
 }
 pub fn chosen_method(&self)->CertifiedMethod{self.method}
 pub fn logical_bytes(&self)->usize{self.logical}
 pub fn query(&self,contract:&CertifiedContract,e:&[DyadicEvent])->Result<CertifiedOutput>{
  if contract!=&self.contract{return Err(Error::ContractMismatch)}
  let s=&contract.spec;let e=exact_events(s,e)?;let budget=contract.budget.num;
  let (values,bounds,expected_fallback)=match &self.inner{
   CertifiedImpl::Direct=>{let v=exact::direct(&self.actual.q,s.horizon,&e,&s.receivers)?;let n=v.len();(v,vec![Some(0);n],0)},
   CertifiedImpl::Brr(p)=>{let r=p.query(&e,&s.receivers,budget,exact::Strategy::Bidirectional)?;(r.values,r.bounds.into_iter().map(Some).collect(),r.fallback_values)},
   CertifiedImpl::Difference(p)=>{let r=p.query(&e,budget)?;(r.values,r.raw_bounds,r.fallback_values)},
  };
  if values.len()!=s.value_count()||bounds.len()!=values.len(){return Err(Error::ContractMismatch)}
  let mut intervals=Vec::with_capacity(values.len());let mut fallback=0;
  for (i,(v,b)) in values.into_iter().zip(bounds.into_iter()).enumerate(){
   let t=i/s.receivers.len();let lim=budget.checked_mul(exact::denom(t)?).ok_or(Error::Overflow)?;
   // The underlying immutable solver contract guarantees a direct value where the raw
   // surrogate bound is absent or exceeds budget. Radius zero ONLY for those fallbacks.
   let radius=match b{Some(b) if b>=0&&b<=lim=>b,Some(b) if b<0=>return Err(Error::ContractMismatch),_=>{fallback+=1;0}};
   let x=CertifiedInterval{center:sample(v,t),radius};x.lower()?;x.upper()?;intervals.push(x);
  }
  if fallback!=expected_fallback{return Err(Error::ContractMismatch)}
  Ok(CertifiedOutput{intervals,fallback_values:fallback})
 }
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct FloatEvent{source:usize,delay:usize,gain:f64}
impl FloatEvent{
 pub fn new(source:usize,delay:usize,gain:f64)->Result<Self>{if !gain.is_finite(){return Err(Error::InvalidInput)}Ok(Self{source,delay,gain})}
}
fn float_events(spec:&ObservationSpec,e:&[FloatEvent])->Result<Vec<float::Event>>{
 if e.len()>MAX_FLOAT_EVENTS||e.iter().any(|x|x.delay>=spec.horizon||!spec.sources.contains(&x.source)){return Err(Error::InvalidInput)}
 Ok(e.iter().map(|x|float::Event{source:x.source,delay:x.delay,gain:x.gain}).collect())
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub enum FloatEvidence{
 /// Finite results only, no error certificate or empirical reference comparison.
 FiniteOnly,
 /// Compared on this exact query only. Not an interval or forward-error proof.
 EmpiricalAgainstDirect{max_abs_difference:f64,tolerance:f64,compared_values:usize},
}
#[derive(Debug)]
pub struct FloatOutput{pub values:Vec<f64>,pub evidence:FloatEvidence}
fn finite_output(v:Vec<f64>,spec:&ObservationSpec)->Result<FloatOutput>{
 if v.len()!=spec.value_count()||v.iter().any(|x|!x.is_finite()){return Err(Error::InvalidInput)}
 Ok(FloatOutput{values:v,evidence:FloatEvidence::FiniteOnly})
}
fn compared(mut y:FloatOutput,reference:Vec<f64>,tol:f64)->Result<FloatOutput>{
 if !tol.is_finite()||tol<0.||reference.len()!=y.values.len(){return Err(Error::InvalidInput)}
 let mut err=0f64;for (&a,&b) in y.values.iter().zip(&reference){let e=(a-b).abs();if !e.is_finite(){return Err(Error::EmpiricalToleranceExceeded)}err=err.max(e);}
 if err>tol{return Err(Error::EmpiricalToleranceExceeded)}
 y.evidence=FloatEvidence::EmpiricalAgainstDirect{max_abs_difference:err,tolerance:tol,compared_values:reference.len()};Ok(y)
}
pub use wsg_core::Strategy as FloatStrategy;
#[derive(Debug)]
pub struct FloatModel{stamp:Stamp,core:float::Model}
impl FloatModel{
 pub fn new(version:Version,n:usize,edges:&[(usize,usize,f64)],beta:f64)->Result<Self>{
  if n>MAX_VERTICES{return Err(Error::SizeLimit)}
  Ok(Self{stamp:stamp(version)?,core:float::Model::new(n,edges,beta)?})
 }
 pub fn stamp(&self)->Stamp{self.stamp}
 pub fn contract(&self,spec:ObservationSpec)->Result<FloatContract>{
  spec.validate(self.core.vertex_count(),MAX_FLOAT_H)?;Ok(FloatContract{model:self.stamp,spec})
 }
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct FloatContract{model:Stamp,spec:ObservationSpec}
impl FloatContract{pub fn spec(&self)->&ObservationSpec{&self.spec}}
pub struct FloatPlan<'a>{model:&'a FloatModel,contract:FloatContract,core:float::Prepared}
impl<'a>FloatPlan<'a>{
 pub fn prepare(model:&'a FloatModel,contract:&FloatContract,mode:FloatStrategy,logical:LogicalBudget,expected_queries:usize,symmetries:&[Vec<usize>])->Result<Self>{
  if model.stamp!=contract.model{return Err(Error::ContractMismatch)}let s=&contract.spec;
  let core=model.core.prepare(&s.sources,&s.receivers,s.horizon,symmetries,mode,logical.0,expected_queries)?;
  Ok(Self{model,contract:contract.clone(),core})
 }
 pub fn stats(&self)->&float::Stats{self.core.stats()}
 pub fn query(&self,contract:&FloatContract,e:&[FloatEvent])->Result<FloatOutput>{
  if contract!=&self.contract{return Err(Error::ContractMismatch)}let ev=float_events(&contract.spec,e)?;
  finite_output(self.core.query(&self.model.core,&ev)?,&contract.spec)
 }
 pub fn query_compared(&self,contract:&FloatContract,e:&[FloatEvent],tol:f64)->Result<FloatOutput>{
  if !tol.is_finite()||tol<0.{return Err(Error::InvalidInput)}
  let y=self.query(contract,e)?;let s=&contract.spec;let ev=float_events(s,e)?;
  let direct=self.model.core.direct(&s.sources,&s.receivers,s.horizon,&ev)?;
  compared(y,direct,tol)
 }
}
pub use wsg_temporal_factor::Key as TemplateKey;
#[derive(Debug)]
pub struct TemplateInput{pub key:TemplateKey,pub samples:Vec<f64>}
#[derive(Debug)]
pub struct TemporalCatalog{stamp:Stamp,inner:temporal::Catalog,keys:Vec<TemplateKey>}
impl TemporalCatalog{
 pub fn new(version:Version,values:Vec<TemplateInput>)->Result<Self>{
  if values.len()>temporal::MAX_TEMPLATES||values.iter().any(|x|x.samples.len()>MAX_FLOAT_H){return Err(Error::SizeLimit)}
  let mut keys=values.iter().map(|x|x.key).collect::<Vec<_>>();keys.sort_unstable();
  let vals=values.iter().map(|x|temporal::Template::new(x.key,&x.samples)).collect::<std::result::Result<Vec<_>,_>>()?;
  Ok(Self{stamp:stamp(version)?,inner:temporal::Catalog::new(vals)?,keys})
 }
 pub fn stamp(&self)->Stamp{self.stamp}
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct TemporalContract{base:FloatContract,catalog:Stamp,pairs:Vec<(usize,TemplateKey)>}
impl TemporalContract{pub fn spec(&self)->&ObservationSpec{&self.base.spec}}
impl FloatPlan<'_>{
 pub fn temporal_contract(&self,catalog:&TemporalCatalog,pairs:&[(usize,TemplateKey)])->Result<TemporalContract>{
  if pairs.is_empty()||pairs.len()>temporal::MAX_PAIRS||pairs.iter().any(|(s,k)|!self.contract.spec.sources.contains(s)||catalog.keys.binary_search(k).is_err()){return Err(Error::InvalidInput)}
  let mut pairs=pairs.to_vec();pairs.sort_unstable();if pairs.windows(2).any(|x|x[0]==x[1]){return Err(Error::InvalidInput)}
  Ok(TemporalContract{base:self.contract.clone(),catalog:catalog.stamp,pairs})
 }
}
#[derive(Clone,Copy,Debug)]
pub struct TemporalUse{source:usize,key:TemplateKey,onset:usize,gain:f64}
impl TemporalUse{
 pub fn new(source:usize,key:TemplateKey,onset:usize,gain:f64)->Result<Self>{
  if !gain.is_finite(){return Err(Error::InvalidInput)}Ok(Self{source,key,onset,gain})
 }
}
fn uses(c:&TemporalContract,v:&[TemporalUse])->Result<Vec<temporal::Use>>{
 if v.len()>MAX_TEMPLATE_USES||v.iter().any(|x|x.onset>=c.base.spec.horizon||c.pairs.binary_search(&(x.source,x.key)).is_err()){return Err(Error::InvalidInput)}
 Ok(v.iter().map(|x|temporal::Use{source:x.source,key:x.key,onset:x.onset,gain:x.gain}).collect())
}
pub struct TemporalPlan<'p>{
 model:&'p FloatModel,prepared:&'p float::Prepared,catalog:&'p TemporalCatalog,
 contract:TemporalContract,inner:temporal::Temporal<'p>,
}
impl<'p>TemporalPlan<'p>{
 pub fn prepare<'m:'p>(base:&'p FloatPlan<'m>,catalog:&'p TemporalCatalog,contract:&TemporalContract,extra_logical:LogicalBudget)->Result<Self>{
  if contract.base!=base.contract||contract.catalog!=catalog.stamp{return Err(Error::ContractMismatch)}
  let p=contract.pairs.iter().map(|&(source,key)|temporal::Pair{source,key}).collect::<Vec<_>>();
  let inner=temporal::Temporal::new(&base.model.core,&base.core,&catalog.inner,&p,extra_logical.0)?;
  Ok(Self{model:base.model,prepared:&base.core,catalog,contract:contract.clone(),inner})
 }
 pub fn stats(&self)->&temporal::Stats{self.inner.stats()}
 pub fn total_core_and_temporal_logical_bytes(&self)->Result<usize>{add(self.prepared.stats().logical_bytes,self.inner.stats().logical_bytes)}
 pub fn query(&self,contract:&TemporalContract,v:&[TemporalUse])->Result<FloatOutput>{
  if contract!=&self.contract{return Err(Error::ContractMismatch)}
  let v=uses(contract,v)?;finite_output(self.inner.query(&v)?,&contract.base.spec)
 }
 pub fn query_compared(&self,contract:&TemporalContract,v:&[TemporalUse],tol:f64)->Result<FloatOutput>{
  if !tol.is_finite()||tol<0.{return Err(Error::InvalidInput)}
  let y=self.query(contract,v)?;let s=&contract.base.spec;let v=uses(contract,v)?;
  let e=temporal::expand(self.prepared,&self.catalog.inner,&v)?;
  let direct=self.model.core.direct(&s.sources,&s.receivers,s.horizon,&e)?;
  compared(y,direct,tol)
 }
}

/// Nonbinding recommendation from externally measured/predicted costs. This is not a proof
/// of time or memory limits, and cannot authorize numeric or model-contract changes.
#[derive(Clone,Copy,Debug)]
pub struct CandidateEstimate{pub mode:Candidate,pub estimated_batch_ns:u64,pub estimated_peak_bytes:Option<usize>}
#[derive(Clone,Debug)]
pub struct CandidateAdvice{pub ranked:Vec<Candidate>,pub excluded_domain:usize,pub excluded_peak:usize}
/// Ranks only compatible candidate kinds; unknown peak is excluded if advisory ceiling exists.
/// The engine-specific prepare still checks actual supported contract and logical budget.
/// No candidate is silently executed. Empty result means there is no supported recommendation.
pub fn rank_advisory(kind:NumericContract,estimates:&[CandidateEstimate],advisory_peak_ceiling:Option<usize>)->Result<CandidateAdvice>{
 if kind==NumericContract::CertifiedFloat{return Err(Error::UnsupportedNumericContract)}
 if estimates.len()>64{return Err(Error::SizeLimit)}
 let mut accepted=Vec::new();let mut seen=Vec::new();let mut excluded_domain=0;let mut excluded_peak=0;
 for e in estimates{
  if seen.contains(&e.mode){return Err(Error::InvalidInput)}seen.push(e.mode);
  if admit(kind,e.mode).is_err(){excluded_domain+=1;continue}
  if let Some(ceiling)=advisory_peak_ceiling{if !matches!(e.estimated_peak_bytes,Some(x) if x<=ceiling){excluded_peak+=1;continue}}
  accepted.push(*e);
 }
 // Conservative tie break: less complicated/direct method before higher-risk optimizations.
 let rank=|m:Candidate|match m{Candidate::ExactDirect|Candidate::CertifiedDirect=>0,Candidate::ExactSupport=>1,Candidate::ExactBank=>2,
 Candidate::DCWS=>3,Candidate::BRR=>4,Candidate::DCWS_BRR=>5,Candidate::CCR=>6,Candidate::PublicCQWS=>1,Candidate::TemporalFloat=>2};
 accepted.sort_by_key(|e|(e.estimated_batch_ns,rank(e.mode)));
 Ok(CandidateAdvice{ranked:accepted.into_iter().map(|e|e.mode).collect(),excluded_domain,excluded_peak})
}
