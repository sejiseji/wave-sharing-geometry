//! Finite linear scalar wave response sharing. Fixed immutable medium,
//! symmetric positive edge weights, conservative graph support.
//! Exact algebraic equivalence is not a universal f64 error or real-world accuracy guarantee.
#![forbid(unsafe_code)]
use std::{fmt,mem::size_of,sync::Arc,hash::{BuildHasher,RandomState}};

pub const MAX_VERTICES:usize=65_536;
pub const MAX_EDGES:usize=262_144;
pub const MAX_HORIZON:usize=16_384;
pub const MAX_PAIRS:usize=1_000_000;
pub const MAX_OUTPUT_SAMPLES:usize=16_777_216;
pub const MAX_CACHE_SAMPLES:usize=16_777_216;
pub const MAX_EVENTS:usize=1_000_000;
pub const MAX_GENERATORS:usize=16;
pub const MAX_GROUP_SIZE:usize=128;
pub const MAX_GROUP_ENTRIES:usize=2_097_152;
// Combinatorial work limits, not guarantees of wall-clock time or RSS.
pub const MAX_SOLVER_WORK:u128=1_000_000_000;
pub const MAX_SUPPORT_WORK:u128=64_000_000;
pub const MAX_PLAN_ORBIT_VISITS:u128=32_000_000;
pub const MAX_QUERY_TERMS:u128=100_000_000;
pub const MAX_GROUP_WORK:u128=64_000_000;
type Edge=(usize,usize,f64);
type Pair=(usize,usize);

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Error{
    InvalidGraph,DuplicateEdge,InvalidWeight,InvalidBeta,Unstable,
    InvalidAutomorphism,GroupLimit,InvalidContract,StaleModel,
    InvalidEvent,ZeroNotCertified,BudgetExceeded,SizeLimit,SizeOverflow,
    Allocation,NonFiniteResponse,InternalContract
}
impl fmt::Display for Error{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{write!(f,"{self:?}")}}
impl std::error::Error for Error{}
type R<T>=Result<T,Error>;
fn add(a:usize,b:usize)->R<usize>{a.checked_add(b).ok_or(Error::SizeOverflow)}
fn mul(a:usize,b:usize)->R<usize>{a.checked_mul(b).ok_or(Error::SizeOverflow)}
fn bytes<T>(n:usize)->R<usize>{let b=mul(n,size_of::<T>())?;if b>isize::MAX as usize{Err(Error::SizeOverflow)}else{Ok(b)}}
fn vec_cap<T>(n:usize)->R<Vec<T>>{
    bytes::<T>(n)?;
    let mut v=Vec::new();v.try_reserve_exact(n).map_err(|_|Error::Allocation)?;Ok(v)
}
fn filled<T:Clone>(n:usize,x:T)->R<Vec<T>>{
    let mut v=vec_cap(n)?;v.resize(n,x);Ok(v)
}
fn copied<T:Copy>(xs:&[T])->R<Vec<T>>{
    let mut v=vec_cap(xs.len())?;v.extend_from_slice(xs);Ok(v)
}
// Round the nonnegative bound outward; exact zero stays zero.
fn up_add(a:f64,b:f64)->f64{if a==0.&&b==0.{0.}else{(a+b).next_up()}}
fn up_mul(a:f64,b:f64)->f64{if a==0.||b==0.{0.}else{(a*b).next_up()}}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Event{pub source:usize,pub delay:usize,pub gain:f64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Strategy{Direct,Zero,Dense,Support,Quotient,Composed,Auto}
#[derive(Clone,Debug)]
pub struct Stats{
    pub strategy:Strategy,
    pub logical_bytes:usize,
    pub solves:usize,
    pub representative_pairs:usize,
    pub retained_capacity_bytes:usize,
    /// Upper bound on requested query array bytes, including output and
    /// MAX_EVENTS sorting indices for Direct. Not allocator capacity/RSS.
    pub working_bytes_upper_bound:usize,
    /// Requested numeric arrays during the cache's simulation (excludes cache,
    /// planning structures, allocator metadata, and graph). Zero for direct/zero.
    pub cache_build_workspace_bytes_upper_bound:usize,
    pub automorphism_group_size:usize,
    pub omitted_samples:usize,
}
#[derive(Debug)]
struct Graph{
    n:usize,edges:Vec<Edge>,adj:Vec<Vec<(usize,f64)>>,beta:f64,cfl_bound:f64
}
#[derive(Clone,Debug)]
pub struct Model{g:Arc<Graph>}
impl Model{
    /// L_w u(i)=sum_j(w_ij*(u(j)-u(i))), step 2u-old+L_w u-beta*L_w²u+f.
    /// Positive symmetric edges and lambda_bound+beta*lambda_bound²<4 required.
    /// Bound is evaluated conservatively with upward-rounding of positive operations.
    pub fn new(vertex_count:usize,edges:&[(usize,usize,f64)],beta:f64)->R<Self>{
        let n=vertex_count;
        if n==0{return Err(Error::InvalidGraph)}
        if n>MAX_VERTICES||edges.len()>MAX_EDGES{return Err(Error::SizeLimit)}
        if !beta.is_finite()||beta<0.{return Err(Error::InvalidBeta)}
        let mut es=vec_cap(edges.len())?;
        for &(a,b,w) in edges{
            if a>=n||b>=n||a==b{return Err(Error::InvalidGraph)}
            if !w.is_finite()||w<=0.{return Err(Error::InvalidWeight)}
            es.push((a.min(b),a.max(b),w));
        }
        es.sort_unstable_by_key(|e|(e.0,e.1));
        if es.windows(2).any(|w|(w[0].0,w[0].1)==(w[1].0,w[1].1)){return Err(Error::DuplicateEdge)}
        let mut counts=filled(n,0usize)?;let mut degree=filled(n,0f64)?;
        for &(a,b,w) in &es{counts[a]+=1;counts[b]+=1;degree[a]=up_add(degree[a],w);degree[b]=up_add(degree[b],w);}
        let lam=up_mul(2.,degree.iter().copied().fold(0.,f64::max));
        let bound=up_add(lam,up_mul(up_mul(beta,lam),lam));
        if !bound.is_finite()||bound>=4.{return Err(Error::Unstable)}
        let mut adj=vec_cap(n)?;
        for c in counts{adj.push(vec_cap(c)?);}
        for &(a,b,w) in &es{adj[a].push((b,w));adj[b].push((a,w));}
        for a in &mut adj{a.sort_unstable_by_key(|e|e.0);}
        Ok(Self{g:Arc::new(Graph{n,edges:es,adj,beta,cfl_bound:bound})})
    }
    pub fn vertex_count(&self)->usize{self.g.n}
    pub fn edge_count(&self)->usize{self.g.edges.len()}
    pub fn beta(&self)->f64{self.g.beta}
    pub fn cfl_bound(&self)->f64{self.g.cfl_bound}
    pub fn direct(&self,sources:&[usize],receivers:&[usize],horizon:usize,events:&[Event])->R<Vec<f64>>{
        validate_contract(&self.g,sources,receivers,horizon,1)?;
        let si=source_index(sources)?;validate_events(&si,horizon,events)?;
        if work_direct(&self.g,horizon)>MAX_SOLVER_WORK{return Err(Error::SizeLimit)}
        direct_query(&self.g,receivers,horizon,events)
    }
    pub fn prepare(&self,sources:&[usize],receivers:&[usize],horizon:usize,automorphisms:&[Vec<usize>],strategy:Strategy,logical_budget:usize,expected_queries:usize)->R<Prepared>{
        let g=&self.g;let h=horizon;
        validate_contract(g,sources,receivers,h,expected_queries)?;
        let group=certified_group(g,automorphisms)?;
        let ng=group.len();
        let mut chosen=strategy;let mut layout=None;
        let pairs=mul(sources.len(),receivers.len())?;
        match strategy{
            Strategy::Direct=>{},
            Strategy::Zero=>{
                if !zero_certified(g,sources,receivers,h)?{return Err(Error::ZeroNotCertified)}
            },
            Strategy::Auto=>{
                if zero_certified(g,sources,receivers,h)?{chosen=Strategy::Zero;}
                else if expected_queries==1||receivers.len()>=g.n.div_ceil(2)||pairs>MAX_PAIRS||(pairs as u128)*(h as u128)>MAX_QUERY_TERMS||
                    logical_budget<bytes::<usize>(pairs)?{chosen=Strategy::Direct;}
                else{
                    chosen=Strategy::Direct;
                    let mut best=work_direct(g,h).saturating_mul(expected_queries as u128);
                    // Model assumes one impulse per declared source per query,
                    // conservative strategy comparison, NOT guaranteed fastest.
                    for quotient in [false,true]{
                        let mut base=match make_plan(g,sources,receivers,&group,quotient){
                            Ok(x)=>x,Err(Error::SizeLimit)=>continue,Err(e)=>return Err(e)
                        };
                        let mut best_here=None;
                        for suffix in [false,true]{
                            if suffix{
                                match add_support(g,h,&mut base){
                                    Ok(())=>{},Err(Error::SizeLimit)=>continue,Err(e)=>return Err(e)
                                }
                            }
                            let met=plan_metrics(&base,h,suffix)?;
                            if !cache_fits(g,h,met,logical_budget){continue}
                            let qcost=(met.reconstruct_terms as u128)
                                .saturating_add((h as u128)*(receivers.len()as u128));
                            let total=cache_work(g,h,met)
                                .saturating_add(qcost.saturating_mul(expected_queries as u128));
                            if total<best{best=total;best_here=Some(suffix);}
                        }
                        if let Some(suffix)=best_here{
                            chosen=cache_strategy(quotient,suffix);
                            layout=Some(finalize_plan(base,h,suffix)?);
                        }
                    }
                }
            },
            Strategy::Dense|Strategy::Support|Strategy::Quotient|Strategy::Composed=>{
                if pairs>MAX_PAIRS{return Err(Error::SizeLimit)}
                let quotient=matches!(strategy,Strategy::Quotient|Strategy::Composed);
                let suffix=matches!(strategy,Strategy::Support|Strategy::Composed);
                let mut base=make_plan(g,sources,receivers,&group,quotient)?;
                if suffix{add_support(g,h,&mut base)?;}
                let met=plan_metrics(&base,h,suffix)?;
                if met.samples>MAX_CACHE_SAMPLES||cache_work(g,h,met)>MAX_SOLVER_WORK{return Err(Error::SizeLimit)}
                if met.logical>logical_budget{return Err(Error::BudgetExceeded)}
                layout=Some(finalize_plan(base,h,suffix)?);
            }
        }
        // Release the symmetry group and temporary planning data before sampling.
        drop(group);
        if chosen==Strategy::Direct&&work_direct(g,h)>MAX_SOLVER_WORK{return Err(Error::SizeLimit)}
        let cache=if let Some(l)=layout{Some(build_cache(g,h,l)?)}else{None};
        let s=copied(sources)?;let r=copied(receivers)?;let source_lookup=source_index(sources)?;
        let (logical,solves,reps,omitted)=cache.as_ref().map_or((0,0,0,0),|c|(c.logical,c.solves,c.rows.len(),c.omitted));
        if logical>logical_budget{return Err(Error::InternalContract)}
        let mut p=Prepared{g:self.g.clone(),s,r,source_lookup,h,cache,stats:Stats{
            strategy:chosen,logical_bytes:logical,solves,representative_pairs:reps,retained_capacity_bytes:0,
            working_bytes_upper_bound:0,cache_build_workspace_bytes_upper_bound:0,
            automorphism_group_size:ng,omitted_samples:omitted,
        }};
        p.stats.retained_capacity_bytes=p.retained_bytes()?;
        p.stats.working_bytes_upper_bound=p.query_workspace_bytes(MAX_EVENTS)?;
        if p.stats.solves>0{p.stats.cache_build_workspace_bytes_upper_bound=bytes::<f64>(mul(g.n,5)?)?;}
        Ok(p)
    }
}
fn validate_contract(g:&Graph,s:&[usize],r:&[usize],h:usize,queries:usize)->R<()>{
    if s.is_empty()||r.is_empty()||h==0||queries==0{return Err(Error::InvalidContract)}
    if s.len()>g.n||r.len()>g.n||h>MAX_HORIZON{return Err(Error::SizeLimit)}
    let out=mul(h,r.len())?;if out>MAX_OUTPUT_SAMPLES{return Err(Error::SizeLimit)}
    for xs in [s,r]{
        let mut check=filled(g.n,false)?;
        for &x in xs{if x>=g.n||check[x]{return Err(Error::InvalidContract)}check[x]=true;}
    }Ok(())
}
fn source_index(s:&[usize])->R<Vec<Pair>>{
    let mut a=vec_cap(s.len())?;a.extend(s.iter().enumerate().map(|(i,&v)|(v,i)));a.sort_unstable();Ok(a)
}
fn source_slot(si:&[Pair],source:usize)->Option<usize>{
    si.binary_search_by_key(&source,|p|p.0).ok().map(|i|si[i].1)
}
fn validate_events(si:&[Pair],h:usize,e:&[Event])->R<()>{
    if e.len()>MAX_EVENTS{return Err(Error::SizeLimit)}
    if e.iter().any(|x|x.delay>=h||!x.gain.is_finite()||source_slot(si,x.source).is_none()){return Err(Error::InvalidEvent)}
    Ok(())
}
fn certify_perm(g:&Graph,p:&[usize])->R<()>{
    if p.len()!=g.n{return Err(Error::InvalidAutomorphism)}
    let mut seen=filled(g.n,false)?;
    for &x in p{if x>=g.n||seen[x]{return Err(Error::InvalidAutomorphism)}seen[x]=true;}
    for &(u,v,w) in &g.edges{
        let key=(p[u].min(p[v]),p[u].max(p[v]));
        let i=g.edges.binary_search_by_key(&key,|e|(e.0,e.1)).map_err(|_|Error::InvalidAutomorphism)?;
        if g.edges[i].2.to_bits()!=w.to_bits(){return Err(Error::InvalidAutomorphism)}
    }Ok(())
}
fn certified_group(g:&Graph,gens:&[Vec<usize>])->R<Vec<Vec<usize>>>{
    if gens.len()>MAX_GENERATORS{return Err(Error::GroupLimit)}
    let mut work=(gens.len()as u128)*((g.n as u128)+(g.edges.len()as u128)*((g.edges.len().max(1).ilog2()+2)as u128));
    if work>MAX_GROUP_WORK{return Err(Error::GroupLimit)}
    for p in gens{certify_perm(g,p)?;}
    let hasher=RandomState::new();
    let mut identity=vec_cap(g.n)?;identity.extend(0..g.n);
    let mut fingerprints=vec_cap(MAX_GROUP_SIZE)?;fingerprints.push(hasher.hash_one(&identity));
    let mut a=vec_cap(MAX_GROUP_SIZE)?;a.push(identity);
    let mut i=0;
    while i<a.len(){
        for p in gens{
            work=work.saturating_add(3*(g.n as u128)+a.len()as u128);
            if work>MAX_GROUP_WORK{return Err(Error::GroupLimit)}
            let mut comp=vec_cap(g.n)?;
            for &x in &a[i]{comp.push(p[x]);}
            let hash=hasher.hash_one(&comp);
            let mut duplicate=false;
            for (j,&f) in fingerprints.iter().enumerate(){
                if f==hash{
                    work=work.saturating_add(g.n as u128);
                    if work>MAX_GROUP_WORK{return Err(Error::GroupLimit)}
                    // Fingerprint is only an accelerator; equality is exact.
                    if a[j]==comp{duplicate=true;break}
                }
            }
            if duplicate{continue}
            if a.len()>=MAX_GROUP_SIZE||mul(a.len()+1,g.n)?>MAX_GROUP_ENTRIES{return Err(Error::GroupLimit)}
            fingerprints.push(hash);a.push(comp);
        }i+=1;
    }Ok(a)
}
fn radius(g:&Graph)->usize{if g.beta==0.{1}else{2}}
fn distances(g:&Graph,s:&[usize])->R<Vec<usize>>{
    let mut d=filled(g.n,usize::MAX)?;let mut q=vec_cap(g.n)?;
    for &x in s{if d[x]==usize::MAX{d[x]=0;q.push(x);}}
    let mut i=0;while i<q.len(){let x=q[i];i+=1;for &(y,_) in &g.adj[x]{if d[y]==usize::MAX{d[y]=d[x]+1;q.push(y);}}}
    Ok(d)
}
fn start(g:&Graph,d:usize,h:usize)->usize{
    if d==usize::MAX{h}else{d.div_ceil(radius(g)).min(h)}
}
fn zero_certified(g:&Graph,s:&[usize],r:&[usize],h:usize)->R<bool>{
    let d=distances(g,s)?;Ok(r.iter().all(|&v|start(g,d[v],h)==h))
}
fn anchor_set(g:&Graph,points:&[usize],group:&[Vec<usize>])->R<Vec<bool>>{
    let mut a=filled(g.n,false)?;
    for &p in points{let min=group.iter().map(|q|q[p]).min().ok_or(Error::InternalContract)?;a[min]=true;}
    Ok(a)
}
fn canonical(x:usize,y:usize,group:&[Vec<usize>],anchors:&[bool])->R<Pair>{
    let mut best=None;
    for p in group{for k in [(p[x],p[y]),(p[y],p[x])]{if anchors[k.0]&&best.is_none_or(|b|k<b){best=Some(k);}}}
    best.ok_or(Error::InternalContract)
}
#[derive(Clone,Copy,Debug)]
struct Row{source:usize,receiver:usize,start:usize,offset:usize}
#[derive(Debug)]
struct PairPlan{rows:Vec<Row>,lookup:Vec<usize>}
fn make_plan(g:&Graph,s:&[usize],r:&[usize],group:&[Vec<usize>],quotient:bool)->R<PairPlan>{
    let n=mul(s.len(),r.len())?;if n>MAX_PAIRS{return Err(Error::SizeLimit)}
    if quotient&&((n as u128)*(group.len()as u128)>MAX_PLAN_ORBIT_VISITS){return Err(Error::SizeLimit)}
    let mut raw=vec_cap(n)?;
    if quotient{
        let a=anchor_set(g,s,group)?;let b=anchor_set(g,r,group)?;
        let anchors=if b.iter().filter(|&&x|x).count()<a.iter().filter(|&&x|x).count(){b}else{a};
        for &x in s{for &y in r{raw.push(canonical(x,y,group,&anchors)?);}}
    }else{for &x in s{for &y in r{raw.push((x,y));}}}
    let mut keys=copied(&raw)?;keys.sort_unstable();keys.dedup();
    let mut lookup=vec_cap(n)?;
    for p in raw{lookup.push(keys.binary_search(&p).map_err(|_|Error::InternalContract)?);}
    let mut rows=vec_cap(keys.len())?;
    for (source,receiver) in keys{rows.push(Row{source,receiver,start:0,offset:0});}
    Ok(PairPlan{rows,lookup})
}
fn add_support(g:&Graph,h:usize,p:&mut PairPlan)->R<()>{
    let mut prev=None;let mut groups=0;
    for row in &p.rows{if prev!=Some(row.source){groups+=1;prev=Some(row.source);}}
    if (groups as u128)*((g.n as u128)+2*(g.edges.len()as u128))>MAX_SUPPORT_WORK{return Err(Error::SizeLimit)}
    let mut prev=None;let mut d=Vec::new();
    for row in &mut p.rows{
        if prev!=Some(row.source){d=distances(g,&[row.source])?;prev=Some(row.source);}
        row.start=start(g,d[row.receiver],h);
    }Ok(())
}
#[derive(Clone,Copy,Debug)]
struct Metrics{logical:usize,samples:usize,solves:usize,omitted:usize,reconstruct_terms:usize,row_visits:usize}
fn plan_metrics(p:&PairPlan,h:usize,suffix:bool)->R<Metrics>{
    let mut samples=0;let mut solves=0;let mut omitted=0;let mut row_visits=0;
    let mut i=0;
    while i<p.rows.len(){
        let mut j=i+1;while j<p.rows.len()&&p.rows[j].source==p.rows[i].source{j+=1;}
        let group=&p.rows[i..j];let mut live=false;
        for row in group{
            let a=if suffix{row.start}else{0};
            samples=add(samples,h-a)?;omitted=add(omitted,a)?;
            live|=a<h;
        }
        if live{solves+=1;row_visits=add(row_visits,mul(group.len(),h)?)?;}
        i=j;
    }
    let index=add(bytes::<Row>(p.rows.len())?,bytes::<usize>(p.lookup.len())?)?;
    let logical=add(bytes::<f64>(samples)?,index)?;
    let mut reconstruct_terms=0;
    for &i in &p.lookup{reconstruct_terms=add(reconstruct_terms,h-if suffix{p.rows[i].start}else{0})?;}
    Ok(Metrics{logical,samples,solves,omitted,reconstruct_terms,row_visits})
}
fn cache_strategy(quotient:bool,suffix:bool)->Strategy{
    match (quotient,suffix){(false,false)=>Strategy::Dense,(false,true)=>Strategy::Support,(true,false)=>Strategy::Quotient,(true,true)=>Strategy::Composed}
}
fn work_direct(g:&Graph,h:usize)->u128{
    let n=g.n as u128;let e=g.edges.len()as u128;
    (2*n+2*e+if g.beta==0.{0}else{n+2*e})*(h as u128)
}
fn cache_work(g:&Graph,h:usize,m:Metrics)->u128{
    work_direct(g,h).saturating_mul(m.solves as u128)
        .saturating_add(m.row_visits as u128).saturating_add(m.samples as u128)
}
fn cache_fits(g:&Graph,h:usize,m:Metrics,budget:usize)->bool{
    m.samples<=MAX_CACHE_SAMPLES&&m.logical<=budget&&cache_work(g,h,m)<=MAX_SOLVER_WORK
}
struct FinalPlan{p:PairPlan,met:Metrics}
fn finalize_plan(mut p:PairPlan,h:usize,suffix:bool)->R<FinalPlan>{
    let met=plan_metrics(&p,h,suffix)?;
    let mut total=0;
    for r in &mut p.rows{
        if !suffix{r.start=0;}
        r.offset=total;total=add(total,h-r.start)?;
    }
    if total!=met.samples{return Err(Error::InternalContract)}
    Ok(FinalPlan{p,met})
}
struct Kernel{old:Vec<f64>,u:Vec<f64>,next:Vec<f64>,lap:Vec<f64>,lap2:Vec<f64>}
impl Kernel{
    fn new(n:usize)->R<Self>{Ok(Self{old:filled(n,0.)?,u:filled(n,0.)?,next:filled(n,0.)?,lap:filled(n,0.)?,lap2:filled(n,0.)?})}
    fn reset(&mut self){self.old.fill(0.);self.u.fill(0.);self.next.fill(0.);self.lap.fill(0.);self.lap2.fill(0.);}
    fn step(&mut self,g:&Graph){
        lap(g,&self.u,&mut self.lap);
        if g.beta!=0.{lap(g,&self.lap,&mut self.lap2);}
        for i in 0..g.n{
            self.next[i]=2.*self.u[i]-self.old[i]+self.lap[i];
            if g.beta!=0.{self.next[i]-=g.beta*self.lap2[i];}
        }
    }
    fn finish(&mut self){std::mem::swap(&mut self.old,&mut self.u);std::mem::swap(&mut self.u,&mut self.next);}
}
fn lap(g:&Graph,u:&[f64],out:&mut[f64]){
    for (i,a) in g.adj.iter().enumerate(){out[i]=a.iter().map(|&(j,w)|w*(u[j]-u[i])).sum();}
}
fn direct_query(g:&Graph,r:&[usize],h:usize,e:&[Event])->R<Vec<f64>>{
    let mut k=Kernel::new(g.n)?;let mut order=vec_cap(e.len())?;order.extend(0..e.len());
    // stable input order for events at same tick, with no extra sorting array.
    order.sort_unstable_by_key(|&i|(e[i].delay,i));
    let mut out=vec_cap(mul(h,r.len())?)?;let mut i=0;
    for t in 0..h{
        k.step(g);
        while i<order.len()&&e[order[i]].delay==t{
            let ev=e[order[i]];i+=1;k.next[ev.source]+=ev.gain;
        }
        for &p in r{let x=k.next[p];if !x.is_finite(){return Err(Error::NonFiniteResponse)}out.push(x);}
        k.finish();
    }Ok(out)
}
#[derive(Debug)]
struct Cache{rows:Vec<Row>,lookup:Vec<usize>,values:Vec<f64>,logical:usize,solves:usize,omitted:usize}
fn build_cache(g:&Graph,h:usize,f:FinalPlan)->R<Cache>{
    let FinalPlan{p,met}=f;
    let mut values=filled(met.samples,0.)?;
    if met.solves==0{return Ok(Cache{rows:p.rows,lookup:p.lookup,values,logical:met.logical,solves:0,omitted:met.omitted})}
    let mut k=Kernel::new(g.n)?;let mut i=0;let mut solves=0;
    while i<p.rows.len(){
        let source=p.rows[i].source;let mut j=i+1;
        while j<p.rows.len()&&p.rows[j].source==source{j+=1;}
        let group=&p.rows[i..j];
        if group.iter().any(|a|a.start<h){
            solves+=1;k.reset();
            for t in 0..h{
                k.step(g);if t==0{k.next[source]+=1.;}
                for row in group{
                    if t>=row.start{
                        let x=k.next[row.receiver];
                        if !x.is_finite(){return Err(Error::NonFiniteResponse)}
                        values[row.offset+t-row.start]=x;
                    }
                }k.finish();
            }
        }i=j;
    }
    if solves!=met.solves{return Err(Error::InternalContract)}
    Ok(Cache{rows:p.rows,lookup:p.lookup,values,logical:met.logical,solves,omitted:met.omitted})
}
#[derive(Debug)]
pub struct Prepared{g:Arc<Graph>,s:Vec<usize>,r:Vec<usize>,source_lookup:Vec<Pair>,h:usize,cache:Option<Cache>,stats:Stats}
impl Prepared{
    pub fn stats(&self)->&Stats{&self.stats}
    pub fn sources(&self)->&[usize]{&self.s}
    pub fn receivers(&self)->&[usize]{&self.r}
    pub fn horizon(&self)->usize{self.h}
    pub fn query_workspace_bytes(&self,event_count:usize)->R<usize>{
        if event_count>MAX_EVENTS{return Err(Error::SizeLimit)}
        let output=bytes::<f64>(mul(self.h,self.r.len())?)?;
        match self.stats.strategy{
            Strategy::Direct=>add(add(output,bytes::<f64>(mul(5,self.g.n)?)?)?,bytes::<usize>(event_count)?),
            Strategy::Zero=>Ok(output),
            _=>mul(output,2),
        }
    }
    fn retained_bytes(&self)->R<usize>{
        let mut b=add(size_of::<Prepared>(),add(bytes::<usize>(self.s.capacity())?,bytes::<usize>(self.r.capacity())?)?)?;
        b=add(b,bytes::<Pair>(self.source_lookup.capacity())?)?;
        if let Some(c)=&self.cache{
            b=add(b,bytes::<Row>(c.rows.capacity())?)?;
            b=add(b,bytes::<usize>(c.lookup.capacity())?)?;
            b=add(b,bytes::<f64>(c.values.capacity())?)?;
        }Ok(b)
    }
    /// Time-major row layout: output[t * receivers.len() + j].
    /// Rejects stale model identity and nonfinite observations.
    pub fn query(&self,model:&Model,events:&[Event])->R<Vec<f64>>{
        if !Arc::ptr_eq(&self.g,&model.g){return Err(Error::StaleModel)}
        validate_events(&self.source_lookup,self.h,events)?;
        let h=self.h;let p=self.r.len();let n=mul(h,p)?;
        if self.stats.strategy==Strategy::Zero{return filled(n,0.)}
        let Some(c)=&self.cache else{return direct_query(&self.g,&self.r,h,events)};
        // Work bound before allocating output. Per-event remaining time
        // times receivers overestimates every possible suffix multiply.
        let terms=events.iter().try_fold(0u128,|acc,ev|acc.checked_add(((h-ev.delay)as u128)*(p as u128))).ok_or(Error::SizeOverflow)?;
        if terms>MAX_QUERY_TERMS{return Err(Error::SizeLimit)}
        let mut pair_major=filled(n,0.)?;
        for ev in events{
            let i=source_slot(&self.source_lookup,ev.source).ok_or(Error::InvalidEvent)?;
            for (j,&ri) in c.lookup[i*p..(i+1)*p].iter().enumerate(){
                let row=c.rows[ri];let a=row.start+ev.delay;
                if a>=h{continue}
                let count=h-a;
                let src=&c.values[row.offset..row.offset+count];
                let dst=&mut pair_major[j*h+a..(j+1)*h];
                for (&x,y) in src.iter().zip(dst){*y+=x*ev.gain;}
            }
        }
        if pair_major.iter().any(|x|!x.is_finite()){return Err(Error::NonFiniteResponse)}
        let mut out=filled(n,0.)?;
        for tt in (0..h).step_by(16){for jj in (0..p).step_by(32){
            for t in tt..(tt+16).min(h){for j in jj..(jj+32).min(p){out[t*p+j]=pair_major[j*h+t];}}
        }}Ok(out)
    }
}
