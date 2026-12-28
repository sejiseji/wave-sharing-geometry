// Exact dyadic research fixture; no float arithmetic in certificates or decisions.
pub const K:u32=5;
pub const D:i128=1<<K;
pub const G:u32=8;
pub const MAX_N:usize=256;
pub const MAX_H:usize=16;
pub const MAX_EVENTS:usize=64;
pub const MAX_GAIN:i128=32768;
pub const MAX_BUDGET:i128=1<<24;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Error{Invalid,Overflow,NonCirculant,MissingSource,MissingReceiver,MissingCertificate}
type Res<T>=Result<T,Error>;
fn add(a:i128,b:i128)->Res<i128>{a.checked_add(b).ok_or(Error::Overflow)}
fn sub(a:i128,b:i128)->Res<i128>{a.checked_sub(b).ok_or(Error::Overflow)}
fn mul(a:i128,b:i128)->Res<i128>{a.checked_mul(b).ok_or(Error::Overflow)}
fn abs(a:i128)->Res<i128>{a.checked_abs().ok_or(Error::Overflow)}
pub fn denom(t:usize)->Res<i128>{if t>MAX_H{return Err(Error::Invalid)}Ok(1i128<<(K*t as u32))}
fn zeros(n:usize)->Vec<i128>{vec![0;n]}
#[derive(Clone,Debug)]
pub struct Q{n:usize,rows:Vec<Vec<(usize,i128)>>}
impl Q{
 // Q = integer symmetric matrix / D. Absolute row norm <=2D certifies spectrum [-2,2].
 pub fn from_dense(a:&[Vec<i128>])->Res<Self>{
  let n=a.len();if n==0||n>MAX_N||a.iter().any(|r|r.len()!=n){return Err(Error::Invalid)}
  let mut rows=Vec::with_capacity(n);
  for (i,r) in a.iter().enumerate(){let mut norm=0;let mut row=vec![];
   for (j,&v) in r.iter().enumerate(){
    if v!=a[j][i]{return Err(Error::Invalid)} norm=add(norm,abs(v)?)?;if v!=0{row.push((j,v));}
   }
   if norm>2*D{return Err(Error::Invalid)}rows.push(row);
  }Ok(Self{n,rows})
 }
 pub fn ring(n:usize,weight:i128,defects:&[(usize,usize,i128)],diagonal:&[(usize,i128)])->Res<Self>{
  if n<3||n>MAX_N||weight<=0{return Err(Error::Invalid)}
  let mut a=vec![vec![0;n];n];for i in 0..n{a[i][i]=2*D;}
  let mut edge=|i:usize,j:usize,w:i128|->Res<()>{
   if i>=n||j>=n||i==j||w<=0{return Err(Error::Invalid)}
   a[i][j]=add(a[i][j],w)?;a[j][i]=add(a[j][i],w)?;a[i][i]=sub(a[i][i],w)?;a[j][j]=sub(a[j][j],w)?;Ok(())
  };
  for i in 0..n{edge(i,(i+1)%n,weight)?}for &(i,j,w) in defects{edge(i,j,w)?}
  for &(i,w) in diagonal{if i>=n{return Err(Error::Invalid)}a[i][i]=add(a[i][i],w)?;}
  Self::from_dense(&a)
 }
 fn dense(&self)->Vec<Vec<i128>>{let mut a=vec![vec![0;self.n];self.n];for(i,r)in self.rows.iter().enumerate(){for &(j,v)in r{a[i][j]=v;}}a}
 pub fn n(&self)->usize{self.n}
 fn apply(&self,v:&[i128])->Res<Vec<i128>>{
  if v.len()!=self.n{return Err(Error::Invalid)}
  self.rows.iter().map(|r|r.iter().try_fold(0,|sum,&(j,x)|add(sum,mul(x,v[j])?))).collect()
 }
 fn apply_difference(&self,b:&Q,v:&[i128])->Res<Vec<i128>>{
  if self.n!=b.n{return Err(Error::Invalid)}
  self.apply(v)?.into_iter().zip(b.apply(v)?).map(|(x,y)|sub(x,y)).collect()
 }
 fn circulant(&self)->bool{let a=self.dense();(0..self.n).all(|i|(0..self.n).all(|j|a[i][j]==a[0][(j+self.n-i)%self.n]))}
}
fn polynomial(q:&Q,v:&[i128],h:usize)->Res<Vec<Vec<i128>>>{
 if h==0||h>MAX_H||v.len()!=q.n{return Err(Error::Invalid)}
 let mut result=vec![v.to_vec()];
 for t in 1..h{let mut next=q.apply(&result[t-1])?;
   if t>=2{for(i,x)in next.iter_mut().enumerate(){*x=sub(*x,mul(D*D,result[t-2][i])?)?;}}result.push(next);}
 Ok(result)
}
pub fn unit(q:&Q,s:usize,h:usize)->Res<Vec<Vec<i128>>>{
 if s>=q.n{return Err(Error::Invalid)}let mut v=zeros(q.n);v[s]=1;polynomial(q,&v,h)
}
#[derive(Clone,Copy,Debug)]
pub struct Event{pub source:usize,pub delay:usize,pub gain:i128}
fn validate(q:&Q,h:usize,events:&[Event],receivers:&[usize])->Res<()>{
 if h==0||h>MAX_H||events.len()>MAX_EVENTS||receivers.is_empty()||receivers.len()>q.n||
 events.iter().any(|e|e.source>=q.n||e.delay>=h||e.gain< -MAX_GAIN||e.gain>MAX_GAIN)||
 receivers.iter().any(|&r|r>=q.n){return Err(Error::Invalid)}Ok(())
}
/// x_t numerator in denominator D^t * 2^G; persistently solve true forced model.
pub fn direct(q:&Q,h:usize,events:&[Event],receivers:&[usize])->Res<Vec<i128>>{
 validate(q,h,events,receivers)?;
 let mut prev=zeros(q.n);let mut cur=zeros(q.n);let mut out=Vec::with_capacity(h*receivers.len());
 for t in 0..h{
  let mut next=if t==0{zeros(q.n)}else{q.apply(&cur)?};
  if t>=2{for(i,x)in next.iter_mut().enumerate(){*x=sub(*x,mul(D*D,prev[i])?)?;}}
  let scale=denom(t)?;
  for e in events.iter().filter(|e|e.delay==t){next[e.source]=add(next[e.source],mul(e.gain,scale)?)?;}
  for &r in receivers{out.push(next[r]);}prev=cur;cur=next;
 }Ok(out)
}
#[derive(Clone,Copy,Debug)]
pub enum Strategy{Global,Residual,Min,Bidirectional}
#[derive(Debug)]
pub struct Answer{pub values:Vec<i128>,pub bounds:Vec<i128>,pub fallback_ticks:usize,pub fallback_values:usize}
#[derive(Debug)]
pub struct Plan<'a>{a:&'a Q,b:&'a Q,h:usize,sources:Vec<usize>,cert_points:Vec<usize>,kernel:std::sync::Arc<Vec<Vec<i128>>>,global:Vec<i128>,residual:Vec<Vec<i128>>,diff_nonzero:usize}
/// Immutable reusable surrogate unit response, valid only for the same B instance and H.
#[derive(Debug)]
pub struct WarmKernel<'a>{b:&'a Q,h:usize,kernel:std::sync::Arc<Vec<Vec<i128>>>}
impl<'a> WarmKernel<'a>{
 pub fn prepare(b:&'a Q,h:usize)->Res<Self>{
  if h==0||h>MAX_H{return Err(Error::Invalid)}
  if !b.circulant(){return Err(Error::NonCirculant)}
  Ok(Self{b,h,kernel:std::sync::Arc::new(unit(b,0,h)?)})
 }
 pub fn logical_bytes(&self)->usize{self.b.n*self.h*16}
}
impl<'a> Plan<'a>{
 pub fn prepare(a:&'a Q,b:&'a Q,sources:&[usize],h:usize)->Res<Self>{
  Self::prepare_bidir(a,b,sources,&[],h)
 }
 pub fn prepare_global(a:&'a Q,b:&'a Q,sources:&[usize],h:usize)->Res<Self>{
  Self::prepare_impl(a,b,sources,&[],h,false,None)
 }
 pub fn prepare_bidir(a:&'a Q,b:&'a Q,sources:&[usize],receivers:&[usize],h:usize)->Res<Self>{
  Self::prepare_impl(a,b,sources,receivers,h,true,None)
 }
 fn prepare_impl(a:&'a Q,b:&'a Q,sources:&[usize],receivers:&[usize],h:usize,with_residual:bool,warm:Option<&WarmKernel<'a>>)->Res<Self>{
  if a.n!=b.n||h==0||h>MAX_H||sources.is_empty()||sources.len()>a.n||sources.iter().any(|&s|s>=a.n){return Err(Error::Invalid)}
  if let Some(w)=warm{if !std::ptr::eq(w.b,b)||w.h!=h{return Err(Error::Invalid)}}else if !b.circulant(){return Err(Error::NonCirculant)}
  let mut uniq=sources.to_vec();uniq.sort_unstable();uniq.dedup();if uniq.len()!=sources.len()||receivers.len()>a.n||receivers.iter().any(|&r|r>=a.n){return Err(Error::Invalid)}
  let mut cert_points=uniq.clone();cert_points.extend_from_slice(receivers);cert_points.sort_unstable();cert_points.dedup();
  let aa=a.dense();let bb=b.dense();let mut differ=vec![];let mut delta=0;
  for i in 0..a.n{let mut row=vec![];let mut norm=0;
   for j in 0..a.n{let e=sub(aa[i][j],bb[i][j])?;if e!=0{row.push((j,e));norm=add(norm,abs(e)?)?;}}
   delta=delta.max(norm);if !row.is_empty(){differ.push(row);}
  }
  let diff_nonzero=differ.iter().map(|r|r.len()).sum();
  let kernel=if let Some(w)=warm{w.kernel.clone()}else{std::sync::Arc::new(unit(b,0,h)?)};let mut global=vec![0;h];
  for t in 1..h{let t128=t as i128;global[t]=mul(mul(delta,t128*(t128+1)*(t128+2)/6)?,denom(t-1)?)?;}
  let mut residual=vec![];
  for &s in cert_points.iter().filter(|_|with_residual){
   // Residual numerator denominator D^(j+1), shifted B reference, only nonzero E rows.
   let mut l1=vec![0;h-1];
   for j in 0..h-1{for row in &differ{
    let v=row.iter().try_fold(0,|z,&(i,c)|add(z,mul(c,kernel[j][(i+b.n-s)%b.n])?))?;
    l1[j]=add(l1[j],abs(v)?)?;
   }}
   let mut bound=vec![0;h];
   for t in 1..h{for j in 0..t{
    let term=mul(mul((t-j)as i128,l1[j])?,denom(t-j-1)?)?;
    bound[t]=add(bound[t],term)?;
   }}residual.push(bound);
  }
  Ok(Self{a,b,h,sources:uniq,cert_points,kernel,global,residual,diff_nonzero})
 }
 fn src(&self,s:usize)->Res<usize>{self.sources.binary_search(&s).map_err(|_|Error::MissingSource)}
 pub fn bound(&self,s:usize,t:usize,strategy:Strategy)->Res<i128>{
  if t>=self.h{return Err(Error::Invalid)}let i=self.cert_points.binary_search(&s).map_err(|_|Error::MissingSource)?;let g=self.global[t];
  if matches!(strategy,Strategy::Global){return Ok(g)}
  let r=self.residual.get(i).ok_or(Error::MissingCertificate)?[t];
  Ok(match strategy{Strategy::Global=>g,Strategy::Residual=>r,Strategy::Min|Strategy::Bidirectional=>g.min(r)})
 }
 pub fn pair_bound(&self,s:usize,r:usize,t:usize,strategy:Strategy)->Res<i128>{
  self.src(s)?; if r>=self.a.n{return Err(Error::Invalid)}
  let v=self.bound(s,t,strategy)?;
  if matches!(strategy,Strategy::Bidirectional){
   if self.cert_points.binary_search(&r).is_err(){return Err(Error::MissingReceiver)}
   Ok(v.min(self.bound(r,t,Strategy::Min)?))
  }else{Ok(v)}
 }
 pub fn surrogate(&self,s:usize,r:usize,t:usize)->Res<i128>{
  self.src(s)?;if r>=self.b.n||t>=self.h{return Err(Error::Invalid)}Ok(self.kernel[t][(r+self.b.n-s)%self.b.n])
 }
 pub fn logical_bytes(&self)->usize{(self.kernel.len()*self.b.n+self.global.len()+self.residual.len()*self.h)*16+(self.sources.len()+self.cert_points.len())*std::mem::size_of::<usize>()}
 pub fn diff_nonzero(&self)->usize{self.diff_nonzero}
 pub fn query(&self,events:&[Event],receivers:&[usize],budget:i128,strategy:Strategy)->Res<Answer>{
  validate(self.a,self.h,events,receivers)?;
  if !(0..=MAX_BUDGET).contains(&budget){return Err(Error::Invalid)}
  if !matches!(strategy,Strategy::Global)&&self.residual.is_empty(){return Err(Error::MissingCertificate)}
  for e in events{self.src(e.source)?;}
  let mut values=Vec::with_capacity(self.h*receivers.len());let mut bounds=Vec::with_capacity(self.h*receivers.len());let mut fallback=vec![false;self.h*receivers.len()];
  if matches!(strategy,Strategy::Bidirectional)&&receivers.iter().any(|r|self.cert_points.binary_search(r).is_err()){return Err(Error::MissingReceiver)}
  for t in 0..self.h{
   let common=if matches!(strategy,Strategy::Bidirectional){None}else{
    let mut bound=0;for e in events.iter().filter(|e|e.delay<=t){
     bound=add(bound,mul(mul(abs(e.gain)?,self.bound(e.source,t-e.delay,strategy)?)?,denom(e.delay)?)?)?;
    }Some(bound)
   };
   for (ri,&r) in receivers.iter().enumerate(){
    let bound=match common{Some(b)=>b,None=>{
     let mut b=0;for e in events.iter().filter(|e|e.delay<=t){
      b=add(b,mul(mul(abs(e.gain)?,self.pair_bound(e.source,r,t-e.delay,strategy)?)?,denom(e.delay)?)?)?;
     }b
    }};
    bounds.push(bound);let i=t*receivers.len()+ri;fallback[i]=bound>mul(budget,denom(t)?)?;
    if fallback[i]{values.push(0);continue}
    let mut v=0;for e in events.iter().filter(|e|e.delay<=t){
     v=add(v,mul(mul(e.gain,self.surrogate(e.source,r,t-e.delay)?)?,denom(e.delay)?)?)?;
    }values.push(v);
   }
  }
  let fallback_values=fallback.iter().filter(|x|**x).count();
  let fallback_ticks=fallback.chunks_exact(receivers.len()).filter(|row|row.iter().any(|x|*x)).count();
  if fallback_values>0{
   let last=fallback.iter().rposition(|x|*x).unwrap()/receivers.len();
   let relevant=events.iter().filter(|e|e.delay<=last).copied().collect::<Vec<_>>();
   let truth=direct(self.a,last+1,&relevant,receivers)?;
   for(i,&f)in fallback.iter().enumerate(){if f{values[i]=truth[i];}}
  }
  Ok(Answer{values,bounds,fallback_ticks,fallback_values})
 }
}
/// Exact noncommutative Duhamel identity using independent recurrence applications.
pub fn check_identity(a:&Q,b:&Q,s:usize,h:usize)->Res<usize>{
 if a.n!=b.n{return Err(Error::Invalid)}let aa=unit(a,s,h)?;let bb=unit(b,s,h)?;
 for t in 0..h{
  let mut sum=zeros(a.n);for j in 0..t{
   let v=a.apply_difference(b,&bb[j])?;let terms=polynomial(a,&v,t-j)?;
   for(i,&x)in terms[t-1-j].iter().enumerate(){sum[i]=add(sum[i],x)?;}
  }
  for i in 0..a.n{if sub(aa[t][i],bb[t][i])?!=sum[i]{return Err(Error::Invalid)}}
 }Ok(h*a.n)
}

pub mod difference;
