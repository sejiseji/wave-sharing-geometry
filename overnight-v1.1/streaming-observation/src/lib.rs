//! Fixed finite-horizon streaming observation experiment. Not an unbounded
//! acoustic simulator, not an operational forecast system.
#![forbid(unsafe_code)]
use std::{fmt,mem::size_of};
use wsg_core::{Model,Strategy,Event,MAX_HORIZON,MAX_OUTPUT_SAMPLES,MAX_PAIRS};
pub const MAX_BANK_SAMPLES:usize=8_388_608;
pub const MAX_SESSION_EVENTS:usize=1_000_000;
pub const MAX_TICK_EVENTS:usize=65_536;
pub const MAX_SESSION_TERMS:u128=100_000_000;
pub const MAX_TICK_TERMS:u128=10_000_000;
pub const MAX_BANK_SUPPORT_WORK:u128=64_000_000;
pub const MAX_BANK_EXTRACT_WORK:u128=100_000_000;
#[derive(Debug,PartialEq,Eq)]
pub enum Error{Core(wsg_core::Error),InvalidContract,StaleScenario,WrongTick,WrongEventTime,InvalidEvent,Exhausted,Poisoned,NonFinite,SupportContract,BudgetExceeded,SizeLimit,SizeOverflow,Allocation}
impl From<wsg_core::Error> for Error{fn from(e:wsg_core::Error)->Self{Self::Core(e)}}
impl fmt::Display for Error{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{write!(f,"{self:?}")}}
impl std::error::Error for Error{}
type R<T>=Result<T,Error>;
fn mul(a:usize,b:usize)->R<usize>{a.checked_mul(b).ok_or(Error::SizeOverflow)}
fn add(a:usize,b:usize)->R<usize>{a.checked_add(b).ok_or(Error::SizeOverflow)}
fn bytes<T>(n:usize)->R<usize>{mul(n,size_of::<T>())}
fn cap<T>(n:usize)->R<Vec<T>>{
    if bytes::<T>(n)?>isize::MAX as usize{return Err(Error::SizeOverflow)}
    let mut a=Vec::new();a.try_reserve_exact(n).map_err(|_|Error::Allocation)?;Ok(a)
}
fn copied<T:Copy>(v:&[T])->R<Vec<T>>{let mut a=cap(v.len())?;a.extend_from_slice(v);Ok(a)}
fn filled<T:Clone>(n:usize,x:T)->R<Vec<T>>{let mut a=cap(n)?;a.resize(n,x);Ok(a)}
type Edge=(usize,usize,f64);
type Slot=(usize,usize);
/// Immutable and validated graph definition. Model and the independent
/// streaming baseline are constructed from the very same supplied edges.
pub struct Scenario{model:Model,n:usize,beta:f64,adj:Vec<Vec<(usize,f64)>>,edges:usize}
impl Scenario{
    pub fn new(n:usize,edges:&[Edge],beta:f64)->R<Self>{
        // Core validates graph shape, weights, range, duplication and CFL.
        let model=Model::new(n,edges,beta)?;
        let mut counts=filled(n,0usize)?;
        for &(a,b,_) in edges{counts[a]+=1;counts[b]+=1;}
        let mut adj=cap(n)?;
        for c in counts{adj.push(cap(c)?);}
        for &(a,b,w) in edges{adj[a].push((b,w));adj[b].push((a,w));}
        for v in &mut adj{v.sort_unstable_by_key(|x|x.0);}
        Ok(Self{model,n,beta,adj,edges:edges.len()})
    }
    pub fn model(&self)->&Model{&self.model}
    pub fn vertices(&self)->usize{self.n}
    pub fn edges(&self)->usize{self.edges}
}
fn validate_contract(g:&Scenario,s:&[usize],r:&[usize],h:usize)->R<Vec<Slot>>{
    if h==0||s.is_empty()||r.is_empty(){return Err(Error::InvalidContract)}
    if h>MAX_HORIZON||s.len()>g.n||r.len()>g.n||mul(h,r.len())?>MAX_OUTPUT_SAMPLES{return Err(Error::SizeLimit)}
    for a in [s,r]{
        let mut seen=filled(g.n,false)?;
        for &v in a{if v>=g.n||seen[v]{return Err(Error::InvalidContract)}seen[v]=true;}
    }
    let mut si=cap(s.len())?;si.extend(s.iter().enumerate().map(|(i,&v)|(v,i)));si.sort_unstable();Ok(si)
}
fn source(si:&[Slot],x:usize)->Option<usize>{si.binary_search_by_key(&x,|p|p.0).ok().map(|j|si[j].1)}
fn validate_tick(si:&[Slot],h:usize,current:usize,at:usize,events:&[Event],already:usize)->R<usize>{
    if current>=h{return Err(Error::Exhausted)}
    if at!=current{return Err(Error::WrongTick)}
    let count=add(already,events.len())?;
    if events.len()>MAX_TICK_EVENTS||count>MAX_SESSION_EVENTS{return Err(Error::SizeLimit)}
    for e in events{
        if e.delay!=at{return Err(Error::WrongEventTime)}
        if !e.gain.is_finite()||source(si,e.source).is_none(){return Err(Error::InvalidEvent)}
    }Ok(count)
}
fn distances(g:&Scenario,s:usize)->R<Vec<usize>>{
    let mut d=filled(g.n,usize::MAX)?;let mut q=cap(g.n)?;d[s]=0;q.push(s);
    let mut i=0;while i<q.len(){let x=q[i];i+=1;for &(y,_) in &g.adj[x]{if d[y]==usize::MAX{d[y]=d[x]+1;q.push(y);}}}Ok(d)
}
fn start(g:&Scenario,d:usize,h:usize)->usize{
    if d==usize::MAX{h}else{d.div_ceil(if g.beta==0.{1}else{2}).min(h)}
}
#[derive(Clone,Copy,Debug)]
struct Row{start:usize,offset:usize}
#[derive(Clone,Debug)]
pub struct BankStats{
    pub logical_bytes:usize,pub response_samples:usize,pub omitted_samples:usize,
    pub retained_capacity_bytes:usize,pub core_logical_bytes:usize,pub core_solves:usize,
    pub unit_observation_queries:usize,pub future_array_bytes:usize
}
pub struct ResponseBank<'a>{
    scenario:&'a Scenario,s:Vec<usize>,r:Vec<usize>,si:Vec<Slot>,h:usize,
    rows:Vec<Row>,values:Vec<f64>,stats:BankStats
}
impl<'a> ResponseBank<'a>{
    pub fn prepare(g:&'a Scenario,s:&[usize],r:&[usize],h:usize,
        automorphisms:&[Vec<usize>],bank_budget:usize,core_budget:usize)->R<Self>{
        let si=validate_contract(g,s,r,h)?;
        let pairs=mul(s.len(),r.len())?;
        if pairs>MAX_PAIRS||(s.len()as u128)*((g.n as u128)+2*g.edges as u128)>MAX_BANK_SUPPORT_WORK{return Err(Error::SizeLimit)}
        if (pairs as u128)*(h as u128)>MAX_BANK_EXTRACT_WORK{return Err(Error::SizeLimit)}
        let mut rows=cap(pairs)?;let mut n=0;let mut omit=0;
        // Graph BFS bounds, independently derived from the very same validated
        // Scenario edges; do not strip zero values by scanning numerical data.
        for &x in s{
            let d=distances(g,x)?;
            for &y in r{
                let a=start(g,d[y],h);
                rows.push(Row{start:a,offset:n});n=add(n,h-a)?;omit=add(omit,a)?;
            }
        }
        if n>MAX_BANK_SAMPLES{return Err(Error::SizeLimit)}
        let logical=add(bytes::<f64>(n)?,bytes::<Row>(rows.len())?)?;
        if logical>bank_budget{return Err(Error::BudgetExceeded)}
        // Build a v1.0 composed cache and obtain each declared source's
        // fixed unit response. The staging cache is dropped before return.
        let core=g.model.prepare(s,r,h,automorphisms,Strategy::Composed,core_budget,10)?;
        let cs=core.stats().clone();
        let mut values=filled(n,0.)?;let mut queries=0;
        for (i,&x) in s.iter().enumerate(){
            let row=&rows[i*r.len()..(i+1)*r.len()];
            if row.iter().all(|x|x.start>=h){continue}
            let response=core.query(&g.model,&[Event{source:x,delay:0,gain:1.}])?;queries+=1;
            for (j,a) in row.iter().enumerate(){
                for t in 0..a.start{
                    if response[t*r.len()+j]!=0.{return Err(Error::SupportContract)}
                }
                for t in a.start..h {values[a.offset+t-a.start]=response[t*r.len()+j];}
            }
        }
        drop(core);
        let ss=copied(s)?;let rr=copied(r)?;
        let mut retained=size_of::<Self>();
        for b in [bytes::<usize>(ss.capacity())?,bytes::<usize>(rr.capacity())?,bytes::<Slot>(si.capacity())?,bytes::<Row>(rows.capacity())?,bytes::<f64>(values.capacity())?]{retained=add(retained,b)?;}
        let stats=BankStats{logical_bytes:logical,response_samples:n,omitted_samples:omit,retained_capacity_bytes:retained,
          core_logical_bytes:cs.logical_bytes,core_solves:cs.solves,unit_observation_queries:queries,
          future_array_bytes:bytes::<f64>(mul(h,r.len())?)?};
        Ok(Self{scenario:g,s:ss,r:rr,si,h,rows,values,stats})
    }
    pub fn stats(&self)->&BankStats{&self.stats}
    pub fn session(&self)->R<Streaming<'_>>{
        let future=filled(mul(self.h,self.r.len())?,0.)?;
        Ok(Streaming{bank:self,future,next:0,event_count:0,terms:0,poisoned:false})
    }
    pub fn sources(&self)->&[usize]{&self.s}
    pub fn receivers(&self)->&[usize]{&self.r}
    pub fn horizon(&self)->usize{self.h}
}
pub struct Streaming<'a>{bank:&'a ResponseBank<'a>,future:Vec<f64>,next:usize,event_count:usize,terms:u128,poisoned:bool}
impl Streaming<'_>{
    pub fn next_tick(&self)->usize{self.next}
    pub fn accumulated_terms(&self)->u128{self.terms}
    pub fn retained_capacity_bytes(&self)->R<usize>{add(size_of::<Self>(),bytes::<f64>(self.future.capacity())?)}
    /// Current tick's events must all have delay=at. No past/future scheduled
    /// events here; caller may deliver a future event when its time arrives.
    pub fn tick(&mut self,g:&Scenario,at:usize,events:&[Event])->R<Vec<f64>>{
        if !std::ptr::eq(g,self.bank.scenario){return Err(Error::StaleScenario)}
        if self.poisoned{return Err(Error::Poisoned)}
        let b=self.bank;let count=validate_tick(&b.si,b.h,self.next,at,events,self.event_count)?;
        let h=b.h;let nr=b.r.len();
        // Validate combined exact suffix work before mutating the accumulator.
        // Include both validation and application row visits, even if
        // every suffix is absent or every gain is zero.
        let mut work=2*(events.len()as u128)*(nr as u128);
        if work>MAX_TICK_TERMS{return Err(Error::SizeLimit)}
        for e in events{
            let i=source(&b.si,e.source).ok_or(Error::InvalidEvent)?;
            if e.gain==0.{continue}
            for a in &b.rows[i*nr..(i+1)*nr]{
                work=work.saturating_add(h.saturating_sub(at+a.start)as u128);
            }
        }
        if work>MAX_TICK_TERMS||self.terms.saturating_add(work)>MAX_SESSION_TERMS{return Err(Error::SizeLimit)}
        // Allocate the output before mutation; invalid input/allocation errors
        // do not advance state. Numerical overflow poisons this session.
        let mut out=cap(nr)?;
        for e in events{
            if e.gain==0.{continue}
            let i=source(&b.si,e.source).ok_or(Error::InvalidEvent)?;
            for (j,a) in b.rows[i*nr..(i+1)*nr].iter().enumerate(){
                let begin=at+a.start;if begin>=h{continue}
                let src=&b.values[a.offset..a.offset+h-begin];
                let dst=&mut self.future[j*h+begin..(j+1)*h];
                for (&x,y) in src.iter().zip(dst){
                    let v=*y+x*e.gain;
                    if !v.is_finite(){self.poisoned=true;return Err(Error::NonFinite)}
                    *y=v;
                }
            }
        }
        // Return only this tick and discard that accumulator slot.
        for j in 0..nr{let x=&mut self.future[j*h+at];out.push(*x);*x=0.;}
        self.next+=1;self.event_count=count;self.terms+=work;Ok(out)
    }
}
/// Independent persistent grid solver. Exactly one step per tick, no restart
/// and no historical output. Same finite weighted scalar update as v1.0.
pub struct Direct<'a>{
    g:&'a Scenario,r:Vec<usize>,si:Vec<Slot>,h:usize,next_tick:usize,event_count:usize,poisoned:bool,
    old:Vec<f64>,u:Vec<f64>,next:Vec<f64>,lap:Vec<f64>,lap2:Vec<f64>
}
impl<'a> Direct<'a>{
    pub fn new(g:&'a Scenario,s:&[usize],r:&[usize],h:usize)->R<Self>{
        let si=validate_contract(g,s,r,h)?;
        let work=(2*g.n as u128+2*g.edges as u128+if g.beta==0.{0}else{g.n as u128+2*g.edges as u128})*h as u128;
        if work>wsg_core::MAX_SOLVER_WORK{return Err(Error::SizeLimit)}
        Ok(Self{g,r:copied(r)?,si,h,next_tick:0,event_count:0,poisoned:false,
            old:filled(g.n,0.)?,u:filled(g.n,0.)?,next:filled(g.n,0.)?,lap:filled(g.n,0.)?,lap2:filled(g.n,0.)?})
    }
    pub fn next_tick(&self)->usize{self.next_tick}
    pub fn retained_capacity_bytes(&self)->R<usize>{
        let mut b=size_of::<Self>();
        for x in [self.old.capacity(),self.u.capacity(),self.next.capacity(),self.lap.capacity(),self.lap2.capacity()]{b=add(b,bytes::<f64>(x)?)?;}
        add(b,add(bytes::<usize>(self.r.capacity())?,bytes::<Slot>(self.si.capacity())?)?)
    }
    pub fn tick(&mut self,g:&Scenario,at:usize,events:&[Event])->R<Vec<f64>>{
        if !std::ptr::eq(g,self.g){return Err(Error::StaleScenario)}
        if self.poisoned{return Err(Error::Poisoned)}
        let count=validate_tick(&self.si,self.h,self.next_tick,at,events,self.event_count)?;
        let mut out=cap(self.r.len())?;
        // Independent direct sparse matrix-vector update. Iterate edge rows
        // and never call Model::direct or Prepared::query in the tick path.
        for i in 0..g.n{
            let mut a=0.;for &(j,w) in &g.adj[i]{a+=w*(self.u[j]-self.u[i]);}self.lap[i]=a;
        }
        if g.beta!=0.{
            for i in 0..g.n{
                let mut a=0.;for &(j,w) in &g.adj[i]{a+=w*(self.lap[j]-self.lap[i]);}self.lap2[i]=a;
            }
        }
        for i in 0..g.n{
            let a=2.*self.u[i]-self.old[i]+self.lap[i];
            self.next[i]=if g.beta==0.{a}else{a-g.beta*self.lap2[i]};
        }
        for e in events{self.next[e.source]+=e.gain;}
        for &r in &self.r{
            let x=self.next[r];if !x.is_finite(){self.poisoned=true;return Err(Error::NonFinite)}
            out.push(x);
        }
        std::mem::swap(&mut self.old,&mut self.u);std::mem::swap(&mut self.u,&mut self.next);
        self.next_tick+=1;self.event_count=count;Ok(out)
    }
}
