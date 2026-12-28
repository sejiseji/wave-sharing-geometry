//! SPWS-008: sparse demand pairs and certified endpoint covers.
//! Exact minimum only in the restricted endpoint-unit-solve model on
//! role-disjoint active bipartite demands. Kőnig's theorem is established.
#![forbid(unsafe_code)]
use std::{fmt,mem::size_of};
use wsg_core::{Model,Event,MAX_EVENTS,MAX_HORIZON,MAX_OUTPUT_SAMPLES};
pub const MAX_DEMANDS:usize=16_384;
pub const MAX_SUPPORT_WORK:u128=64_000_000;
pub const MAX_COVER_WORK:u128=64_000_000;
pub const MAX_BANK_SAMPLES:usize=8_388_608;
pub const MAX_PREP_WORK:u128=1_000_000_000;
pub const MAX_QUERY_TERMS:u128=100_000_000;
const ZERO:usize=usize::MAX;
type Edge=(usize,usize,f64);
type Index=(usize,usize);
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct Pair{pub source:usize,pub receiver:usize}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Policy{Sources,Receivers,Conventional,Greedy,ExactBipartite,Auto}
#[derive(Debug,PartialEq,Eq)]
pub enum Error{Core(wsg_core::Error),InvalidContract,DuplicatePair,RoleOverlap,SizeLimit,SizeOverflow,Allocation,InvalidEvent,StaleGraph,NonFinite,BudgetExceeded,Certificate,SupportContract}
impl From<wsg_core::Error> for Error{fn from(e:wsg_core::Error)->Self{Self::Core(e)}}
impl fmt::Display for Error{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{write!(f,"{self:?}")}}
impl std::error::Error for Error{}
type R<T>=Result<T,Error>;
fn mul(a:usize,b:usize)->R<usize>{a.checked_mul(b).ok_or(Error::SizeOverflow)}
fn add(a:usize,b:usize)->R<usize>{a.checked_add(b).ok_or(Error::SizeOverflow)}
fn bytes<T>(n:usize)->R<usize>{mul(n,size_of::<T>())}
fn cap<T>(n:usize)->R<Vec<T>>{if bytes::<T>(n)?>isize::MAX as usize{return Err(Error::SizeOverflow)}let mut a=Vec::new();a.try_reserve_exact(n).map_err(|_|Error::Allocation)?;Ok(a)}
fn copied<T:Copy>(v:&[T])->R<Vec<T>>{let mut a=cap(v.len())?;a.extend_from_slice(v);Ok(a)}
fn filled<T:Clone>(n:usize,x:T)->R<Vec<T>>{let mut a=cap(n)?;a.resize(n,x);Ok(a)}
fn unique(mut a:Vec<usize>)->Vec<usize>{a.sort_unstable();a.dedup();a}
pub struct Graph{model:Model,n:usize,edges:usize,beta:f64,adj:Vec<Vec<usize>>}
impl Graph{
    pub fn new(n:usize,e:&[Edge],beta:f64)->R<Self>{
        let model=Model::new(n,e,beta)?;
        let mut count=filled(n,0usize)?;for &(a,b,_) in e{count[a]+=1;count[b]+=1;}
        let mut adj=cap(n)?;for k in count{adj.push(cap(k)?);}
        for &(a,b,_) in e{adj[a].push(b);adj[b].push(a);}
        for a in &mut adj{a.sort_unstable();}
        Ok(Self{model,n,edges:e.len(),beta,adj})
    }
    pub fn model(&self)->&Model{&self.model}
}
fn validate(g:&Graph,pairs:&[Pair],h:usize)->R<()>{
    if pairs.is_empty()||h==0{return Err(Error::InvalidContract)}
    if pairs.len()>MAX_DEMANDS||h>MAX_HORIZON||mul(pairs.len(),h)?>MAX_OUTPUT_SAMPLES{return Err(Error::SizeLimit)}
    if pairs.iter().any(|p|p.source>=g.n||p.receiver>=g.n){return Err(Error::InvalidContract)}
    let mut s=copied(pairs)?;s.sort_unstable();
    if s.windows(2).any(|x|x[0]==x[1]){return Err(Error::DuplicatePair)}
    Ok(())
}
fn distances(g:&Graph,s:usize)->R<Vec<usize>>{
    let mut d=filled(g.n,usize::MAX)?;let mut q=cap(g.n)?;d[s]=0;q.push(s);let mut i=0;
    while i<q.len(){let v=q[i];i+=1;for &w in &g.adj[v]{if d[w]==usize::MAX{d[w]=d[v]+1;q.push(w);}}}Ok(d)
}
fn supports(g:&Graph,p:&[Pair],h:usize)->R<Vec<usize>>{
    let mut order=cap(p.len())?;order.extend(p.iter().enumerate().map(|(i,p)|(p.source,i)));order.sort_unstable();
    let ns=1+order.windows(2).filter(|x|x[0].0!=x[1].0).count();
    if ns as u128*(g.n as u128+2*g.edges as u128)>MAX_SUPPORT_WORK{return Err(Error::SizeLimit)}
    let mut r=filled(p.len(),h)?;let mut prev=None;let mut d=Vec::new();
    for (s,i) in order{if prev!=Some(s){d=distances(g,s)?;prev=Some(s);}
        let a=d[p[i].receiver];r[i]=if a==usize::MAX{h}else{a.div_ceil(if g.beta==0.{1}else{2}).min(h)};
    }Ok(r)
}
fn endpoint_sets(p:&[Pair])->R<(Vec<usize>,Vec<usize>)>{
    let mut s=cap(p.len())?;let mut r=cap(p.len())?;
    for x in p{s.push(x.source);r.push(x.receiver);}
    Ok((unique(s),unique(r)))
}
fn covered(p:&[Pair],c:&[usize])->bool{p.iter().all(|x|c.binary_search(&x.source).is_ok()||c.binary_search(&x.receiver).is_ok())}
fn disjoint(a:&[usize],b:&[usize])->bool{a.iter().all(|x|b.binary_search(x).is_err())}
#[derive(Debug)]
struct Cover{anchors:Vec<usize>,matching:Vec<Pair>,exact:bool,method:Policy}
fn conventional(s:&[usize],r:&[usize])->R<Cover>{
    let (anchors,method)=if s.len()<=r.len(){(copied(s)?,Policy::Sources)}else{(copied(r)?,Policy::Receivers)};
    Ok(Cover{anchors,matching:vec![],exact:false,method})
}
/// Augmenting paths, then the alternating-reachability construction.
/// Verify both sides of the matching-cover certificate.
fn bipartite(p:&[Pair],s:&[usize],r:&[usize])->R<Cover>{
    if !disjoint(s,r){return Err(Error::RoleOverlap)}
    let l=s.len();let nr=r.len();
    let work=(l as u128+1)*(l as u128+nr as u128+p.len()as u128);
    if work>MAX_COVER_WORK{return Err(Error::SizeLimit)}
    let mut counts=filled(l,0usize)?;
    for x in p{counts[s.binary_search(&x.source).map_err(|_|Error::Certificate)?]+=1;}
    let mut adj=cap(l)?;for c in counts{adj.push(cap(c)?);}
    for x in p{
        let a=s.binary_search(&x.source).map_err(|_|Error::Certificate)?;
        let b=r.binary_search(&x.receiver).map_err(|_|Error::Certificate)?;
        adj[a].push(b);
    }
    for a in &mut adj{a.sort_unstable();}
    let mut ml=filled(l,ZERO)?;let mut mr=filled(nr,ZERO)?;
    let mut seen_l=filled(l,false)?;let mut parent_r=filled(nr,ZERO)?;let mut q=cap(l)?;
    // Build a maximum matching by considering each left vertex in turn.
    for root in 0..l{
        if ml[root]!=ZERO{continue}
        seen_l.fill(false);parent_r.fill(ZERO);q.clear();q.push(root);seen_l[root]=true;
        let mut k=0;let mut free=None;
        'search:while k<q.len(){
            let a=q[k];k+=1;
            for &b in &adj[a]{
                if ml[a]==b||parent_r[b]!=ZERO{continue}
                parent_r[b]=a;
                if mr[b]==ZERO{free=Some(b);break 'search}
                let a2=mr[b];if !seen_l[a2]{seen_l[a2]=true;q.push(a2);}
            }
        }
        if let Some(mut b)=free{
            loop{
                let a=parent_r[b];if a==ZERO{return Err(Error::Certificate)}
                let prev=ml[a];ml[a]=b;mr[b]=a;
                if prev==ZERO{break}
                b=prev;
            }
        }
    }
    // Z = alternating reachable from all unmatched left vertices.
    seen_l.fill(false);parent_r.fill(ZERO);q.clear();
    for a in 0..l{if ml[a]==ZERO{seen_l[a]=true;q.push(a);}}
    let mut k=0;
    while k<q.len(){
        let a=q[k];k+=1;
        for &b in &adj[a]{
            if ml[a]==b||parent_r[b]!=ZERO{continue}
            parent_r[b]=a;
            let a2=mr[b];if a2==ZERO{return Err(Error::Certificate)}
            if !seen_l[a2]{seen_l[a2]=true;q.push(a2);}
        }
    }
    let mut anchors=cap(add(l,nr)?)?;
    for (i,&x) in s.iter().enumerate(){if !seen_l[i]{anchors.push(x);}}
    for (i,&x) in r.iter().enumerate(){if parent_r[i]!=ZERO{anchors.push(x);}}
    anchors.sort_unstable();
    let mut matching=cap(l.min(nr))?;
    for (i,&b) in ml.iter().enumerate(){
        if b!=ZERO{
            if mr[b]!=i||adj[i].binary_search(&b).is_err(){return Err(Error::Certificate)}
            matching.push(Pair{source:s[i],receiver:r[b]});
        }
    }
    // A matching is a lower bound on any endpoint cover. Equality certifies
    // the chosen minimum without relying on the algorithm alone.
    if !covered(p,&anchors)||anchors.len()!=matching.len(){return Err(Error::Certificate)}
    Ok(Cover{anchors,matching,exact:true,method:Policy::ExactBipartite})
}
fn greedy(p:&[Pair],s:&[usize],r:&[usize])->R<Cover>{
    let mut vertices=cap(add(s.len(),r.len())?)?;vertices.extend_from_slice(s);vertices.extend_from_slice(r);let v=unique(vertices);
    let mut es=cap(p.len())?;
    for a in p{let i=v.binary_search(&a.source).map_err(|_|Error::Certificate)?;let j=v.binary_search(&a.receiver).map_err(|_|Error::Certificate)?;es.push((i.min(j),i.max(j)));}
    es.sort_unstable();es.dedup();
    if (v.len()as u128)*((v.len()+es.len())as u128)>MAX_COVER_WORK{return conventional(s,r)}
    let mut alive=filled(es.len(),true)?;let mut remaining=es.len();let mut count=filled(v.len(),0usize)?;
    let mut anchors=cap(v.len())?;
    while remaining>0{
        count.fill(0);
        for (i,&(a,b)) in es.iter().enumerate(){
            if alive[i]{count[a]+=1;if a!=b{count[b]+=1;}}
        }
        let Some((i,&n))=count.iter().enumerate().max_by_key(|&(i,n)|(*n,usize::MAX-i)) else{return Err(Error::Certificate)};
        if n==0{return Err(Error::Certificate)}
        anchors.push(v[i]);
        for (j,&(a,b)) in es.iter().enumerate(){if alive[j]&&(a==i||b==i){alive[j]=false;remaining-=1;}}
    }
    anchors.sort_unstable();if !covered(p,&anchors){return Err(Error::Certificate)}
    let other=conventional(s,r)?;
    if other.anchors.len()<anchors.len(){Ok(other)}else{Ok(Cover{anchors,matching:vec![],exact:false,method:Policy::Greedy})}
}
fn choose(p:&[Pair],s:&[usize],r:&[usize],policy:Policy)->R<Cover>{
    match policy{
        Policy::Sources=>Ok(Cover{anchors:copied(s)?,matching:vec![],exact:false,method:Policy::Sources}),
        Policy::Receivers=>Ok(Cover{anchors:copied(r)?,matching:vec![],exact:false,method:Policy::Receivers}),
        Policy::Conventional=>conventional(s,r),
        Policy::Greedy=>greedy(p,s,r),
        Policy::ExactBipartite=>bipartite(p,s,r),
        Policy::Auto=>{
            if disjoint(s,r){match bipartite(p,s,r){Ok(c)=>Ok(c),Err(Error::SizeLimit)=>greedy(p,s,r),Err(e)=>Err(e)}}
            else{greedy(p,s,r)}
        },
    }
}
#[derive(Clone,Copy,Debug)]
struct Row{anchor:usize,target:usize,start:usize,offset:usize}
#[derive(Clone,Debug)]
pub struct Stats{
    pub requested_pairs:usize,pub active_pairs:usize,pub active_sources:usize,pub active_receivers:usize,
    pub min_role_count:usize,pub method:Policy,pub endpoint_optimal:bool,pub anchors:Vec<usize>,
    pub matching:Vec<Pair>,pub solves:usize,pub response_rows:usize,pub logical_bytes:usize,
    pub retained_capacity_bytes:usize,pub omitted_requested_samples:usize,pub stored_samples:usize,
}
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
struct RowKey{anchor:usize,target:usize,start:usize}
pub struct Bank<'a>{g:&'a Graph,p:Vec<Pair>,h:usize,rows:Vec<Row>,lookup:Vec<usize>,value:Vec<f64>,source_order:Vec<Index>,stats:Stats}
impl<'a> Bank<'a>{
    pub fn prepare(g:&'a Graph,p:&[Pair],h:usize,policy:Policy,budget:usize)->R<Self>{
        validate(g,p,h)?;
        let starts=supports(g,p,h)?;
        let mut active=cap(p.len())?;
        for (i,&a) in starts.iter().enumerate(){if a<h{active.push(p[i]);}}
        let (s,r)=endpoint_sets(&active)?;
        let c=choose(&active,&s,&r,policy)?;
        if !covered(&active,&c.anchors){return Err(Error::Certificate)}
        let mut req=cap(p.len())?;let mut keys=cap(active.len())?;
        for (i,x) in p.iter().enumerate(){
            if starts[i]>=h{req.push(None);continue}
            let sl=c.anchors.binary_search(&x.source).is_ok();
            let rl=c.anchors.binary_search(&x.receiver).is_ok();
            let anchor=match (sl,rl){(true,true)=>x.source.min(x.receiver),(true,false)=>x.source,(false,true)=>x.receiver,_=>return Err(Error::Certificate)};
            let target=if anchor==x.source{x.receiver}else{x.source};
            let k=RowKey{anchor,target,start:starts[i]};keys.push(k);req.push(Some(k));
        }
        keys.sort_unstable();keys.dedup();
        // Reciprocity implies the same unordered pair has the same BFS bound.
        if keys.windows(2).any(|a|a[0].anchor==a[1].anchor&&a[0].target==a[1].target){return Err(Error::SupportContract)}
        let mut rows=cap(keys.len())?;let mut n=0usize;let mut solves=0;let mut prev=None;
        for k in &keys{
            if prev!=Some(k.anchor){solves+=1;prev=Some(k.anchor);}
            rows.push(Row{anchor:k.anchor,target:k.target,start:k.start,offset:n});n=add(n,h-k.start)?;
        }
        if c.exact&&solves!=c.anchors.len(){return Err(Error::Certificate)}
        if n>MAX_BANK_SAMPLES{return Err(Error::SizeLimit)}
        let per_step=2*g.n as u128+2*g.edges as u128+if g.beta==0.{0}else{g.n as u128+2*g.edges as u128};
        if per_step*h as u128*solves as u128+(rows.len()as u128)*(h as u128)>MAX_PREP_WORK{return Err(Error::SizeLimit)}
        let mut lookup=cap(req.len())?;
        for k in req{lookup.push(match k{None=>ZERO,Some(k)=>keys.binary_search(&k).map_err(|_|Error::Certificate)?});}
        let logical=add(add(bytes::<f64>(n)?,bytes::<Row>(rows.len())?)?,bytes::<usize>(lookup.len())?)?;
        if logical>budget{return Err(Error::BudgetExceeded)}
        // Execute a single unit impulse solve per selected *used* endpoint;
        // only the required opposite endpoints are read.
        let mut value=filled(n,0.)?;let mut i=0;let mut used_solves=0;
        while i<rows.len(){
            let anchor=rows[i].anchor;let mut j=i+1;while j<rows.len()&&rows[j].anchor==anchor{j+=1;}
            let mut target=cap(j-i)?;target.extend(rows[i..j].iter().map(|k|k.target));
            let z=g.model.direct(&[anchor],&target,h,&[Event{source:anchor,delay:0,gain:1.}])?;
            used_solves+=1;
            for (k,row) in rows[i..j].iter().enumerate(){
                for t in 0..row.start{if z[t*target.len()+k]!=0.{return Err(Error::SupportContract)}}
                for t in row.start..h{value[row.offset+t-row.start]=z[t*target.len()+k];}
            }i=j;
        }
        if used_solves!=solves{return Err(Error::Certificate)}
        let mut source_order=cap(p.len())?;source_order.extend(p.iter().enumerate().map(|(i,p)|(p.source,i)));source_order.sort_unstable();
        let demand=copied(p)?;let mut retained=size_of::<Self>();
        for b in [bytes::<Pair>(demand.capacity())?,bytes::<Row>(rows.capacity())?,bytes::<usize>(lookup.capacity())?,bytes::<f64>(value.capacity())?,
            bytes::<Index>(source_order.capacity())?,bytes::<usize>(c.anchors.capacity())?,bytes::<Pair>(c.matching.capacity())?]{retained=add(retained,b)?;}
        let omitted=starts.iter().try_fold(0usize,|a,&b|add(a,b))?;
        let stats=Stats{requested_pairs:p.len(),active_pairs:active.len(),active_sources:s.len(),active_receivers:r.len(),min_role_count:s.len().min(r.len()),
           method:c.method,endpoint_optimal:c.exact,anchors:c.anchors,matching:c.matching,solves,response_rows:rows.len(),logical_bytes:logical,
           retained_capacity_bytes:retained,omitted_requested_samples:omitted,stored_samples:n};
        Ok(Self{g,p:demand,h,rows,lookup,value,source_order,stats})
    }
    pub fn stats(&self)->&Stats{&self.stats}
    pub fn pairs(&self)->&[Pair]{&self.p}
    pub fn horizon(&self)->usize{self.h}
    pub fn unit_value(&self,pair_index:usize,t:usize)->R<f64>{
        if pair_index>=self.p.len()||t>=self.h{return Err(Error::InvalidContract)}
        let i=self.lookup[pair_index];
        if i==ZERO{return Ok(0.)}
        let r=self.rows[i];
        if t<r.start{Ok(0.)}else{Ok(self.value[r.offset+t-r.start])}
    }
    fn source_range(&self,s:usize)->std::ops::Range<usize>{
        let a=self.source_order.partition_point(|x|x.0<s);let b=self.source_order.partition_point(|x|x.0<=s);a..b
    }
    /// Time-major requested-pair observations. A pair uses events only
    /// from its declared source, even when its representative is reversed.
    pub fn query(&self,g:&Graph,e:&[Event])->R<Vec<f64>>{
        if !std::ptr::eq(g,self.g){return Err(Error::StaleGraph)}
        if e.len()>MAX_EVENTS{return Err(Error::SizeLimit)}
        let h=self.h;let p=self.p.len();
        let mut visits=0u128;
        for x in e{
            let range=self.source_range(x.source);
            if x.delay>=h||!x.gain.is_finite()||range.is_empty(){return Err(Error::InvalidEvent)}
            visits=visits.saturating_add(2*range.len()as u128);
            if visits>MAX_QUERY_TERMS{return Err(Error::SizeLimit)}
        }
        let mut work=visits;
        for x in e{
            if x.gain==0.{continue}
            for j in self.source_range(x.source){
                let i=self.lookup[self.source_order[j].1];if i==ZERO{continue}
                work=work.saturating_add(h.saturating_sub(x.delay+self.rows[i].start)as u128);
                if work>MAX_QUERY_TERMS{return Err(Error::SizeLimit)}
            }
        }
        let mut pm=filled(mul(h,p)?,0.)?;
        for x in e{
            if x.gain==0.{continue}
            for j in self.source_range(x.source){
                let p=self.source_order[j].1;let i=self.lookup[p];if i==ZERO{continue}
                let row=self.rows[i];let a=x.delay+row.start;if a>=h{continue}
                let src=&self.value[row.offset..row.offset+h-a];
                let dst=&mut pm[p*h+a..(p+1)*h];
                for (&v,y) in src.iter().zip(dst){*y+=v*x.gain;}
            }
        }
        if pm.iter().any(|x|!x.is_finite()){return Err(Error::NonFinite)}
        let mut out=filled(mul(h,p)?,0.)?;
        for tt in (0..h).step_by(16){for pp in (0..p).step_by(32){for t in tt..(tt+16).min(h){for j in pp..(pp+32).min(p){out[t*p+j]=pm[j*h+t];}}}}
        Ok(out)
    }
}
