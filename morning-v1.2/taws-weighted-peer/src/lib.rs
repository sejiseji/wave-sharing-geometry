//! Exact finite time-ordered adjoint experiment. Not physical reciprocity.
use std::{collections::{BTreeMap,VecDeque},sync::Arc};
const NMAX:usize=4096;
const HMAX:usize=32;
const ENTRY_MAX:usize=1_000_000;
const QUERY_MAX:usize=100_000;
const GROUP_MAX:usize=4096;
const WORK_MAX:usize=128_000_000;
const COVER_WORK_MAX:usize=64_000_000;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Error{BadSchedule,Duplicate,BadQuery,SizeLimit,Overflow,WrongOrigin}
type Result<T>=std::result::Result<T,Error>;
pub type Edge=(usize,usize,i64);
pub type Query=(usize,usize,usize,usize); // (source,launch,receiver,observation)
type Endpoint=(usize,usize);
#[derive(Debug)]
struct Step{incoming:Vec<Vec<(usize,i64)>>,outgoing:Vec<Vec<(usize,i64)>>,count:usize}
#[derive(Debug)]
pub struct Schedule{n:usize,steps:Vec<Step>}
impl Schedule{
 pub fn new(n:usize,steps:Vec<Vec<Edge>>)->Result<Arc<Self>>{
  if n==0||n>NMAX||steps.len()>HMAX{return Err(Error::SizeLimit)}
  let mut total=0usize;let mut out=Vec::new();
  for mut e in steps{
   total=total.checked_add(e.len()).ok_or(Error::SizeLimit)?;if total>ENTRY_MAX{return Err(Error::SizeLimit)}
   if e.iter().any(|&(r,c,w)|r>=n||c>=n||w==0||!(-16..=16).contains(&w)){return Err(Error::BadSchedule)}
   e.sort_unstable_by_key(|&(r,c,_)|(r,c));
   if e.windows(2).any(|w|(w[0].0,w[0].1)==(w[1].0,w[1].1)){return Err(Error::Duplicate)}
   let mut incoming=vec![Vec::new();n];let mut outgoing=vec![Vec::new();n];
   for &(r,c,w)in &e{incoming[r].push((c,w));outgoing[c].push((r,w))}
   out.push(Step{incoming,outgoing,count:e.len()});
  }
  Ok(Arc::new(Self{n,steps:out}))
 }
 pub fn n(&self)->usize{self.n}
 pub fn h(&self)->usize{self.steps.len()}
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Strategy{Forward,Adjoint,UnitCover,WeightedPrefix}
#[derive(Debug,Default,Clone,Copy,PartialEq,Eq)]
pub struct Stats{
 pub forward_groups:usize,pub adjoint_groups:usize,pub transitions:usize,pub direct_pairs:usize,
 pub cover_matching:usize,pub unique_edges:usize,pub work_upper:usize,pub weighted_cut_cost:u64,
}
#[derive(Debug)]
struct Group{endpoint:Endpoint,requests:Vec<(usize,usize,usize)>} // output index, opposite vertex, opposite time
#[derive(Debug)]
pub struct Plan{origin:Arc<Schedule>,length:usize,forward:Vec<Group>,adjoint:Vec<Group>,constants:Vec<(usize,i128)>,stats:Stats}
fn validate(a:&Schedule,queries:&[Query])->Result<()>{
 if queries.len()>QUERY_MAX{return Err(Error::SizeLimit)}
 if queries.iter().any(|&(s,d,r,t)|s>=a.n||r>=a.n||d>t||t>a.h()){return Err(Error::BadQuery)}
 Ok(())
}
// Bipartite maximum matching by iterative augmenting paths, followed by
// Konig's alternating-reachability minimum cardinality vertex cover.
pub fn minimum_unit_cover(left:usize,right:usize,edges:&[(usize,usize)])->Result<(Vec<bool>,Vec<bool>,usize)>{
 if left>GROUP_MAX||right>GROUP_MAX||edges.len()>QUERY_MAX||left.checked_mul(edges.len()+left+right).ok_or(Error::SizeLimit)?>COVER_WORK_MAX{return Err(Error::SizeLimit)}
 let mut adj=vec![Vec::new();left];
 for &(l,r)in edges{if l>=left||r>=right{return Err(Error::BadQuery)}adj[l].push(r);}
 for v in &mut adj{v.sort_unstable();v.dedup();}
 let mut ml=vec![None;left];let mut mr=vec![None;right];let mut cardinality=0;
 for root in 0..left{
  if ml[root].is_some(){continue}
  let mut seen_l=vec![false;left];let mut pred_r:Vec<Option<usize>>=vec![None;right];let mut queue=VecDeque::new();
  seen_l[root]=true;queue.push_back(root);
  let mut target=None;
  'search:while let Some(l)=queue.pop_front(){
   for &r in &adj[l]{
    if ml[l]==Some(r)||pred_r[r].is_some(){continue}
    pred_r[r]=Some(l);
    match mr[r]{
     None=>{target=Some(r);break 'search}
     Some(next)=>{if !seen_l[next]{seen_l[next]=true;queue.push_back(next);}}
    }
   }
  }
  if let Some(mut r)=target{
   loop{let l=pred_r[r].unwrap();let former=ml[l];ml[l]=Some(r);mr[r]=Some(l);if let Some(old)=former{r=old}else{break}}
   cardinality+=1;
  }
 }
 let mut zl=vec![false;left];let mut zr=vec![false;right];let mut q=VecDeque::new();
 for l in 0..left{if ml[l].is_none(){zl[l]=true;q.push_back(l)}}
 while let Some(l)=q.pop_front(){for &r in &adj[l]{if ml[l]==Some(r)||zr[r]{continue}zr[r]=true;if let Some(j)=mr[r]{if !zl[j]{zl[j]=true;q.push_back(j)}}}}
 let cl=zl.iter().map(|z|!z).collect::<Vec<_>>();let cr=zr;
 debug_assert_eq!(cl.iter().filter(|&&x|x).count()+cr.iter().filter(|&&x|x).count(),cardinality);
 debug_assert!(edges.iter().all(|&(l,r)|cl[l]||cr[r]));
 Ok((cl,cr,cardinality))
}
impl Plan{
 pub fn new(a:&Arc<Schedule>,queries:&[Query],strategy:Strategy)->Result<Self>{
  validate(a,queries)?;
  let mut constants=Vec::new();
  let mut cover_matching=0;let mut unique_edges=0;let mut weighted_cut_cost=0;
  let mut fw=BTreeMap::<Endpoint,Vec<_>>::new();let mut bw=BTreeMap::<Endpoint,Vec<_>>::new();
  if strategy==Strategy::UnitCover{
   let mut lm=BTreeMap::new();let mut rm=BTreeMap::new();
   for &(s,d,r,t)in queries{
    if d==t{continue}
    let l=lm.len();lm.entry((s,d)).or_insert(l);
    let k=rm.len();rm.entry((r,t)).or_insert(k);
   }
   if lm.len()>GROUP_MAX||rm.len()>GROUP_MAX{return Err(Error::SizeLimit)}
   let mut edges=queries.iter().filter(|x|x.1!=x.3).map(|&(s,d,r,t)|(lm[&(s,d)],rm[&(r,t)])).collect::<Vec<_>>();
   edges.sort_unstable();edges.dedup();unique_edges=edges.len();
   let(cl,cr,m)=minimum_unit_cover(lm.len(),rm.len(),&edges)?;cover_matching=m;
   for(i,&(s,d,r,t))in queries.iter().enumerate(){
    if d==t{constants.push((i,i128::from(s==r)));continue}
    if cl[lm[&(s,d)]]{fw.entry((s,d)).or_default().push((i,r,t))}
    else if cr[rm[&(r,t)]]{bw.entry((r,t)).or_default().push((i,s,d))}
    else{unreachable!("cover")}
   }
  }else if strategy==Strategy::WeightedPrefix{
   let mut lmax=BTreeMap::<Endpoint,usize>::new();let mut rmax=BTreeMap::<Endpoint,usize>::new();
   for &(s,d,r,t)in queries{if d==t{continue}let age=t-d;lmax.entry((s,d)).and_modify(|v|*v=(*v).max(age)).or_insert(age);rmax.entry((r,t)).and_modify(|v|*v=(*v).max(age)).or_insert(age);}
   if lmax.len()>GROUP_MAX||rmax.len()>GROUP_MAX{return Err(Error::SizeLimit)}
   let lkeys=lmax.keys().copied().collect::<Vec<_>>();let rkeys=rmax.keys().copied().collect::<Vec<_>>();
   let lm=lkeys.iter().enumerate().map(|(i,&k)|(k,i)).collect::<BTreeMap<_,_>>();
   let rm=rkeys.iter().enumerate().map(|(i,&k)|(k,i)).collect::<BTreeMap<_,_>>();
   let left=lkeys.iter().map(|k|(0..lmax[k]).map(|age|(a.steps[k.1+age].count+3*a.n)as u64).collect::<Vec<_>>()).collect::<Vec<_>>();
   let right=rkeys.iter().map(|k|(0..rmax[k]).map(|age|(a.steps[k.1-1-age].count+3*a.n)as u64).collect::<Vec<_>>()).collect::<Vec<_>>();
   let mut edges=queries.iter().filter(|x|x.1!=x.3).map(|&(s,d,r,t)|(lm[&(s,d)],t-d,rm[&(r,t)],t-d)).collect::<Vec<_>>();
   edges.sort_unstable();edges.dedup();unique_edges=edges.len();
   let (ld,rd,cost)=minimum_prefix_cover(&left,&right,&edges)?;weighted_cut_cost=cost;
   for(i,&(s,d,r,t))in queries.iter().enumerate(){
    if d==t{constants.push((i,i128::from(s==r)));continue}
    let age=t-d;
    if ld[lm[&(s,d)]]>=age{fw.entry((s,d)).or_default().push((i,r,t))}
    else if rd[rm[&(r,t)]]>=age{bw.entry((r,t)).or_default().push((i,s,d))}
    else{unreachable!("prefix cover")}
   }
  }else{
   for(i,&(s,d,r,t))in queries.iter().enumerate(){
    if d==t{constants.push((i,i128::from(s==r)));continue}
    if strategy==Strategy::Forward{fw.entry((s,d)).or_default().push((i,r,t))}
    else{bw.entry((r,t)).or_default().push((i,s,d))}
   }
  }
  if fw.len()>GROUP_MAX||bw.len()>GROUP_MAX{return Err(Error::SizeLimit)}
  let mut stats=Stats{forward_groups:fw.len(),adjoint_groups:bw.len(),direct_pairs:constants.len(),cover_matching,unique_edges,weighted_cut_cost,..Stats::default()};
  let mut forward=Vec::new();let mut adjoint=Vec::new();
  for(endpoint,mut requests)in fw{
   requests.sort_unstable_by_key(|r|r.2);let start=endpoint.1;let end=requests.last().unwrap().2;
   stats.transitions+=end-start;for step in &a.steps[start..end]{stats.work_upper=stats.work_upper.checked_add(step.count+3*a.n).ok_or(Error::SizeLimit)?;if stats.work_upper>WORK_MAX{return Err(Error::SizeLimit)}}
   forward.push(Group{endpoint,requests});
  }
  for(endpoint,mut requests)in bw{
   requests.sort_unstable_by_key(|r|std::cmp::Reverse(r.2));let start=requests.last().unwrap().2;let end=endpoint.1;
   stats.transitions+=end-start;for step in &a.steps[start..end]{stats.work_upper=stats.work_upper.checked_add(step.count+3*a.n).ok_or(Error::SizeLimit)?;if stats.work_upper>WORK_MAX{return Err(Error::SizeLimit)}}
   adjoint.push(Group{endpoint,requests});
  }
  if stats.work_upper>WORK_MAX{return Err(Error::SizeLimit)}
  if strategy==Strategy::WeightedPrefix{assert_eq!(stats.work_upper as u64,weighted_cut_cost);}
  Ok(Self{origin:a.clone(),length:queries.len(),forward,adjoint,constants,stats})
 }
 pub fn stats(&self)->Stats{self.stats}
 pub fn execute(&self,a:&Arc<Schedule>)->Result<Vec<i128>>{
  if !Arc::ptr_eq(&self.origin,a){return Err(Error::WrongOrigin)}
  let mut out=vec![0;self.length];
  for &(i,v)in &self.constants{out[i]=v;}
  for g in &self.forward{run_group(a,g,false,&mut out)?}
  for g in &self.adjoint{run_group(a,g,true,&mut out)?}
  Ok(out)
 }
}
fn run_group(a:&Schedule,g:&Group,reverse:bool,out:&mut[i128])->Result<()>{
 // For reverse, a_q=W_q^T a_(q+1)-16 a_(q+2), terminal a_t=e_r, a_(t+1)=0.
 // This is the first component of the lifted integer transpose, not reciprocity.
 let n=a.n;let mut old=vec![0i128;n];let mut cur=vec![0i128;n];let mut next=vec![0i128;n];cur[g.endpoint.0]=1;
 let mut active=vec![g.endpoint.0];let mut prev_active=Vec::new();let mut touched=Vec::new();let mut marked=vec![false;n];
 let mut time=g.endpoint.1;let end=g.requests.last().unwrap().2;let mut at=0;
 loop{
  while at<g.requests.len()&&g.requests[at].2==time{let(i,v,_)=g.requests[at];out[i]=cur[v];at+=1;}
  if time==end{break}
  let q=if reverse{time-1}else{time};
  let adj=if reverse{&a.steps[q].incoming}else{&a.steps[q].outgoing};
  for &c in &active{for &(r,w)in &adj[c]{
   if !marked[r]{marked[r]=true;touched.push(r)}
   next[r]=next[r].checked_add(cur[c].checked_mul(w as i128).ok_or(Error::Overflow)?).ok_or(Error::Overflow)?;
  }}
  for &r in &prev_active{
   if !marked[r]{marked[r]=true;touched.push(r)}
   next[r]=next[r].checked_sub(old[r].checked_mul(16).ok_or(Error::Overflow)?).ok_or(Error::Overflow)?;
  }
  for &r in &prev_active{old[r]=0;}
  std::mem::swap(&mut old,&mut cur);std::mem::swap(&mut cur,&mut next);
  std::mem::swap(&mut prev_active,&mut active);active.clear();
  for r in touched.drain(..){marked[r]=false;if cur[r]!=0{active.push(r)}}
  time=if reverse{time-1}else{time+1};
 }
 Ok(())
}

// Prefix-stage mincut, positive per-stage costs. Stages use 1-based ages.
// Capacity sums checked; INF=1+sum of all finite stage capacities.
const FLOW_STAGE_MAX:usize=32_768;
const FLOW_ARC_MAX:usize=200_000;
const FLOW_SCAN_MAX:usize=64_000_000;
#[derive(Clone,Copy,Debug)]
struct ArcEdge{to:usize,rev:usize,cap:u64}
fn arc(g:&mut[Vec<ArcEdge>],u:usize,v:usize,cap:u64){
 let a=g[u].len();let b=g[v].len();g[u].push(ArcEdge{to:v,rev:b,cap});g[v].push(ArcEdge{to:u,rev:a,cap:0});
}
// Iterative Dinic level graph and blocking flow: bounded arc/path
// inspections, no recursion or unbounded stack. Reject on work cap.
fn mincut(g:&mut[Vec<ArcEdge>],s:usize,t:usize)->Result<(u64,Vec<bool>)>{
 let mut flow=0u64;let mut scans=0usize;
 loop{
  let mut level=vec![-1i32;g.len()];let mut q=VecDeque::new();
  level[s]=0;q.push_back(s);
  while let Some(u)=q.pop_front(){for e in &g[u]{
   scans+=1;if scans>FLOW_SCAN_MAX{return Err(Error::SizeLimit)}
   if e.cap==0||level[e.to]>=0{continue}
   level[e.to]=level[u]+1;q.push_back(e.to);
  }}
  if level[t]<0{return Ok((flow,level.iter().map(|&x|x>=0).collect()))}
  let mut next=vec![0usize;g.len()];let mut path=Vec::<(usize,usize)>::new();
  'blocking:loop{
   let mut u=s;path.clear();
   while u!=t{
    while next[u]<g[u].len(){
     scans+=1;if scans>FLOW_SCAN_MAX{return Err(Error::SizeLimit)}
     let e=g[u][next[u]];
     if e.cap>0&&level[e.to]==level[u]+1{break}
     next[u]+=1;
    }
    if next[u]==g[u].len(){
     level[u]=-1; // dead end in this level graph
     if let Some((p,i))=path.pop(){next[p]=i+1;u=p;}
     else{break 'blocking}
    }else{
     let i=next[u];path.push((u,i));u=g[u][i].to;
    }
   }
   let mut amount=u64::MAX;
   for &(u,i)in &path{
    scans+=1;if scans>FLOW_SCAN_MAX{return Err(Error::SizeLimit)}
    amount=amount.min(g[u][i].cap);
   }
   for &(u,i)in &path{
    scans+=1;if scans>FLOW_SCAN_MAX{return Err(Error::SizeLimit)}
    let e=g[u][i];g[u][i].cap-=amount;g[e.to][e.rev].cap=g[e.to][e.rev].cap.checked_add(amount).ok_or(Error::SizeLimit)?;
   }
   flow=flow.checked_add(amount).ok_or(Error::SizeLimit)?;
  }
 }
}
pub type PrefixRequirement=(usize,usize,usize,usize); // left group, left age, right group, right age
pub fn minimum_prefix_cover(left:&[Vec<u64>],right:&[Vec<u64>],requirements:&[PrefixRequirement])->Result<(Vec<usize>,Vec<usize>,u64)>{
 if left.len()>GROUP_MAX||right.len()>GROUP_MAX||requirements.len()>QUERY_MAX{return Err(Error::SizeLimit)}
 let mut stages=0usize;let mut sum=0u64;
 for costs in left.iter().chain(right){
  if costs.len()>HMAX||costs.iter().any(|&c|c==0){return Err(Error::BadQuery)}
  stages=stages.checked_add(costs.len()).ok_or(Error::SizeLimit)?;
  for &c in costs{sum=sum.checked_add(c).ok_or(Error::SizeLimit)?;}
 }
 if stages>FLOW_STAGE_MAX||2*stages+requirements.len()>FLOW_ARC_MAX{return Err(Error::SizeLimit)}
 let inf=sum.checked_add(1).ok_or(Error::SizeLimit)?;
 let mut g=vec![Vec::new();stages+2];let s=0;let t=1;let mut next=2;
 let mut lo=Vec::new();let mut ro=Vec::new();
 for costs in left{
  lo.push(next);
  for (i,&c)in costs.iter().enumerate(){let v=next+i;arc(&mut g,s,v,c);if i>0{arc(&mut g,v-1,v,inf)}}
  next+=costs.len();
 }
 for costs in right{
  ro.push(next);
  for (i,&c)in costs.iter().enumerate(){let v=next+i;arc(&mut g,v,t,c);if i>0{arc(&mut g,v,v-1,inf)}}
  next+=costs.len();
 }
 for &(l,la,r,ra)in requirements{
  if l>=left.len()||r>=right.len()||la==0||ra==0||la>left[l].len()||ra>right[r].len(){return Err(Error::BadQuery)}
  arc(&mut g,lo[l]+la-1,ro[r]+ra-1,inf);
 }
 let(cost,reachable)=mincut(&mut g,s,t)?;
 let ld=left.iter().zip(&lo).map(|(c,&v)|reachable[v..v+c.len()].iter().take_while(|&&z|!z).count()).collect::<Vec<_>>();
 let rd=right.iter().zip(&ro).map(|(c,&v)|reachable[v..v+c.len()].iter().take_while(|&&z|z).count()).collect::<Vec<_>>();
 debug_assert!(requirements.iter().all(|&(l,la,r,ra)|ld[l]>=la||rd[r]>=ra));
 debug_assert_eq!(cost,left.iter().zip(&ld).map(|(c,&d)|c[..d].iter().sum::<u64>()).sum::<u64>()+right.iter().zip(&rd).map(|(c,&d)|c[..d].iter().sum::<u64>()).sum::<u64>());
 Ok((ld,rd,cost))
}
