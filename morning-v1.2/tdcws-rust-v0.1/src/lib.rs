//! Internal exact finite schedule experiment; not a stable physical solver.
use std::{sync::Arc,collections::BTreeMap};
const NMAX:usize=4096;
const HMAX:usize=32;
const ENTRY_MAX:usize=1_000_000;
const SAMPLE_MAX:usize=4_000_000;
const WORK_MAX:usize=128_000_000;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Error { BadSchedule,Duplicate,Incompatible,WrongOrigin,BadKey,SizeLimit,Overflow }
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
