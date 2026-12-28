// Fixed model difference support/causal-cone certificates. Exact dyadic arithmetic.
use super::*;
use std::collections::{VecDeque,BTreeMap};
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
pub enum Distance{Finite(u16),Infinite}
impl Distance{
 fn plus(self,b:Self)->Res<Self>{match(self,b){
  (Self::Finite(x),Self::Finite(y))=>Ok(Self::Finite(x.checked_add(y).ok_or(Error::Overflow)?)),
  _=>Ok(Self::Infinite)}}
 pub fn before(self,t:usize)->bool{match self{Self::Finite(k)=>t<k as usize,Self::Infinite=>true}}
 pub fn finite(self)->Option<u16>{if let Self::Finite(d)=self{Some(d)}else{None}}
}
fn bfs(q:&Q,s:usize)->Res<Vec<Distance>>{
 if s>=q.n{return Err(Error::Invalid)}
 let mut d=vec![Distance::Infinite;q.n];d[s]=Distance::Finite(0);let mut todo=VecDeque::from([s]);
 while let Some(i)=todo.pop_front(){let next=d[i].plus(Distance::Finite(1))?;
  for &(j,w) in &q.rows[i]{ // Q support, not weight threshold: every nonzero off-diagonal edge.
   if i!=j&&w!=0&&d[j]==Distance::Infinite{d[j]=next;todo.push_back(j);}
  }
 }Ok(d)
}
fn checked_points(q:&Q,pts:&[usize])->Res<Vec<usize>>{
 if pts.is_empty()||pts.len()>q.n||pts.iter().any(|&x|x>=q.n){return Err(Error::Invalid)}
 let mut p=pts.to_vec();p.sort_unstable();p.dedup();if p.len()!=pts.len(){return Err(Error::Invalid)}Ok(pts.to_vec())
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Mode{Cutoff,CutoffBrr,Cone}
#[derive(Debug)]
pub struct DAnswer{pub values:Vec<i128>,pub raw_bounds:Vec<Option<i128>>,pub cutoff_values:usize,pub support_zero_values:usize,pub fallback_values:usize,pub fallback_ticks:usize}
#[derive(Debug)]
pub struct DPlan<'a>{
 a:&'a Q,h:usize,s:Vec<usize>,r:Vec<usize>,kernel:std::sync::Arc<Vec<Vec<i128>>>,mode:Mode,
 actual_support:Vec<Distance>,cutoff:Vec<Distance>,bounds:Vec<i128>,diff_nnz:usize,
}
// Sorted sparse-row merge: preserve every exact nonzero E, including diagonal/cancellations.
fn rows_diff(a:&Q,b:&Q)->Res<Vec<(usize,Vec<(usize,i128)>)>>{
 let mut e=vec![];
 for x in 0..a.n{
  let aa=&a.rows[x];let bb=&b.rows[x];let(mut i,mut j)=(0,0);let mut row=vec![];
  while i<aa.len()||j<bb.len(){
   let (col,v)=match(aa.get(i),bb.get(j)){
    (Some(&(u,f)),Some(&(v,g))) if u==v=>{i+=1;j+=1;(u,sub(f,g)?)},
    (Some(&(u,f)),Some(&(v,_))) if u<v=>{i+=1;(u,f)},
    (Some(_),Some(&(v,g)))=>{j+=1;(v,sub(0,g)?)},
    (Some(&(u,f)),None)=>{i+=1;(u,f)},
    (None,Some(&(v,g)))=>{j+=1;(v,sub(0,g)?)},
    (None,None)=>unreachable!(),
   };
   if v!=0{row.push((col,v));}
  }if !row.is_empty(){e.push((x,row));}
 }Ok(e)
}
impl<'a>DPlan<'a>{
 pub fn prepare(a:&'a Q,b:&'a Q,sources:&[usize],receivers:&[usize],h:usize,mode:Mode)->Res<Self>{
  Self::prepare_impl(a,b,sources,receivers,h,mode,None)
 }
 pub fn prepare_warm(a:&'a Q,b:&'a Q,sources:&[usize],receivers:&[usize],h:usize,mode:Mode,warm:&WarmKernel<'a>)->Res<Self>{
  Self::prepare_impl(a,b,sources,receivers,h,mode,Some(warm))
 }
 fn prepare_impl(a:&'a Q,b:&'a Q,sources:&[usize],receivers:&[usize],h:usize,mode:Mode,warm:Option<&WarmKernel<'a>>)->Res<Self>{
  if a.n!=b.n||h==0||h>MAX_H{return Err(Error::Invalid)}
  let s=checked_points(a,sources)?;let r=checked_points(a,receivers)?;
  // At most n²H checked samples; explicit test cap for dense pair tables.
  if s.len().checked_mul(r.len()).and_then(|n|n.checked_mul(h)).ok_or(Error::Overflow)?>1_048_576{return Err(Error::Invalid)}
  let e=rows_diff(a,b)?;let diff_nnz:usize=e.iter().map(|x|x.1.len()).sum();
  let mut ends=s.clone();ends.extend_from_slice(&r);ends.sort_unstable();ends.dedup();
  let pairs=s.len()*r.len();
  let work=pairs.checked_mul(diff_nnz.max(1)).and_then(|x|x.checked_add(ends.len()*h*diff_nnz.max(1))).ok_or(Error::Overflow)?;
  let cone_work=pairs.checked_mul(h*h).and_then(|x|x.checked_mul(e.len().max(1))).and_then(|x|x.checked_mul(2)).ok_or(Error::Overflow)?;
  if work>64_000_000 || (mode==Mode::Cone&&cone_work>64_000_000){return Err(Error::Invalid)}
  let kernel=match warm{
   Some(w)=>{if !std::ptr::eq(w.b,b)||w.h!=h{return Err(Error::Invalid)}w.kernel.clone()},
   None=>WarmKernel::prepare(b,h)?.kernel,
  };
  // Sparse graph BFS for actual support and surrogate support. Typed infinities preserved.
  let da=ends.iter().map(|&x|Ok((x,bfs(a,x)?))).collect::<Res<BTreeMap<_,_>>>()?;
  let db=ends.iter().map(|&x|Ok((x,bfs(b,x)?))).collect::<Res<BTreeMap<_,_>>>()?;
  let mut actual_support=vec![];let mut cutoff=vec![];let mut bounds=vec![];
  // Cone needs residual vectors (changed row components) for declared endpoints.
  let mut residual=BTreeMap::<usize,Vec<Vec<(usize,i128)>>>::new();
  let mut residual_bound=BTreeMap::<usize,Vec<i128>>::new();
  let mut global=vec![0;h];
  if mode!=Mode::Cutoff{
   let delta=e.iter().map(|(_,row)|row.iter().try_fold(0i128,|sum,&(_,v)|add(sum,abs(v)?))).collect::<Res<Vec<_>>>()?.into_iter().max().unwrap_or(0);
   for t in 1..h{let n=t as i128;global[t]=mul(mul(delta,n*(n+1)*(n+2)/6)?,denom(t-1)?)?;}

   for &point in &ends {
    let mut all=vec![];let mut l1=vec![0;h-1];
    for j in 0..h-1{
     let mut terms=vec![];
     for (x,row) in &e{
      let v=row.iter().try_fold(0,|z,&(y,c)|add(z,mul(c,kernel[j][(y+b.n-point)%b.n])?))?;
      if v!=0{let v=abs(v)?;l1[j]=add(l1[j],v)?;if mode==Mode::Cone{terms.push((*x,v));}}
     }all.push(terms);
    }
    let mut bs=vec![0;h];for t in 1..h{for j in 0..t{bs[t]=add(bs[t],mul(mul((t-j)as i128,l1[j])?,denom(t-j-1)?)?)?;}}
    residual_bound.insert(point,bs);
    if mode==Mode::Cone{residual.insert(point,all);}
   }
  }
  let cone=|s:usize,r:usize,t:usize|->Res<i128>{
   let mut ans=0;for j in 0..t{
    let mut l1=0;for &(x,v) in &residual[&s][j]{
     if !da[&r][x].before(t-1-j){l1=add(l1,v)?;}
    }
    ans=add(ans,mul(mul((t-j)as i128,l1)?,denom(t-j-1)?)?)?;
   }Ok(ans)
  };
  for &src in &s{for &rx in &r{
   actual_support.push(da[&src][rx]);
   let mut d=Distance::Infinite;
   // d_B(s,y)+1+d_A(x,r) for ALL E[x,y] !=0, including x=y.
   for (x,row) in &e{for &(y,_) in row{d=d.min(db[&src][y].plus(Distance::Finite(1))?.plus(da[&rx][*x])?);}}
   cutoff.push(d);
   if mode!=Mode::Cutoff{
    for t in 0..h{
     let mut v=if d.before(t){0}else{global[t].min(residual_bound[&src][t]).min(residual_bound[&rx][t])};
     if mode==Mode::Cone&&v!=0{v=v.min(cone(src,rx,t)?).min(cone(rx,src,t)?);}
     bounds.push(v);
    }
   }
  }}
  Ok(Self{a,h,s,r,kernel,mode,actual_support,cutoff,bounds,diff_nnz})
 }
 fn pair(&self,s:usize,r:usize)->Res<usize>{
  let i=self.s.iter().position(|&x|x==s).ok_or(Error::MissingSource)?;
  let j=self.r.iter().position(|&x|x==r).ok_or(Error::MissingReceiver)?;
  Ok(i*self.r.len()+j)
 }
 pub fn cutoff(&self,s:usize,r:usize)->Res<Distance>{Ok(self.cutoff[self.pair(s,r)?])}
 pub fn support(&self,s:usize,r:usize)->Res<Distance>{Ok(self.actual_support[self.pair(s,r)?])}
 /// None means no finite certified cutoff bound at this age (not zero, not infinity-as-integer).
 pub fn bound(&self,s:usize,r:usize,t:usize)->Res<Option<i128>>{
  if t>=self.h{return Err(Error::Invalid)}
  let p=self.pair(s,r)?;
  if self.cutoff[p].before(t){Ok(Some(0))}
  else if self.mode==Mode::Cutoff{Ok(None)}else{Ok(Some(self.bounds[p*self.h+t]))}
 }
 pub fn diff_nnz(&self)->usize{self.diff_nnz}
 pub fn logical_bytes(&self)->usize{
  self.h*self.a.n*16+(self.s.len()+self.r.len())*std::mem::size_of::<usize>()
   +(self.actual_support.len()+self.cutoff.len())*std::mem::size_of::<Distance>()+self.bounds.len()*16
 }
 pub fn query(&self,events:&[Event],budget:i128)->Res<DAnswer>{
  validate(self.a,self.h,events,&self.r)?;
  if !(0..=MAX_BUDGET).contains(&budget){return Err(Error::Invalid)}
  let indexed=events.iter().map(|e|Ok((e,self.s.iter().position(|&x|x==e.source).ok_or(Error::MissingSource)?))).collect::<Res<Vec<_>>>()?;
  let mut vals=vec![];let mut raw_bounds=vec![];let mut fallback=vec![];let mut cutoff_values=0;let mut support_zero_values=0;
  for t in 0..self.h{for (ri,&r) in self.r.iter().enumerate(){
   // Actual support zero may eliminate all contributions before approximation.
   let mut bound=Some(0i128);let mut has_support=false;let mut all_cutoff=true;
   for &(e,si) in indexed.iter().filter(|(e,_)|e.delay<=t&&e.gain!=0){
    let age=t-e.delay;let p=si*self.r.len()+ri;
    if self.actual_support[p].before(age){continue}
    has_support=true;
    let c=self.cutoff[p].before(age);if !c{all_cutoff=false;}
    let b=if c{Some(0)}else if self.mode==Mode::Cutoff{None}else{Some(self.bounds[p*self.h+age])};
    if let (Some(acc),Some(b))=(bound,b){
     bound=Some(add(acc,mul(mul(abs(e.gain)?,b)?,denom(e.delay)?)?)?);
    }else{bound=None;}
   }
   if !has_support{support_zero_values+=1;}else if all_cutoff{cutoff_values+=1;}
   let use_direct=match bound{Some(b)=>b>mul(budget,denom(t)?)?,None=>true};
   let mut total=0;
   if !use_direct&&has_support{
    for &(e,si) in indexed.iter().filter(|(e,_)|e.delay<=t&&e.gain!=0){
     let age=t-e.delay;let p=si*self.r.len()+ri;
     if self.actual_support[p].before(age){continue}
     total=add(total,mul(mul(e.gain,self.kernel[age][(r+self.a.n-e.source)%self.a.n])?,denom(e.delay)?)?)?;
    }
   }
   fallback.push(use_direct);raw_bounds.push(bound);vals.push(total);
  }}
  let fallback_values=fallback.iter().filter(|x|**x).count();
  let fallback_ticks=fallback.chunks_exact(self.r.len()).filter(|q|q.iter().any(|x|*x)).count();
  if fallback_values>0{
   let last=fallback.iter().rposition(|x|*x).unwrap()/self.r.len();
   let relevant=events.iter().filter(|e|e.delay<=last).copied().collect::<Vec<_>>();
   let truth=direct(self.a,last+1,&relevant,&self.r)?;
   for(i,&f)in fallback.iter().enumerate(){if f{vals[i]=truth[i];}}
  }
  Ok(DAnswer{values:vals,raw_bounds,cutoff_values,support_zero_values,fallback_values,fallback_ticks})
 }
}

/// Strong exact support-aware baseline: if all requested output terms unreachable, no solve.
/// Otherwise, one persistent direct solve to final reachable observation; no fake state skip.
pub struct SupportDirect<'a>{a:&'a Q,h:usize,s:Vec<usize>,r:Vec<usize>,dist:Vec<Distance>}
impl<'a>SupportDirect<'a>{
 pub fn prepare(a:&'a Q,sources:&[usize],receivers:&[usize],h:usize)->Res<Self>{
  if h==0||h>MAX_H{return Err(Error::Invalid)}let s=checked_points(a,sources)?;let r=checked_points(a,receivers)?;
  let mut dist=vec![];
  for &src in &s{let d=bfs(a,src)?;for &rx in &r{dist.push(d[rx]);}}
  Ok(Self{a,h,s,r,dist})
 }
 pub fn logical_bytes(&self)->usize{self.dist.len()*std::mem::size_of::<Distance>()+(self.s.len()+self.r.len())*std::mem::size_of::<usize>()}
 fn reachable(&self,ev:&[Event],t:usize,ri:usize)->Res<bool>{
  for e in ev.iter().filter(|e|e.delay<=t&&e.gain!=0){
   let si=self.s.iter().position(|&x|x==e.source).ok_or(Error::MissingSource)?;
   if !self.dist[si*self.r.len()+ri].before(t-e.delay){return Ok(true)}
  }Ok(false)
 }
 /// Fast zero-aware baseline for all times 0..H-1: if any term can reach any receiver
 /// by last tick, run full persistent direct; otherwise return exact zero without solving.
 pub fn query_values(&self,ev:&[Event])->Res<(Vec<i128>,bool)>{
  validate(self.a,self.h,ev,&self.r)?;
  for e in ev{if !self.s.contains(&e.source){return Err(Error::MissingSource)}}
  for ri in 0..self.r.len(){if self.reachable(ev,self.h-1,ri)?{return Ok((direct(self.a,self.h,ev,&self.r)?,true));}}
  Ok((vec![0;self.h*self.r.len()],false))
 }
 pub fn query(&self,ev:&[Event])->Res<(Vec<i128>,bool,usize)>{
  validate(self.a,self.h,ev,&self.r)?;
  for e in ev{if !self.s.contains(&e.source){return Err(Error::MissingSource)}}
  let mut last=None;let mut zero=0;
  for t in 0..self.h{for ri in 0..self.r.len(){
   if self.reachable(ev,t,ri)?{last=Some(t);}else{zero+=1;}
  }}
  let Some(last)=last else{return Ok((vec![0;self.h*self.r.len()],false,zero))};
  let rel=ev.iter().filter(|e|e.delay<=last).copied().collect::<Vec<_>>();
  let mut v=direct(self.a,last+1,&rel,&self.r)?;v.resize(self.h*self.r.len(),0);Ok((v,true,zero))
 }
}
#[derive(Clone,Copy)]struct CacheRow{start:usize,offset:usize}
/// Exact A unit-response cache. Support suffix + reciprocity + optional checked involution;
/// circulant A uses translation. Greedy endpoint cover for distinct canonical pairs.
pub struct ExactCache<'a>{
 a:&'a Q,h:usize,s:Vec<usize>,r:Vec<usize>,map:Vec<Option<usize>>,rows:Vec<CacheRow>,payload:Vec<i128>,solves:usize,
}
fn validate_perm(a:&Q,p:&[usize])->Res<()>{
 if p.len()!=a.n||p.iter().any(|&x|x>=a.n){return Err(Error::Invalid)}
 let mut seen=vec![false;a.n];for &x in p{if seen[x]{return Err(Error::Invalid)}seen[x]=true;}
 let dense=a.dense();
 for i in 0..a.n{for j in 0..a.n{if dense[i][j]!=dense[p[i]][p[j]]{return Err(Error::Invalid)}}}Ok(())
}
fn canon(a:&Q,circ:bool,p:Option<&[usize]>,s:usize,r:usize)->(usize,usize){
 let ordered=|a:usize,b:usize|(a.min(b),a.max(b));
 if circ{let d=(r+a.n-s)%a.n;return (0,d.min(a.n-d))}
 let mut q=ordered(s,r);if let Some(p)=p{q=q.min(ordered(p[s],p[r]));}q
}
impl<'a>ExactCache<'a>{
 pub fn prepare(a:&'a Q,sources:&[usize],receivers:&[usize],h:usize,perm:Option<&[usize]>)->Res<Self>{
  if h==0||h>MAX_H{return Err(Error::Invalid)}
  let s=checked_points(a,sources)?;let r=checked_points(a,receivers)?;
  if let Some(p)=perm{validate_perm(a,p)?;}
  let nnz:usize=a.rows.iter().map(|r|r.len()).sum();
  if a.n*h*nnz>64_000_000{return Err(Error::Invalid)}
  let circ=a.circulant();let mut map=vec![];let mut pairs=vec![];let mut rows=vec![];let mut seen=BTreeMap::new();let mut length=0;
  for &src in &s{let ds=bfs(a,src)?;for &rx in &r{
   let start=match ds[rx]{Distance::Finite(d) if (d as usize)<h=>d as usize,_=>{map.push(None);continue}};
   let pair=canon(a,circ,perm,src,rx);
   let idx=if let Some(&i)=seen.get(&pair){let row:&CacheRow=&rows[i];assert_eq!(row.start,start);i}else{
    let i=rows.len();rows.push(CacheRow{start,offset:length});pairs.push(pair);length+=h-start;seen.insert(pair,i);i
   };map.push(Some(idx));
  }}
  // Greedy endpoint cover in same exact response contract. No optimality claim.
  let mut remain=vec![true;pairs.len()];let mut payload=vec![0;length];let mut solves=0;
  while remain.iter().any(|x|*x){
   let mut score=vec![0usize;a.n];
   for (i,&(u,v)) in pairs.iter().enumerate(){if remain[i]{score[u]+=1;if u!=v{score[v]+=1;}}}
   let anchor=(0..a.n).max_by_key(|&i|score[i]).unwrap();let wave=unit(a,anchor,h)?;solves+=1;
   for(i,&(u,v))in pairs.iter().enumerate(){if remain[i]&&(u==anchor||v==anchor){
    let target=if u==anchor{v}else{u};let row=rows[i];
    for t in 0..row.start{if wave[t][target]!=0{return Err(Error::Invalid)}}
    for t in row.start..h{payload[row.offset+t-row.start]=wave[t][target];}remain[i]=false;
   }}
  }
  Ok(Self{a,h,s,r,map,rows,payload,solves})
 }
 pub fn solves(&self)->usize{self.solves}
 pub fn logical_bytes(&self)->usize{
  self.payload.len()*16+self.rows.len()*std::mem::size_of::<CacheRow>()+self.map.len()*std::mem::size_of::<Option<usize>>()+(self.s.len()+self.r.len())*std::mem::size_of::<usize>()
 }
 pub fn query(&self,ev:&[Event])->Res<Vec<i128>>{
  validate(self.a,self.h,ev,&self.r)?;let indexed=ev.iter().map(|e|Ok((e,self.s.iter().position(|&x|x==e.source).ok_or(Error::MissingSource)?))).collect::<Res<Vec<_>>>()?;
  let mut vals=Vec::with_capacity(self.h*self.r.len());
  for t in 0..self.h{for ri in 0..self.r.len(){let mut v=0;
   for &(e,si) in indexed.iter().filter(|(e,_)|e.delay<=t&&e.gain!=0){
    if let Some(idx)=self.map[si*self.r.len()+ri]{let row=self.rows[idx];let age=t-e.delay;
     if age>=row.start{v=add(v,mul(mul(e.gain,self.payload[row.offset+age-row.start])?,denom(e.delay)?)?)?;}
    }
   }vals.push(v);
  }}Ok(vals)
 }
}
