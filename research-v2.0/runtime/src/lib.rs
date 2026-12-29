//! Exact finite observable row-space quotient. Not a physical wave solver.
use std::sync::{Arc,OnceLock};
mod structural_features;
pub use structural_features::{SuffixEstimate,LayerEstimate};
use std::collections::VecDeque;
const DIM_MAX:usize=64;
const H_MAX:usize=16;
const MODEL_ENTRIES_MAX:usize=200_000;
const PREP_WORK_MAX:usize=16_000_000;
const NUM_MAX:i128=1i128<<110;
const DEN_MAX:i128=1i128<<62;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Error{Shape,SizeLimit,Overflow,DenominatorLimit,NumeratorLimit,DivisionByZero,FactorMismatch,WrongOrigin}
type Result<T>=std::result::Result<T,Error>;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Rat{num:i128,den:i128}
fn gcd(mut a:i128,mut b:i128)->i128{while b!=0{let r=a%b;a=b;b=r;}a}
impl Rat{
 pub const ZERO:Self=Self{num:0,den:1};
 pub const ONE:Self=Self{num:1,den:1};
 pub fn new(mut n:i128,mut d:i128)->Result<Self>{
  if d==0{return Err(Error::DivisionByZero)}
  if d<0{n=n.checked_neg().ok_or(Error::Overflow)?;d=d.checked_neg().ok_or(Error::Overflow)?;}
  let abs=n.checked_abs().ok_or(Error::Overflow)?;
  if n==0{return Ok(Self::ZERO)}
  let g=gcd(abs,d);n/=g;d/=g;
  if d>DEN_MAX{return Err(Error::DenominatorLimit)}
  if n.checked_abs().ok_or(Error::Overflow)?>NUM_MAX{return Err(Error::NumeratorLimit)}
  Ok(Self{num:n,den:d})
 }
 pub fn parts(self)->(i128,i128){(self.num,self.den)}
 pub fn is_zero(self)->bool{self.num==0}
 pub fn plus(self,b:Self)->Result<Self>{
  if self.is_zero(){return Ok(b)}if b.is_zero(){return Ok(self)}
  let g=gcd(self.den,b.den);let a_scale=b.den/g;let b_scale=self.den/g;
  let n=self.num.checked_mul(a_scale).ok_or(Error::Overflow)?.checked_add(b.num.checked_mul(b_scale).ok_or(Error::Overflow)?).ok_or(Error::Overflow)?;
  let d=self.den.checked_mul(a_scale).ok_or(Error::Overflow)?;
  Self::new(n,d)
 }
 pub fn minus(self,b:Self)->Result<Self>{self.plus(Self{num:-b.num,den:b.den})}
 pub fn times(self,b:Self)->Result<Self>{
  if self.is_zero()||b.is_zero(){return Ok(Self::ZERO)}
  let g1=gcd(self.num.abs(),b.den);let g2=gcd(b.num.abs(),self.den);
  Self::new((self.num/g1).checked_mul(b.num/g2).ok_or(Error::Overflow)?,(self.den/g2).checked_mul(b.den/g1).ok_or(Error::Overflow)?)
 }
 pub fn divide(self,b:Self)->Result<Self>{
  if b.is_zero(){return Err(Error::DivisionByZero)}if self.is_zero(){return Ok(Self::ZERO)}
  // Cross cancel before forming reciprocal product; do not construct an
  // out-of-contract intermediate reciprocal if final reduced value fits.
  let g1=gcd(self.num.abs(),b.num.abs());let g2=gcd(self.den,b.den);
  Self::new((self.num/g1).checked_mul(b.den/g2).ok_or(Error::Overflow)?,(self.den/g2).checked_mul(b.num/g1).ok_or(Error::Overflow)?)
 }
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Matrix{rows:usize,cols:usize,data:Vec<Rat>}
impl Matrix{
 pub fn new(rows:usize,cols:usize,data:Vec<Rat>)->Result<Self>{
  if rows>DIM_MAX||cols>DIM_MAX{return Err(Error::SizeLimit)}
  if data.len()!=rows*cols{return Err(Error::Shape)}
  Ok(Self{rows,cols,data})
 }
 pub fn zeros(rows:usize,cols:usize)->Result<Self>{if rows>DIM_MAX||cols>DIM_MAX{return Err(Error::SizeLimit)}Ok(Self::raw(rows,cols))}
 fn raw(rows:usize,cols:usize)->Self{Self{rows,cols,data:vec![Rat::ZERO;rows*cols]}}
 pub fn rows(&self)->usize{self.rows}
 pub fn cols(&self)->usize{self.cols}
 pub fn get(&self,i:usize,j:usize)->Option<Rat>{if i<self.rows&&j<self.cols{Some(self.at(i,j))}else{None}}
 fn at(&self,i:usize,j:usize)->Rat{self.data[i*self.cols+j]}
 fn set(&mut self,i:usize,j:usize,v:Rat){let k=i*self.cols+j;self.data[k]=v}
 fn mul(&self,b:&Self)->Result<Self>{
  if self.cols!=b.rows{return Err(Error::Shape)}
  let mut out=Self::raw(self.rows,b.cols);
  for i in 0..self.rows{for k in 0..self.cols{let a=self.at(i,k);if a.is_zero(){continue}for j in 0..b.cols{let v=b.at(k,j);if !v.is_zero(){out.set(i,j,out.at(i,j).plus(a.times(v)?)?)}}}}
  Ok(out)
 }
 fn stack(&self,b:&Self)->Result<Self>{
  if self.cols!=b.cols{return Err(Error::Shape)}
  let mut data=self.data.clone();data.extend_from_slice(&b.data);
  Ok(Self{rows:self.rows+b.rows,cols:self.cols,data})
 }
 fn select(&self,rows:&[usize],cols:&[usize])->Self{
  let mut out=Self::raw(rows.len(),cols.len());
  for(i,&r)in rows.iter().enumerate(){for(j,&c)in cols.iter().enumerate(){out.set(i,j,self.at(r,c));}}
  out
 }
 fn rref(mut self)->Result<(Self,Vec<usize>)>{
  let mut row=0;let mut piv=Vec::new();
  for col in 0..self.cols{
   let Some(k)=(row..self.rows).find(|&i|!self.at(i,col).is_zero())else{continue};
   for j in 0..self.cols{self.data.swap(row*self.cols+j,k*self.cols+j);}
   let pivot=self.at(row,col);
   for j in 0..self.cols{self.set(row,j,self.at(row,j).divide(pivot)?);}
   for i in 0..self.rows{if i==row{continue}let f=self.at(i,col);if f.is_zero(){continue}
    for j in 0..self.cols{self.set(i,j,self.at(i,j).minus(f.times(self.at(row,j))?)?)}
   }
   piv.push(col);row+=1;if row==self.rows{break}
  }
  self.data.truncate(row*self.cols);self.rows=row;
  Ok((self,piv))
 }
}
#[derive(Debug)]
pub struct Model{a:Arc<Vec<Matrix>>,b:Arc<Vec<Matrix>>,c:Vec<Matrix>,n:Vec<usize>,m:Vec<usize>,entries:usize}
impl Model{
 pub fn new(a:Vec<Matrix>,b:Vec<Matrix>,c:Vec<Matrix>)->Result<Arc<Self>>{
  let h=a.len();
  if h>H_MAX{return Err(Error::SizeLimit)}
  if b.len()!=h||c.len()!=h+1{return Err(Error::Shape)}
  let n=c.iter().map(|x|x.cols).collect::<Vec<_>>();
  let m=b.iter().map(|x|x.cols).collect::<Vec<_>>();
  for t in 0..h{if a[t].rows!=n[t+1]||a[t].cols!=n[t]||b[t].rows!=n[t+1]{return Err(Error::Shape)}}
  let entries=a.iter().chain(&b).chain(&c).map(|x|x.data.len()).sum();
  if entries>MODEL_ENTRIES_MAX{return Err(Error::SizeLimit)}
  Ok(Arc::new(Self{a:Arc::new(a),b:Arc::new(b),c,n,m,entries}))
 }
 pub fn h(&self)->usize{self.a.len()}
 pub fn dims(&self)->&[usize]{&self.n}
}
#[derive(Debug)]
struct Sparse{rows:Vec<Vec<(usize,Rat)>>,cols:usize}
impl Sparse{
 fn from(a:&Matrix)->Self{
  let mut rows=Vec::with_capacity(a.rows);
  for i in 0..a.rows{rows.push((0..a.cols).filter_map(|j|{let v=a.at(i,j);if v.is_zero(){None}else{Some((j,v))}}).collect())}
  Self{rows,cols:a.cols}
 }
 fn mv(&self,x:&[Rat])->Result<Vec<Rat>>{
  if x.len()!=self.cols{return Err(Error::Shape)}
  let mut out=Vec::with_capacity(self.rows.len());
  for row in &self.rows{let mut v=Rat::ZERO;for &(j,w)in row{if !x[j].is_zero(){v=v.plus(w.times(x[j])?)?;}}out.push(v)}
  Ok(out)
 }
 fn nnz(&self)->usize{self.rows.iter().map(Vec::len).sum()}
 fn dense(&self)->Matrix{let mut out=Matrix::raw(self.rows.len(),self.cols);for(i,row)in self.rows.iter().enumerate(){for &(j,v)in row{out.set(i,j,v)}}out}
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Strategy{Full,Coordinate,RowSpace}
#[derive(Debug)]
enum Initial{Full,Coordinate(Vec<usize>),Rows(Sparse)}
#[derive(Debug)]
struct Certificate{basis:Vec<Matrix>,pivots:Vec<Vec<usize>>}
#[derive(Debug)]
pub struct Plan{origin:Arc<Model>,strategy:Strategy,valid_from:usize,initial:Initial,a:Vec<Sparse>,b:Vec<Sparse>,c:Vec<Sparse>,dims:Vec<usize>,cert:Option<Certificate>}
#[derive(Debug,Clone)]
pub struct Stats{
 pub dims:Vec<usize>,pub runtime_nonzero:usize,pub initial_nonzero:usize,pub cert_dense_entries:usize,
 pub model_dense_entries:usize,pub state_peak:usize,pub state_sum:usize,
 pub runtime_coeff_payload_bytes:usize,pub initial_payload_bytes:usize,pub cert_payload_bytes:usize, pub model_payload_bytes:usize,
}
fn factor(target:&Matrix,basis:&Matrix,piv:&[usize])->Result<Matrix>{
 if target.cols!=basis.cols||basis.rows!=piv.len()||
    piv.iter().any(|&p|p>=basis.cols)||piv.windows(2).any(|w|w[0]>=w[1]){
    return Err(Error::FactorMismatch)
 }
 // Unit-coordinate basis: the reconstruction T*R has columns T at pivots
 // and zero elsewhere. Checking omitted columns is exactly the product
 // identity in this case, without any rational products or additions.
 let unit=(0..basis.rows).all(|i|(0..basis.cols).all(|j|
    basis.at(i,j)==if j==piv[i]{Rat::ONE}else{Rat::ZERO}));
 let z=target.select(&(0..target.rows).collect::<Vec<_>>(),piv);
 if unit{
    let mut kept=vec![false;basis.cols];for &p in piv{kept[p]=true}
    for i in 0..target.rows{for(j,&k)in kept.iter().enumerate(){
        if !k&&!target.at(i,j).is_zero(){return Err(Error::FactorMismatch)}
    }}
 } else if z.mul(basis)?!=*target{return Err(Error::FactorMismatch)}
 Ok(z)
}
fn check_rref(basis:&Matrix,piv:&[usize])->Result<()>{
 if basis.rows!=piv.len()||piv.windows(2).any(|w|w[0]>=w[1]){return Err(Error::FactorMismatch)}
 for(i,&p)in piv.iter().enumerate(){
  if p>=basis.cols||basis.at(i,p)!=Rat::ONE||(0..p).any(|j|!basis.at(i,j).is_zero()){return Err(Error::FactorMismatch)}
  for j in 0..basis.rows{if j!=i&&!basis.at(j,p).is_zero(){return Err(Error::FactorMismatch)}}
 }
 Ok(())
}
impl Plan {
    /// Certified basis/factor construction for an absolute suffix. Structural
    /// coordinate closure is generally larger than row space, but needs no
    /// divisions, row elimination, or dense signed products.
    fn certified_suffix(model:&Arc<Model>,at:usize,strategy:Strategy)->Result<Self>{
        let h=model.h();
        if at>h{return Err(Error::Shape)}
        let mut a=(0..h).map(|_|Sparse{rows:Vec::new(),cols:0}).collect::<Vec<_>>();
        let mut b=(0..h).map(|_|Sparse{rows:Vec::new(),cols:0}).collect::<Vec<_>>();
        let mut c=(0..=h).map(|_|Sparse{rows:Vec::new(),cols:0}).collect::<Vec<_>>();
        let mut basis=vec![Matrix::raw(0,0);h+1];
        let mut pivots=vec![Vec::new();h+1];
        let initial;
        match strategy {
            Strategy::RowSpace=>{
                // Same arithmetic budget as legacy row-space, but excludes past.
                let mut work=0usize;
                for t in at..=h{
                    let n=model.n[t];let obs=model.c[t].rows;
                    let next=if t<h{model.n[t+1]}else{0};let inp=if t<h{model.m[t]}else{0};
                    work=work.checked_add(6*(obs+next)*n*n+2*next*next*n+next*next*inp).ok_or(Error::SizeLimit)?;
                    if work>PREP_WORK_MAX{return Err(Error::SizeLimit)}
                }
                let (r,p)=model.c[h].clone().rref()?;check_rref(&r,&p)?;basis[h]=r;pivots[h]=p;
                for t in (at..h).rev(){
                    let future=basis[t+1].mul(&model.a[t])?;
                    let (r,p)=model.c[t].stack(&future)?.rref()?;check_rref(&r,&p)?;
                    a[t]=Sparse::from(&factor(&future,&r,&p)?);
                    b[t]=Sparse::from(&basis[t+1].mul(&model.b[t])?);
                    basis[t]=r;pivots[t]=p;
                }
                for t in at..=h{
                    c[t]=Sparse::from(&factor(&model.c[t],&basis[t],&pivots[t])?);
                }
                initial=Initial::Rows(Sparse::from(&basis[at]));
            },
            Strategy::Coordinate|Strategy::Full=>{
                // Each basis row is e_j for a required coordinate; pivots are
                // sorted coordinate indices. Visit selected A rows backward.
                for t in (at..=h).rev(){
                    let n=model.n[t];
                    let mut keep=vec![strategy==Strategy::Full;n];
                    for i in 0..model.c[t].rows{
                        for (j,v) in keep.iter_mut().enumerate(){if !model.c[t].at(i,j).is_zero(){*v=true}}
                    }
                    if t<h{for &i in &pivots[t+1]{
                        for(j,v) in keep.iter_mut().enumerate(){if !model.a[t].at(i,j).is_zero(){*v=true}}
                    }}
                    pivots[t]=keep.into_iter().enumerate().filter_map(|(i,v)|v.then_some(i)).collect();
                    let mut r=Matrix::raw(pivots[t].len(),n);
                    for(i,&j)in pivots[t].iter().enumerate(){r.set(i,j,Rat::ONE)}
                    basis[t]=r;
                }
                for t in at..=h {
                    // Independently verify that every excluded coefficient
                    // in the observed/next retained rows is exactly zero.
                    // Hence selecting the retained columns gives exact factors.
                    let mut kept=vec![false;model.n[t]];
                    for &j in &pivots[t]{kept[j]=true;}
                    for i in 0..model.c[t].rows{for(j,&k)in kept.iter().enumerate(){
                        if !k&&!model.c[t].at(i,j).is_zero(){return Err(Error::FactorMismatch)}
                    }}
                    c[t]=Sparse::from(&model.c[t].select(&(0..model.c[t].rows).collect::<Vec<_>>(),&pivots[t]));
                    if t<h{
                        for &i in &pivots[t+1]{for(j,&k)in kept.iter().enumerate(){
                            if !k&&!model.a[t].at(i,j).is_zero(){return Err(Error::FactorMismatch)}
                        }}
                        a[t]=Sparse::from(&model.a[t].select(&pivots[t+1],&pivots[t]));
                        b[t]=Sparse::from(&model.b[t].select(&pivots[t+1],&(0..model.m[t]).collect::<Vec<_>>()));
                    }
                }
                initial=if strategy==Strategy::Full{Initial::Full}else{Initial::Coordinate(pivots[at].clone())};
            }
        }
        let dims=basis.iter().map(|r|r.rows).collect();
        Ok(Self{origin:model.clone(),strategy,valid_from:at,initial,a,b,c,dims,cert:Some(Certificate{basis,pivots})})
    }
}
impl Plan{
 pub fn new(model:&Arc<Model>,strategy:Strategy)->Result<Self>{
  let h=model.h();let mut a=Vec::new();let mut b=Vec::new();let mut c=Vec::new();
  match strategy{
   Strategy::Full=>{
    a=model.a.iter().map(Sparse::from).collect();b=model.b.iter().map(Sparse::from).collect();c=model.c.iter().map(Sparse::from).collect();
    Ok(Self{origin:model.clone(),strategy,valid_from:0,initial:Initial::Full,a,b,c,dims:model.n.clone(),cert:None})
   }
   Strategy::Coordinate=>{
    let mut keep=vec![Vec::new();h+1];
    for t in (0..=h).rev(){
     let mut mask=vec![false;model.n[t]];
     for i in 0..model.c[t].rows{for(j,v)in mask.iter_mut().enumerate(){if !model.c[t].at(i,j).is_zero(){*v=true}}}
     if t<h{for &i in &keep[t+1]{for(j,v)in mask.iter_mut().enumerate(){if !model.a[t].at(i,j).is_zero(){*v=true}}}}
     keep[t]=mask.iter().enumerate().filter_map(|(i,&v)|v.then_some(i)).collect();
    }
    for t in 0..=h{
     c.push(Sparse::from(&model.c[t].select(&(0..model.c[t].rows).collect::<Vec<_>>(),&keep[t])));
     if t<h{a.push(Sparse::from(&model.a[t].select(&keep[t+1],&keep[t])));b.push(Sparse::from(&model.b[t].select(&keep[t+1],&(0..model.m[t]).collect::<Vec<_>>())))}
    }
    let dims=keep.iter().map(Vec::len).collect();
    Ok(Self{origin:model.clone(),strategy,valid_from:0,initial:Initial::Coordinate(keep[0].clone()),a,b,c,dims,cert:None})
   }
   Strategy::RowSpace=>{
    // Conservative arithmetic proxy for backward factor building and checks.
    let mut work=0usize;
    for t in 0..=h{
     let n=model.n[t];let obs=model.c[t].rows;let next=if t<h{model.n[t+1]}else{0};let inp=if t<h{model.m[t]}else{0};
     work=work.checked_add(6*(obs+next)*n*n+2*next*next*n+next*next*inp).ok_or(Error::SizeLimit)?;
     if work>PREP_WORK_MAX{return Err(Error::SizeLimit)}
    }
    let mut basis=vec![Matrix::raw(0,0);h+1];let mut pivots=vec![Vec::new();h+1];
    let (r,p)=model.c[h].clone().rref()?;check_rref(&r,&p)?;basis[h]=r;pivots[h]=p;
    for t in (0..h).rev(){
     let future=basis[t+1].mul(&model.a[t])?;
     let (r,p)=model.c[t].stack(&future)?.rref()?;check_rref(&r,&p)?;
     // Verify both generators factor exactly through this basis.
     a.push(Sparse::from(&factor(&future,&r,&p)?));
     b.push(Sparse::from(&basis[t+1].mul(&model.b[t])?));
     basis[t]=r;pivots[t]=p;
    }
    a.reverse();b.reverse();
    for t in 0..=h{c.push(Sparse::from(&factor(&model.c[t],&basis[t],&pivots[t])?));}
    let initial=Initial::Rows(Sparse::from(&basis[0]));let dims=basis.iter().map(|r|r.rows).collect();
    Ok(Self{origin:model.clone(),strategy,valid_from:0,initial,a,b,c,dims,cert:Some(Certificate{basis,pivots})})
   }
  }
 }
 pub fn strategy(&self)->Strategy{self.strategy}
 pub fn basis(&self,t:usize)->Option<&Matrix>{if t<self.valid_from{return None} self.cert.as_ref()?.basis.get(t)}
 pub fn pivots(&self,t:usize)->Option<&[usize]>{if t<self.valid_from{return None} self.cert.as_ref()?.pivots.get(t).map(Vec::as_slice)}
 pub fn reduced_a(&self,t:usize)->Option<Matrix>{if t<self.valid_from{return None} self.a.get(t).map(Sparse::dense)}
 pub fn reduced_b(&self,t:usize)->Option<Matrix>{if t<self.valid_from{return None} self.b.get(t).map(Sparse::dense)}
 pub fn reduced_c(&self,t:usize)->Option<Matrix>{if t<self.valid_from{return None} self.c.get(t).map(Sparse::dense)}
 pub fn stats(&self)->Stats{
  Stats{dims:self.dims.clone(),runtime_nonzero:self.a.iter().chain(&self.b).chain(&self.c).map(Sparse::nnz).sum(),
   initial_nonzero:match &self.initial{Initial::Full=>0,Initial::Coordinate(k)=>k.len(),Initial::Rows(m)=>m.nnz()},
   cert_dense_entries:self.cert.as_ref().map(|c|c.basis.iter().map(|r|r.data.len()).sum()).unwrap_or(0),
   runtime_coeff_payload_bytes:self.a.iter().chain(&self.b).chain(&self.c).map(Sparse::nnz).sum::<usize>()*std::mem::size_of::<(usize,Rat)>(),
   initial_payload_bytes:match &self.initial{Initial::Full=>0,Initial::Coordinate(k)=>k.len()*std::mem::size_of::<usize>(),Initial::Rows(m)=>m.nnz()*std::mem::size_of::<(usize,Rat)>()},
   cert_payload_bytes:self.cert.as_ref().map(|c|c.basis.iter().map(|r|r.data.len()).sum::<usize>()*std::mem::size_of::<Rat>()+c.pivots.iter().map(Vec::len).sum::<usize>()*std::mem::size_of::<usize>()).unwrap_or(0),
   model_payload_bytes:self.origin.entries*std::mem::size_of::<Rat>(),
   model_dense_entries:self.origin.entries,state_peak:self.dims.iter().copied().max().unwrap_or(0),state_sum:self.dims.iter().sum()}
 }
 pub fn run(&self,model:&Arc<Model>,x:&[Rat],u:&[Vec<Rat>])->Result<Vec<Vec<Rat>>>{
  if self.valid_from!=0||!Arc::ptr_eq(&self.origin,model){return Err(Error::WrongOrigin)}
  if x.len()!=model.n[0]||u.len()!=model.h()||u.iter().zip(&model.m).any(|(v,&m)|v.len()!=m){return Err(Error::Shape)}
  let mut z=match &self.initial{Initial::Full=>x.to_vec(),Initial::Coordinate(k)=>k.iter().map(|&i|x[i]).collect(),Initial::Rows(r)=>r.mv(x)?};
  let mut y=Vec::with_capacity(model.h()+1);
  for t in 0..=model.h(){
   y.push(self.c[t].mv(&z)?);
   if t<model.h(){let mut next=self.a[t].mv(&z)?;let input=self.b[t].mv(&u[t])?;for(v,w)in next.iter_mut().zip(input){*v=v.plus(w)?}z=next;}
  }
  Ok(y)
 }
}

// Dynamic finite-horizon observation contracts (experimental stage 1).
// All plans share one immutable timeline (A_t, B_t, state dimensions).
// A session owns its reduced state; switching never accepts user-supplied z.
#[derive(Debug)]
pub struct Timeline {
    baseline: Arc<Model>,
    structure: OnceLock<structural_features::DynamicsStructure>,
}
#[derive(Debug)]
pub struct ObservationPlan {
    origin: Arc<Timeline>,
    quotient: Plan,
}
#[derive(Debug)]
struct Epoch;
#[derive(Debug)]
pub struct Checkpoint {
    epoch: Arc<Epoch>,
    at: usize,
    x: Vec<Rat>,
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum DynamicError {
    Computation(Error),
    InvalidTime,
    WrongTimeline,
    WrongEpoch,
    FutureCheckpoint,
    NoReplayHistory,
    CheckpointMismatch,
    NeedsRecovery,
}
impl From<Error> for DynamicError {
    fn from(e: Error) -> Self { Self::Computation(e) }
}
type DynamicResult<T> = std::result::Result<T,DynamicError>;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Switch {
    Reused { old_rank: usize, new_rank: usize, transform_nonzero: usize },
    Replayed { old_rank: usize, new_rank: usize, steps: usize },
}
#[derive(Debug)]
pub struct Session {
    plan: Arc<ObservationPlan>,
    epoch: Arc<Epoch>,
    at: usize,
    z: Vec<Rat>,
    history: Option<Vec<Vec<Rat>>>,
}
fn sum_vectors(mut a:Vec<Rat>, b:Vec<Rat>) -> Result<Vec<Rat>> {
    if a.len()!=b.len(){return Err(Error::Shape)}
    for (x,y) in a.iter_mut().zip(b) {*x=x.plus(y)?}
    Ok(a)
}
fn dense_mv(a:&Matrix,x:&[Rat])->Result<Vec<Rat>> {
    if a.cols!=x.len(){return Err(Error::Shape)}
    let mut out=vec![Rat::ZERO; a.rows];
    for (i,v) in out.iter_mut().enumerate() {
        for (j,r) in x.iter().enumerate() {
            if !r.is_zero()&&!a.at(i,j).is_zero() {*v=v.plus(a.at(i,j).times(*r)?)?}
        }
    }
    Ok(out)
}
impl Timeline {
    /// Only the immutable dynamics and dimensions of baseline define the timeline.
    /// Any observation matrix with the matching time-local dimension may be compiled.
    pub fn new(baseline: Arc<Model>)->Arc<Self> {
        Arc::new(Self { baseline, structure:OnceLock::new() })
    }
    pub fn horizon(&self)->usize { self.baseline.h() }
    pub fn compile(self:&Arc<Self>, observations:Vec<Matrix>)->DynamicResult<Arc<ObservationPlan>> {
        self.compile_at(0,observations,Strategy::RowSpace)
    }
    /// Only observations at absolute epochs at..=H are required. No certificate
    /// exists before at. A session cannot install this plan before at.
    pub fn compile_at(self:&Arc<Self>, at:usize, suffix:Vec<Matrix>, strategy:Strategy)
        ->DynamicResult<Arc<ObservationPlan>> {
        let base=&self.baseline;
        if at>base.h(){return Err(DynamicError::InvalidTime)}
        if suffix.len()!=base.h()-at+1 ||
            suffix.iter().zip(&base.n[at..]).any(|(c,&n)|c.cols!=n){
            return Err(Error::Shape.into())
        }
        // Past matrices are empty placeholders, never used by this plan.
        let mut c=base.n[..at].iter().map(|&n|Matrix::raw(0,n)).collect::<Vec<_>>();
        c.extend(suffix);
        let entries=base.a.iter().chain(base.b.iter()).chain(&c).map(|m|m.data.len()).sum();
        if entries>MODEL_ENTRIES_MAX{return Err(Error::SizeLimit.into())}
        let model=Arc::new(Model{a:base.a.clone(),b:base.b.clone(),c,n:base.n.clone(),m:base.m.clone(),entries});
        let quotient=Plan::certified_suffix(&model,at,strategy)?;
        Ok(Arc::new(ObservationPlan{origin:self.clone(),quotient}))
    }
}
impl ObservationPlan {
    pub fn valid_from(&self)->usize {self.quotient.valid_from}
    pub fn strategy(&self)->Strategy {self.quotient.strategy}
    pub fn rank_at(&self, at:usize)->Option<usize> { self.quotient.basis(at).map(|r|r.rows) }
    pub fn basis(&self, at:usize)->Option<&Matrix> { self.quotient.basis(at) }
    pub fn stats(&self)->Stats { self.quotient.stats() }
    /// Logical A/B elements shared by Arc between every plan on this timeline.
    pub fn shared_dynamics_entries(&self)->usize {
        self.quotient.origin.a.iter().chain(self.quotient.origin.b.iter()).map(|m|m.data.len()).sum()
    }
    /// Logical C elements owned by this plan/model, excluding A/B.
    pub fn observation_entries(&self)->usize {
        self.quotient.origin.c.iter().map(|m|m.data.len()).sum()
    }
}
/// Bounded caller-owned LRU. Strong entries are safe because the cache is not
/// held by Timeline. Exact equality of dense C matrices (dimensions included),
/// absolute starting epoch, strategy and the immutable timeline determine reuse.
/// Cache hits never reuse or expose a reduced state or a checkpoint.
#[derive(Debug)]
pub struct ObservationCache {
    timeline:Arc<Timeline>, capacity:usize, plans:VecDeque<Arc<ObservationPlan>>,
    hits:u64, misses:u64, evictions:u64,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct CacheStats {
    pub entries:usize,pub capacity:usize,pub hits:u64,pub misses:u64,pub evictions:u64,
    /// Logical Rat elements in common immutable A/B, counted once.
    pub shared_dynamics_entries:usize,
    /// Baseline C remains on the timeline even if all compiled plans are evicted.
    pub baseline_observation_entries:usize,
    /// Logical C elements, summed for retained compiled plans only.
    pub cached_observation_entries:usize,
    /// C + certified basis/pivots + sparse factors + initial map logical payload.
    /// Excludes A/B, baseline C, Vec/Arc/shape/container overhead and external plans.
    pub cached_owned_payload_bytes:usize,
}
impl ObservationCache {
    pub fn new(timeline:Arc<Timeline>,capacity:usize)->Result<Self>{
        if capacity>64{return Err(Error::SizeLimit)}
        Ok(Self{timeline,capacity,plans:VecDeque::with_capacity(capacity),hits:0,misses:0,evictions:0})
    }
    pub fn compile_at(&mut self,at:usize,suffix:Vec<Matrix>,strategy:Strategy)->DynamicResult<Arc<ObservationPlan>> {
        if at>self.timeline.horizon(){return Err(DynamicError::InvalidTime)}
        if let Some(i)=self.plans.iter().position(|p|p.valid_from()==at && p.strategy()==strategy &&
            p.quotient.origin.c[at..]==suffix[..]){
            let p=self.plans.remove(i).expect("valid position");
            self.plans.push_back(p.clone());
            self.hits=self.hits.saturating_add(1);
            return Ok(p)
        }
        self.misses=self.misses.saturating_add(1);
        let p=self.timeline.compile_at(at,suffix,strategy)?;
        if self.capacity>0{
            if self.plans.len()==self.capacity{self.plans.pop_front();self.evictions=self.evictions.saturating_add(1);}
            self.plans.push_back(p.clone());
        }
        Ok(p)
    }
    /// Pure exact-key peek; neither LRU order nor hit counters are changed.
    /// Invalid epoch or observation matrix shape cannot match a valid plan.
    pub fn contains(&self,at:usize,suffix:&[Matrix],strategy:Strategy)->bool{
        if at>self.timeline.horizon(){return false}
        self.plans.iter().any(|p|p.valid_from()==at && p.strategy()==strategy &&
            p.quotient.origin.c[at..]==suffix[..])
    }
    pub fn stats(&self)->CacheStats{
        let shared_dynamics_entries=self.timeline.baseline.a.iter().chain(self.timeline.baseline.b.iter()).map(|m|m.data.len()).sum();
        let baseline_observation_entries=self.timeline.baseline.c.iter().map(|m|m.data.len()).sum();
        let cached_observation_entries=self.plans.iter().map(|p|p.observation_entries()).sum();
        let cached_owned_payload_bytes=self.plans.iter().map(|p|{
            let s=p.stats();
            p.observation_entries()*std::mem::size_of::<Rat>()+s.cert_payload_bytes+s.runtime_coeff_payload_bytes+s.initial_payload_bytes
        }).sum();
        CacheStats{entries:self.plans.len(),capacity:self.capacity,hits:self.hits,misses:self.misses,
            evictions:self.evictions,shared_dynamics_entries,baseline_observation_entries,
            cached_observation_entries,cached_owned_payload_bytes}
    }
    pub fn clear(&mut self){self.plans.clear();}
}

impl Checkpoint {
    pub fn time(&self)->usize { self.at }
    pub fn retained_state_slots(&self)->usize { self.x.len() }
}
impl Session {
    /// Creates a new opaque trajectory identity and trusted initial checkpoint.
    /// Keep history only if later checkpoint replay is desired; its payload is not free.
    pub fn start(plan:Arc<ObservationPlan>,whole_state:&[Rat],keep_history:bool)
        ->DynamicResult<(Self,Checkpoint)> {
        let z=dense_mv(plan.quotient.basis(0).ok_or(DynamicError::InvalidTime)?,whole_state)?;
        let epoch=Arc::new(Epoch);
        let checkpoint=Checkpoint{epoch:epoch.clone(),at:0,x:whole_state.to_vec()};
        Ok((Self{plan,epoch,at:0,z,history:keep_history.then(Vec::new)},checkpoint))
    }
    pub fn time(&self)->usize {self.at}
    pub fn rank(&self)->usize {self.z.len()}
    pub fn retained_input_slots(&self)->usize {
        self.history.as_ref().map(|v|v.iter().map(Vec::len).sum()).unwrap_or(0)
    }
    pub fn observe(&self)->DynamicResult<Vec<Rat>> {
        Ok(self.plan.quotient.c.get(self.at).ok_or(DynamicError::InvalidTime)?.mv(&self.z)?)
    }
    pub fn advance(&mut self,u:&[Rat])->DynamicResult<()> {
        // Neither arithmetic/shape errors nor terminal calls mutate state or input history.
        let a=self.plan.quotient.a.get(self.at).ok_or(DynamicError::InvalidTime)?;
        let b=self.plan.quotient.b.get(self.at).ok_or(DynamicError::InvalidTime)?;
        let next=sum_vectors(a.mv(&self.z)?,b.mv(u)?)?;
        if let Some(h)=self.history.as_mut() { h.push(u.to_vec()); }
        self.z=next;
        self.at+=1;
        Ok(())
    }
    fn check_plan(&self, new:&ObservationPlan)->DynamicResult<()> {
        if !Arc::ptr_eq(&self.plan.origin,&new.origin) {return Err(DynamicError::WrongTimeline)}
        if self.at>self.plan.origin.horizon() || self.at<new.valid_from() {return Err(DynamicError::InvalidTime)}
        Ok(())
    }
    /// Factor R_new,t = T R_old,t, verifying the equality in exact rational arithmetic.
    /// If the factor does not exist, the state and plan are unchanged.
    pub fn try_switch(&mut self,new:Arc<ObservationPlan>)->DynamicResult<Switch> {
        self.check_plan(&new)?;
        let old_basis=self.plan.quotient.basis(self.at).ok_or(DynamicError::InvalidTime)?;
        let new_basis=new.quotient.basis(self.at).ok_or(DynamicError::InvalidTime)?;
        let piv=self.plan.quotient.pivots(self.at).ok_or(DynamicError::InvalidTime)?;
        let transform=match factor(new_basis,old_basis,piv) {
            Ok(t)=>t,
            Err(Error::FactorMismatch)=>return Err(DynamicError::NeedsRecovery),
            Err(e)=>return Err(e.into()),
        };
        let sparse=Sparse::from(&transform);let z=sparse.mv(&self.z)?;
        let outcome=Switch::Reused{old_rank:self.rank(),new_rank:z.len(),transform_nonzero:sparse.nnz()};
        self.plan=new;
        self.z=z;
        Ok(outcome)
    }
    fn recover_whole(&self,checkpoint:&Checkpoint)->DynamicResult<Vec<Rat>> {
        if !Arc::ptr_eq(&self.epoch,&checkpoint.epoch) {return Err(DynamicError::WrongEpoch)}
        if checkpoint.at>self.at {return Err(DynamicError::FutureCheckpoint)}
        let dyns=&self.plan.origin.baseline;
        if checkpoint.x.len()!=dyns.n[checkpoint.at] {return Err(DynamicError::CheckpointMismatch)}
        let mut x=checkpoint.x.clone();
        if checkpoint.at<self.at {
            let history=self.history.as_ref().ok_or(DynamicError::NoReplayHistory)?;
            if history.len()!=self.at {return Err(DynamicError::CheckpointMismatch)}
            for t in checkpoint.at..self.at {
                x=sum_vectors(dense_mv(&dyns.a[t],&x)?,dense_mv(&dyns.b[t],&history[t])?)?;
            }
        }
        // Defense-in-depth consistency check. Not authentication of external
        // arbitrary states: invisible corruption in ker(R_old,t) is undetectable.
        let old_basis=self.plan.quotient.basis(self.at).ok_or(DynamicError::InvalidTime)?;
        if dense_mv(old_basis,&x)?!=self.z {return Err(DynamicError::CheckpointMismatch)}
        Ok(x)
    }
    /// Optional exact fallback; uses the same trajectory's opaque checkpoint and
    /// the session's actual input history, never caller-provided replay inputs.
    /// Cost can include complete dense propagation over the replay window.
    pub fn switch_with_checkpoint(&mut self,new:Arc<ObservationPlan>,checkpoint:&Checkpoint)
        ->DynamicResult<Switch> {
        match self.try_switch(new.clone()) {
            Ok(s)=>return Ok(s),
            Err(DynamicError::NeedsRecovery)=>{},
            Err(e)=>return Err(e),
        }
        let x=self.recover_whole(checkpoint)?;
        let basis=new.quotient.basis(self.at).ok_or(DynamicError::InvalidTime)?;
        let z=dense_mv(basis,&x)?;
        let outcome=Switch::Replayed{old_rank:self.rank(),new_rank:z.len(),steps:self.at-checkpoint.at};
        self.plan=new;
        self.z=z;
        Ok(outcome)
    }
    /// Produces a new opaque checkpoint by verified replay; a later recovery
    /// may start here. Input history remains retained (not yet compacted).
    pub fn refresh_checkpoint(&self,from:&Checkpoint)->DynamicResult<Checkpoint> {
        Ok(Checkpoint{epoch:self.epoch.clone(),at:self.at,x:self.recover_whole(from)?})
    }
}

#[cfg(test)]
mod dynamic_internal_checks {
    use super::*;
    #[test]
    fn reject_visible_corruption_and_future_checkpoint() {
        let model=Model::new(vec![Matrix::new(2,2,vec![Rat::ONE,Rat::ZERO,Rat::ZERO,Rat::ONE]).unwrap()],
            vec![Matrix::zeros(2,0).unwrap()],vec![Matrix::zeros(0,2).unwrap();2]).unwrap();
        let t=Timeline::new(model);let old=t.compile(vec![Matrix::new(1,2,vec![Rat::ONE,Rat::ZERO]).unwrap();2]).unwrap();
        let new=t.compile(vec![Matrix::new(1,2,vec![Rat::ZERO,Rat::ONE]).unwrap();2]).unwrap();
        let (mut s,mut ck)=Session::start(old,&[Rat::ONE,Rat::ONE],true).unwrap();
        ck.at=1;
        assert_eq!(s.switch_with_checkpoint(new.clone(),&ck),Err(DynamicError::FutureCheckpoint));
        ck.at=0;ck.x[0]=Rat::ZERO;
        assert_eq!(s.switch_with_checkpoint(new,&ck),Err(DynamicError::CheckpointMismatch));
        assert_eq!(s.observe().unwrap(),vec![Rat::ONE]);
        assert_eq!(s.time(),0);
    }
}

// Integrated research runtime; legacy stage1 API remains available.
pub mod runtime;

pub mod adaptive;

// Native direct and exact certified reduced execution.
pub mod hybrid;

// Exact revealed observations from a validated finite candidate family.
pub mod rolling;

pub mod bounded_rolling;
