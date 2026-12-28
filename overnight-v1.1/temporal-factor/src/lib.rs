//! Candidate CQWS-002 experiment: fixed temporal template response bundles.
//! Does not modify the v1.0 core nor expose private representative rows.
#![forbid(unsafe_code)]
use std::{fmt,mem::size_of};
use wsg_core::{Event,Model,Prepared,Strategy,MAX_EVENTS,MAX_HORIZON};
pub const MAX_TEMPLATES:usize=128;
pub const MAX_PAIRS:usize=2048;
pub const MAX_USES:usize=100_000;
pub const MAX_PAYLOAD_SAMPLES:usize=4_194_304;
pub const MAX_QUERY_TERMS:u128=100_000_000;
pub const MAX_TEMPLATE_BUILD_TERMS:u128=100_000_000;
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct Key{pub id:u32,pub version:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct Pair{pub source:usize,pub key:Key}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Use{pub source:usize,pub key:Key,pub onset:usize,pub gain:f64}
#[derive(Debug,PartialEq,Eq)]
pub enum Error{Core(wsg_core::Error),InvalidTemplate,DuplicateTemplate,UnknownTemplate,InvalidUse,DuplicatePair,UnpreparedPair,SizeLimit,Overflow,Allocation,BudgetExceeded,NonFinite,UnsupportedCore,SupportContract}
impl From<wsg_core::Error> for Error{fn from(e:wsg_core::Error)->Self{Self::Core(e)}}
impl fmt::Display for Error{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{write!(f,"{self:?}")}}
impl std::error::Error for Error{}
type R<T>=Result<T,Error>;
fn add(a:usize,b:usize)->R<usize>{a.checked_add(b).ok_or(Error::Overflow)}
fn mul(a:usize,b:usize)->R<usize>{a.checked_mul(b).ok_or(Error::Overflow)}
fn bytes<T>(a:usize)->R<usize>{mul(a,size_of::<T>())}
fn with_cap<T>(a:usize)->R<Vec<T>>{
    if bytes::<T>(a)?>isize::MAX as usize{return Err(Error::Overflow)}
    let mut v=Vec::new();v.try_reserve_exact(a).map_err(|_|Error::Allocation)?;Ok(v)
}
fn copied<T:Copy>(a:&[T])->R<Vec<T>>{let mut v=with_cap(a.len())?;v.extend_from_slice(a);Ok(v)}
fn zeros(a:usize)->R<Vec<f64>>{let mut v=with_cap(a)?;v.resize(a,0.);Ok(v)}
#[derive(Debug)]
pub struct Template{key:Key,samples:Vec<f64>,nonzero:Vec<(usize,f64)>,first:Option<usize>,max_abs:f64}
impl Template{
    pub fn new(key:Key,samples:&[f64])->R<Self>{
        if samples.is_empty()||samples.len()>MAX_HORIZON||samples.iter().any(|x|!x.is_finite()){return Err(Error::InvalidTemplate)}
        let first=samples.iter().position(|&x|x!=0.);
        let max_abs=samples.iter().map(|x|x.abs()).fold(0f64,f64::max);
        let mut nonzero=with_cap(samples.iter().filter(|&&x|x!=0.).count())?;
        nonzero.extend(samples.iter().copied().enumerate().filter(|&(_,x)|x!=0.));
        Ok(Self{key,samples:copied(samples)?,nonzero,first,max_abs})
    }
    pub fn key(&self)->Key{self.key}
    pub fn samples(&self)->&[f64]{&self.samples}
    fn prefix(&self,h:usize)->usize{self.first.unwrap_or(h).min(h)}
    fn before(&self,t:usize)->&[(usize,f64)]{&self.nonzero[..self.nonzero.partition_point(|&(i,_)|i<t)]}
}
#[derive(Debug)]
pub struct Catalog{templates:Vec<Template>}
impl Catalog{
    pub fn new(mut templates:Vec<Template>)->R<Self>{
        if templates.is_empty()||templates.len()>MAX_TEMPLATES{return Err(Error::InvalidTemplate)}
        templates.sort_unstable_by_key(|t|t.key);
        if templates.windows(2).any(|w|w[0].key==w[1].key){return Err(Error::DuplicateTemplate)}
        Ok(Self{templates})
    }
    fn get(&self,key:Key)->R<&Template>{
        self.templates.binary_search_by_key(&key,|t|t.key).ok().map(|i|&self.templates[i]).ok_or(Error::UnknownTemplate)
    }
    fn validate_h(&self,h:usize)->R<()>{
        if self.templates.iter().any(|t|t.samples.len()>h){return Err(Error::InvalidTemplate)}Ok(())
    }
}
fn source_index(core:&Prepared)->R<Vec<usize>>{
    let mut r=copied(core.sources())?;r.sort_unstable();Ok(r)
}
fn validate_use<'a>(cat:&'a Catalog,si:&[usize],h:usize,u:Use)->R<&'a Template>{
    if u.onset>=h||!u.gain.is_finite()||si.binary_search(&u.source).is_err(){return Err(Error::InvalidUse)}
    let t=cat.get(u.key)?;
    // Envelope is conservative, including clipped coefficients.
    if !(u.gain.abs()*t.max_abs).is_finite(){return Err(Error::NonFinite)}
    Ok(t)
}
fn unit_events(t:&Template,s:usize,h:usize)->R<Vec<Event>>{
    let a=t.before(h);
    let mut e=with_cap(a.len())?;
    for &(i,x) in a{e.push(Event{source:s,delay:i,gain:x});}
    Ok(e)
}
/// Ordinary CQWS query: materialize all template samples as individual event impulses.
pub fn expand(core:&Prepared,cat:&Catalog,uses:&[Use])->R<Vec<Event>>{
    if uses.len()>MAX_USES{return Err(Error::SizeLimit)}
    let h=core.horizon();cat.validate_h(h)?;let si=source_index(core)?;
    let mut n=0;
    for &u in uses{
        let t=validate_use(cat,&si,h,u)?;
        if u.gain!=0.{
            n=add(n,t.before(h-u.onset).len())?;
            if n>MAX_EVENTS{return Err(Error::SizeLimit)}
        }
    }
    let mut e=with_cap(n)?;
    for &u in uses{
        let t=validate_use(cat,&si,h,u)?;
        if u.gain==0.{continue}
        for &(i,x) in t.before(h-u.onset){e.push(Event{source:u.source,delay:u.onset+i,gain:x*u.gain});}
    }Ok(e)
}
#[derive(Debug)]
struct Bundle{pair:Pair,start:usize,data:Vec<f64>}
#[derive(Clone,Debug)]
pub struct Stats{
    pub bundles:usize,pub nonzero_builds:usize,pub payload_bytes:usize,pub logical_bytes:usize,
    pub retained_capacity_bytes:usize,pub build_query_array_bytes_upper_bound:usize,
    pub output_bytes:usize,pub query_workspace_bytes_upper_bound:usize,pub omitted_prefix_samples:usize,
}
/// Immutable owner references are part of the cache contract: it is impossible
/// to swap the catalog or the model after preparation through this API.
pub struct Temporal<'a>{model:&'a Model,core:&'a Prepared,cat:&'a Catalog,source_index:Vec<usize>,rows:Vec<Bundle>,stats:Stats}
impl<'a> Temporal<'a>{
    pub fn new(model:&'a Model,core:&'a Prepared,cat:&'a Catalog,pairs:&[Pair],logical_budget:usize)->R<Self>{
        if pairs.is_empty()||pairs.len()>MAX_PAIRS{return Err(Error::SizeLimit)}
        if core.stats().strategy==Strategy::Direct{return Err(Error::UnsupportedCore)}
        let h=core.horizon();let nr=core.receivers().len();cat.validate_h(h)?;let si=source_index(core)?;
        let mut keys=copied(pairs)?;keys.sort_unstable();
        if keys.windows(2).any(|a|a[0]==a[1]){return Err(Error::DuplicatePair)}
        let mut samples=0;let mut omitted=0;let mut build_terms=0u128;
        let mut build_arrays=0;
        for p in &keys{
            if si.binary_search(&p.source).is_err(){return Err(Error::InvalidUse)}
            let t=cat.get(p.key)?;let start=if core.stats().strategy==Strategy::Zero{h}else{t.prefix(h)};
            samples=add(samples,mul(h-start,nr)?)?;
            omitted=add(omitted,mul(start,nr)?)?;
            let n=if start>=h{0}else{t.nonzero.len()};
            build_terms=build_terms.saturating_add(n as u128*h as u128*nr as u128);
            if build_terms>MAX_TEMPLATE_BUILD_TERMS||samples>MAX_PAYLOAD_SAMPLES{return Err(Error::SizeLimit)}
            if n>0{
                build_arrays=build_arrays.max(add(core.query_workspace_bytes(n)?,bytes::<Event>(n)?)?);
            }
        }
        let payload_bytes=bytes::<f64>(samples)?;
        let logical_bytes=add(payload_bytes,mul(keys.len(),add(size_of::<Pair>(),size_of::<usize>())?)?)?;
        if logical_bytes>logical_budget{return Err(Error::BudgetExceeded)}
        // One explicit query certifies the borrowed model identity.
        let _=core.query(model,&[])?;
        let mut rows=with_cap(keys.len())?;let mut nonzero_builds=0;
        for p in keys{
            let t=cat.get(p.key)?;let start=if core.stats().strategy==Strategy::Zero{h}else{t.prefix(h)};
            let data=if start>=h{Vec::new()}else{
                let es=unit_events(t,p.source,h)?;
                let full=core.query(model,&es)?;
                // Declared zero template prefix + causal dynamics: exact ideal zero.
                // Check this on the actual implementation, not an amplitude threshold.
                if full[..start*nr].iter().any(|&x|x!=0.){return Err(Error::SupportContract)}
                nonzero_builds+=1;
                copied(&full[start*nr..])?
            };
            rows.push(Bundle{pair:p,start,data});
        }
        let mut retained=add(add(size_of::<Self>(),bytes::<Bundle>(rows.capacity())?)?,bytes::<usize>(si.capacity())?)?;
        for row in &rows{retained=add(retained,bytes::<f64>(row.data.capacity())?)?;}
        let stats=Stats{
            bundles:rows.len(),nonzero_builds,payload_bytes,logical_bytes,
            retained_capacity_bytes:retained,
            build_query_array_bytes_upper_bound:build_arrays.max(core.query_workspace_bytes(0)?),
            output_bytes:bytes::<f64>(mul(h,nr)?)?,query_workspace_bytes_upper_bound:add(bytes::<f64>(mul(h,nr)?)?,bytes::<(usize,usize)>(MAX_USES)?)?,omitted_prefix_samples:omitted
        };
        Ok(Self{model,core,cat,source_index:si,rows,stats})
    }
    pub fn stats(&self)->&Stats{&self.stats}
    pub fn query_workspace_bytes(&self,use_count:usize)->R<usize>{if use_count>MAX_USES{return Err(Error::SizeLimit)}add(self.stats.output_bytes,bytes::<(usize,usize)>(use_count)?) }
    pub fn query(&self,uses:&[Use])->R<Vec<f64>>{
        if uses.len()>MAX_USES{return Err(Error::SizeLimit)}
        let _=self.model; // immutable lifetime bound; not swapped per query
        let h=self.core.horizon();let nr=self.core.receivers().len();
        let mut terms=0u128;
        let mut refs=with_cap(uses.len())?;
        for &u in uses{
            validate_use(self.cat,&self.source_index,h,u)?;
            let pair=Pair{source:u.source,key:u.key};
            let i=self.rows.binary_search_by_key(&pair,|r|r.pair).map_err(|_|Error::UnpreparedPair)?;
            let start=add(u.onset,self.rows[i].start)?;
            if u.gain!=0.&&start<h{terms=terms.saturating_add((h-start)as u128*nr as u128);}
            if terms>MAX_QUERY_TERMS{return Err(Error::SizeLimit)}
            refs.push((i,start));
        }
        let mut out=zeros(mul(h,nr)?)?;
        for (&u,&(i,start)) in uses.iter().zip(&refs){
            if u.gain==0.||start>=h{continue}
            let v=&self.rows[i].data[..(h-start)*nr];
            let dst=&mut out[start*nr..];
            for (&x,y) in v.iter().zip(dst){*y+=x*u.gain;}
        }
        if out.iter().any(|x|!x.is_finite()){return Err(Error::NonFinite)}
        Ok(out)
    }
}
