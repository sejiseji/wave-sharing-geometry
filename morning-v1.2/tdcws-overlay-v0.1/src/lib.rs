//! Internal exact finite schedule experiment; not a stable physical solver.
use std::{sync::Arc,collections::BTreeMap};
const NMAX:usize=4096;
const HMAX:usize=32;
const ENTRY_MAX:usize=1_000_000;
const SAMPLE_MAX:usize=4_000_000;
const WORK_MAX:usize=128_000_000;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Error { BadSchedule,Duplicate,Incompatible,WrongOrigin,BadKey,SizeLimit,Overflow,DepthLimit }
type Result<T>=std::result::Result<T,Error>;
type Edge=(usize,usize,i64);
#[derive(Debug)]
struct Step { incoming:Vec<Vec<(usize,i64)>>, outgoing:Vec<Vec<(usize,i64)>>, edges:Vec<Edge> }
#[derive(Debug)]
pub struct Schedule { n:usize, steps:Vec<Step>, entries:usize }
impl Schedule {
 pub fn new(n:usize,steps:Vec<Vec<Edge>>)->Result<Arc<Self>> {
  if n==0 || n>NMAX || steps.len()>HMAX {return Err(Error::SizeLimit)}
  let entries=steps.iter().try_fold(0usize,|a,s|a.checked_add(s.len()).ok_or(Error::SizeLimit))?;
  if entries>ENTRY_MAX{return Err(Error::SizeLimit)}
  let mut out=Vec::with_capacity(steps.len());
  for mut edges in steps {
   if edges.iter().any(|&(r,c,w)|r>=n||c>=n||w==0||!(-16..=16).contains(&w)){return Err(Error::BadSchedule)}
   edges.sort_unstable_by_key(|&(r,c,_)|(r,c));
   if edges.windows(2).any(|w| (w[0].0,w[0].1)==(w[1].0,w[1].1)){return Err(Error::Duplicate)}
   let mut incoming=vec![Vec::new();n]; let mut outgoing=vec![Vec::new();n];
   for &(r,c,w) in &edges {incoming[r].push((c,w));outgoing[c].push((r,w));}
   out.push(Step{incoming,outgoing,edges});
  }
  Ok(Arc::new(Self{n,steps:out,entries}))
 }
 pub fn n(&self)->usize{self.n}
 pub fn h(&self)->usize{self.steps.len()}
}
#[derive(Debug)]
struct Response { values:Vec<i128> }
#[derive(Debug)]
pub struct Cache { origin:Arc<Schedule>, responses:BTreeMap<(usize,usize),Response> }
#[derive(Debug,Default,Clone,Copy)]
pub struct Stats { pub samples:usize,pub possible_changed:usize,pub changed:usize,pub reused_nonzero:usize,pub reused_zero:usize,pub recomputed_rows:usize,pub delta_entries:usize }
fn check_keys(a:&Schedule,keys:&[(usize,usize)])->Result<()> {
 let mut samples=0usize;let mut work=0usize;
 for &(s,d) in keys {
  if s>=a.n||d>a.h(){return Err(Error::BadKey)}
  samples=samples.checked_add(a.n*(a.h()-d+1)).ok_or(Error::SizeLimit)?;
  work=work.checked_add(a.entries+a.n*3*(a.h()-d+1)).ok_or(Error::SizeLimit)?;
  if samples>SAMPLE_MAX||work>WORK_MAX{return Err(Error::SizeLimit)}
 }
 let sorted=keys.iter().collect::<std::collections::BTreeSet<_>>();
 if sorted.len()!=keys.len(){return Err(Error::Duplicate)}
 Ok(())
}
fn add(a:i128,b:i128)->Result<i128>{a.checked_add(b).ok_or(Error::Overflow)}
fn mul(a:i128,b:i128)->Result<i128>{a.checked_mul(b).ok_or(Error::Overflow)}
fn sub(a:i128,b:i128)->Result<i128>{a.checked_sub(b).ok_or(Error::Overflow)}
// u_age numerator scale 4^age. Recurrence memory term is 16*old.
fn solve(a:&Schedule,s:usize,d:usize,end:usize)->Result<Response>{
 let n=a.n;
  let mut values=vec![0i128;n*(end-d+1)];
  values[s]=1;
  // Sparse active-value scatter; not dense matrix multiplication.
  let mut active=vec![s];let mut prev_active=Vec::new();
  let mut touched=Vec::new();let mut marked=vec![false;n];
  for q in d..end{
   let age=q-d;let(curblock,nextblock)=values.split_at_mut((age+1)*n);
   let cur=&curblock[age*n..(age+1)*n];let next=&mut nextblock[..n];
   for &c in &active{for &(r,w) in &a.steps[q].outgoing[c]{
    if !marked[r]{marked[r]=true;touched.push(r)}
    next[r]=add(next[r],mul(cur[c],w as i128)?)?;
   }}
   if age>0{let old=&curblock[(age-1)*n..age*n];for &r in &prev_active{
    if !marked[r]{marked[r]=true;touched.push(r)}
    next[r]=sub(next[r],mul(old[r],16)?)?;
   }}
   std::mem::swap(&mut prev_active,&mut active);active.clear();
   for r in touched.drain(..){marked[r]=false;if next[r]!=0{active.push(r)}}
  }
  Ok(Response{values})
}
pub fn direct(a:&Arc<Schedule>,keys:&[(usize,usize)])->Result<Cache>{
 check_keys(a,keys)?;
 let mut responses=BTreeMap::new();
 for &(s,d)in keys{responses.insert((s,d),solve(a,s,d,a.h())?);}
 Ok(Cache{origin:a.clone(),responses})
}
// Independent direct observation workload: only solve through the latest
// requested observation for each launch, retain only three n-element state buffers per launch.
pub type Query=(usize,usize,usize,usize); // (s,d,r,t)
pub fn observe(a:&Arc<Schedule>,queries:&[Query])->Result<Vec<i128>>{
 if queries.len()>SAMPLE_MAX{return Err(Error::SizeLimit)}
 let mut group:BTreeMap<(usize,usize),Vec<(usize,usize,usize)>>=BTreeMap::new();
 for (i,&(s,d,r,t))in queries.iter().enumerate(){
  if s>=a.n||r>=a.n||d>t||t>a.h(){return Err(Error::BadKey)}
  group.entry((s,d)).or_default().push((i,r,t));
 }
 let keys=group.keys().copied().collect::<Vec<_>>();check_keys(a,&keys)?;
 let mut output=vec![0;queries.len()];
 for ((s,d),mut list)in group{
  list.sort_unstable_by_key(|x|x.2);
  let end=list.last().map(|x|x.2).unwrap_or(d);
  let n=a.n;let mut old=vec![0i128;n];let mut cur=vec![0i128;n];let mut next=vec![0i128;n];
  cur[s]=1;
  let mut active=vec![s];let mut prev_active=Vec::new();let mut touched=Vec::new();
  let mut marked=vec![false;n];let mut at=0;
  for t in d..=end{
   while at<list.len()&&list[at].2==t{let(i,r,_)=list[at];output[i]=cur[r];at+=1}
   if t==end{break}
   for &c in &active{for &(r,w) in &a.steps[t].outgoing[c]{
    if !marked[r]{marked[r]=true;touched.push(r)}
    next[r]=add(next[r],mul(cur[c],w as i128)?)?;
   }}
   for &r in &prev_active{
    if !marked[r]{marked[r]=true;touched.push(r)}
    next[r]=sub(next[r],mul(old[r],16)?)?;
   }
   // Clear only actually live old values before reusing the buffer.
   for &r in &prev_active{old[r]=0;}
   std::mem::swap(&mut old,&mut cur);std::mem::swap(&mut cur,&mut next);
   std::mem::swap(&mut prev_active,&mut active);active.clear();
   for r in touched.drain(..){marked[r]=false;if cur[r]!=0{active.push(r)}}
  }
 }
 Ok(output)
}
fn delta(a:&Step,b:&Step)->Vec<(usize,usize)>{
 let (mut i,mut j)=(0,0);let mut out=Vec::new();
 while i<a.edges.len()||j<b.edges.len(){
  match(a.edges.get(i),b.edges.get(j)){
   (Some(&(r,c,w)),Some(&(x,y,v)))if(r,c)==(x,y)=>{if w!=v{out.push((r,c))}i+=1;j+=1;}
   (Some(&(r,c,_)),Some(&(x,y,_)))if(r,c)<(x,y)=>{out.push((r,c));i+=1}
   (Some(_),Some(&(x,y,_)))=>{out.push((x,y));j+=1}
   (Some(&(r,c,_)),None)=>{out.push((r,c));i+=1}
   (None,Some(&(r,c,_)))=>{out.push((r,c));j+=1}
   (None,None)=>break
  }
 }
 out
}
impl Cache {
 pub fn get(&self,s:usize,d:usize,r:usize,t:usize)->Option<i128>{
  if r>=self.origin.n||t<d||t>self.origin.h(){return None}
  self.responses.get(&(s,d)).map(|v|v.values[(t-d)*self.origin.n+r])
 }
 pub fn logical_value_bytes(&self)->usize{self.responses.values().map(|r|16*r.values.len()).sum()}
 pub fn update(&self,expected_old:&Arc<Schedule>,new:&Arc<Schedule>)->Result<(Cache,Stats)>{
  if !Arc::ptr_eq(&self.origin,expected_old){return Err(Error::WrongOrigin)}
  let old=&self.origin;
  if old.n!=new.n||old.h()!=new.h(){return Err(Error::Incompatible)}
  let keys=self.responses.keys().copied().collect::<Vec<_>>();
  check_keys(new,&keys)?;check_keys(old,&keys)?;
  let deltas=new.steps.iter().zip(&old.steps).map(|(a,b)|delta(a,b)).collect::<Vec<_>>();
  let delta_entries=deltas.iter().map(Vec::len).sum::<usize>();
  if keys.len().checked_mul(old.entries+2*new.entries+delta_entries+4*new.n*(new.h()+1)).ok_or(Error::SizeLimit)?>WORK_MAX{return Err(Error::SizeLimit)}
  let mut stats=Stats{delta_entries,..Stats::default()};let mut responses=BTreeMap::new();let n=new.n;
  for(&(s,d),base)in &self.responses{
   let mut values=base.values.clone();
   let mut affected_nonzero=0usize;
   let mut diff=Vec::new();let mut prev_diff=Vec::new();let mut next_diff=Vec::new();let mut marked=vec![false;n];
   for q in d..new.h(){
    let age=q-d;let nextoff=(age+1)*n;
    // R_A(D) including the lifted memory dependency, union R_delta(P).
    // Exact baseline current values give P_actual, a safe tighter support.
    let mut mark=|r:usize|{if !marked[r]{marked[r]=true;next_diff.push(r)}};
    for &c in &diff{for &(r,_) in &new.steps[q].outgoing[c]{mark(r)}}
    for &r in &prev_diff{mark(r)}
    for &(r,c) in &deltas[q]{if base.values[age*n+c]!=0{mark(r)}}
    for &r in &next_diff{
     let mut y=0i128;
     for &(c,w) in &new.steps[q].incoming[r]{y=add(y,mul(values[age*n+c],w as i128)?)?}
     if age>0{y=sub(y,mul(values[(age-1)*n+r],16)?)?}
     affected_nonzero+=usize::from(base.values[nextoff+r]!=0);
     stats.changed+=usize::from(y!=base.values[nextoff+r]);values[nextoff+r]=y;
     stats.possible_changed+=1;stats.recomputed_rows+=1;marked[r]=false;
    }
    std::mem::swap(&mut prev_diff,&mut diff);std::mem::swap(&mut diff,&mut next_diff);next_diff.clear();
   }
   stats.samples+=values.len();
   stats.reused_nonzero+=base.values.iter().filter(|&&v|v!=0).count()-affected_nonzero;
   responses.insert((s,d),Response{values});
  }
  stats.reused_zero=stats.samples-stats.possible_changed-stats.reused_nonzero;
  Ok((Cache{origin:new.clone(),responses},stats))
 }
}

// Persistent sparse overlay: every patch maps a changed absolute response index
// to the new exact value, including zero. Parent revision is never modified.
const MAX_DEPTH:usize=3;
const MAX_PATCH_ENTRIES:usize=2_000_000;
type Patch=(usize,i128);
#[derive(Debug)]
pub struct Overlay {
 origin:Arc<Schedule>, bank:Arc<Cache>, parent:Option<Arc<Overlay>>,
 patches:BTreeMap<(usize,usize),Vec<Patch>>,depth:usize,
 samples:usize,nonzero:usize,chain_entries:usize,
}
#[derive(Debug,Clone,Copy)]
pub struct Memory {
 pub base_value_bytes:usize,
 pub chain_patch_entries:usize,
 pub chain_patch_payload_bytes:usize,
 pub chain_patch_capacity_bytes:usize,
 pub depth:usize,
}
fn patch_read(patches:&[&[Patch]],base:&[i128],idx:usize)->i128{
 for p in patches{if let Ok(i)=p.binary_search_by_key(&idx,|x|x.0){return p[i].1}}
 base[idx]
}
impl Overlay {
 pub fn from_cache(cache:Cache)->Arc<Self>{
  let samples=cache.responses.values().map(|x|x.values.len()).sum();
  let nonzero=cache.responses.values().map(|x|x.values.iter().filter(|&&v|v!=0).count()).sum();
  Arc::new(Self{origin:cache.origin.clone(),bank:Arc::new(cache),parent:None,patches:BTreeMap::new(),depth:0,samples,nonzero,chain_entries:0})
 }
 fn launch_patches(&self,key:(usize,usize))->Vec<&[Patch]>{
  let mut out=Vec::with_capacity(self.depth);
  let mut rev=self;
  loop{
   if let Some(p)=rev.patches.get(&key){out.push(p.as_slice());}
   if let Some(parent)=&rev.parent{rev=parent;}else{break}
  }
  out
 }
 pub fn get(&self,s:usize,d:usize,r:usize,t:usize)->Option<i128>{
  if r>=self.origin.n||t<d||t>self.origin.h(){return None}
  let key=(s,d);
  let base=self.bank.responses.get(&key)?;
  let idx=(t-d)*self.origin.n+r;
  // no allocation on single random access
  let mut rev=self;
  loop {
   if let Some(p)=rev.patches.get(&key){if let Ok(i)=p.binary_search_by_key(&idx,|x|x.0){return Some(p[i].1)}}
   if let Some(parent)=&rev.parent{rev=parent;}else{return Some(base.values[idx])}
  }
 }
 pub fn memory(&self)->Memory{
  let mut capacity=0;let mut rev=self;
  loop{
   capacity+=rev.patches.values().map(Vec::capacity).sum::<usize>();
   if let Some(parent)=&rev.parent{rev=parent;}else{break}
  }
  Memory{base_value_bytes:self.samples*std::mem::size_of::<i128>(),chain_patch_entries:self.chain_entries,chain_patch_payload_bytes:self.chain_entries*std::mem::size_of::<Patch>(),chain_patch_capacity_bytes:capacity*std::mem::size_of::<Patch>(),depth:self.depth}
 }
 pub fn nonzero_samples(&self)->usize{self.nonzero}
 // Materialization is explicit and leaves earlier revisions untouched.
 pub fn materialize(&self)->Arc<Self>{
  let mut responses=BTreeMap::new();
  for (&key,base) in &self.bank.responses{
   let mut values=base.values.clone();
   let mut patches=self.launch_patches(key);patches.reverse();
   for p in patches{for &(idx,v)in p{values[idx]=v;}}
   responses.insert(key,Response{values});
  }
  Self::from_cache(Cache{origin:self.origin.clone(),responses})
 }
 pub fn update(self:&Arc<Self>,expected_old:&Arc<Schedule>,new:&Arc<Schedule>)->Result<(Arc<Self>,Stats)>{
  if !Arc::ptr_eq(&self.origin,expected_old){return Err(Error::WrongOrigin)}
  if self.depth>=MAX_DEPTH{return Err(Error::DepthLimit)}
  let old=&self.origin;
  if old.n!=new.n||old.h()!=new.h(){return Err(Error::Incompatible)}
  let keys=self.bank.responses.keys().copied().collect::<Vec<_>>();
  check_keys(new,&keys)?;check_keys(old,&keys)?;
  let deltas=new.steps.iter().zip(&old.steps).map(|(a,b)|delta(a,b)).collect::<Vec<_>>();
  let delta_entries=deltas.iter().map(Vec::len).sum::<usize>();
  let cost=keys.len().checked_mul(old.entries+2*new.entries+delta_entries+4*new.n*(new.h()+1)).ok_or(Error::SizeLimit)?;
  // Coarse additional factor for bounded chain lookups (not an instruction count).
  if cost.checked_mul(self.depth+1).ok_or(Error::SizeLimit)?>WORK_MAX{return Err(Error::SizeLimit)}
  let mut stats=Stats{delta_entries,samples:self.samples,..Stats::default()};
  let mut patches=BTreeMap::new();let n=new.n;
  let mut affected_nonzero=0usize;let mut nonzero=self.nonzero;
  for (&key,base)in &self.bank.responses{
   let (_,d)=key;
   let ancestors=self.launch_patches(key);
   let read=|idx|patch_read(&ancestors,&base.values,idx);
   let mut patch=Vec::new();
   let mut diff=Vec::new();let mut prev_diff=Vec::new();let mut next_diff=Vec::new();let mut marked=vec![false;n];
   // Only current/two-step affected values require temporary storage.
   // Some(0) explicitly masks an old nonzero value.
   let mut prev_patch=vec![None;n];let mut cur_patch=vec![None;n];let mut next_patch=vec![None;n];
   for q in d..new.h(){
    let age=q-d;let nextoff=(age+1)*n;
    let mut mark=|r:usize|{if !marked[r]{marked[r]=true;next_diff.push(r)}};
    for &c in &diff{for &(r,_) in &new.steps[q].outgoing[c]{mark(r)}}
    for &r in &prev_diff{mark(r)}
    for &(r,c) in &deltas[q]{if read(age*n+c)!=0{mark(r)}}
    next_diff.sort_unstable();
    for &r in &next_diff{
     let mut y=0i128;
     for &(c,w)in &new.steps[q].incoming[r]{
      let v=cur_patch[c].unwrap_or_else(||read(age*n+c));
      y=add(y,mul(v,w as i128)?)?;
     }
     if age>0{
      let v=prev_patch[r].unwrap_or_else(||read((age-1)*n+r));
      y=sub(y,mul(v,16)?)?;
     }
     let b=read(nextoff+r);
     affected_nonzero+=usize::from(b!=0);
     if y!=b{
      if self.chain_entries+stats.changed>=MAX_PATCH_ENTRIES{return Err(Error::SizeLimit)}
      stats.changed+=1;
      nonzero=nonzero-usize::from(b!=0)+usize::from(y!=0);
      patch.push((nextoff+r,y));next_patch[r]=Some(y);
     }
     stats.possible_changed+=1;stats.recomputed_rows+=1;marked[r]=false;
    }
    for &r in &prev_diff{prev_patch[r]=None}
    std::mem::swap(&mut prev_patch,&mut cur_patch);std::mem::swap(&mut cur_patch,&mut next_patch);
    std::mem::swap(&mut prev_diff,&mut diff);std::mem::swap(&mut diff,&mut next_diff);next_diff.clear();
   }
   if !patch.is_empty(){patches.insert(key,patch);}
  }
  stats.reused_nonzero=self.nonzero-affected_nonzero;
  stats.reused_zero=self.samples-stats.possible_changed-stats.reused_nonzero;
  Ok((Arc::new(Self{origin:new.clone(),bank:self.bank.clone(),parent:Some(self.clone()),patches,depth:self.depth+1,samples:self.samples,nonzero,chain_entries:self.chain_entries+stats.changed}),stats))
 }
}
