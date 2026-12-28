// MFWS-010: known Fourier diagonalization of a uniform periodic discrete wave equation.
// Arbitrary seek, not general heterogeneous wave models, not a GPU codec benchmark.
use std::{f64::consts::TAU,time::Instant,collections::BTreeMap};
use wsg_core::{Model,Event};
#[derive(Clone,Copy,Default,Debug)]
struct C{re:f64,im:f64}
impl C{fn add(self,r:Self)->Self{Self{re:self.re+r.re,im:self.im+r.im}}
fn sub(self,r:Self)->Self{Self{re:self.re-r.re,im:self.im-r.im}}
fn mul(self,r:Self)->Self{Self{re:self.re*r.re-self.im*r.im,im:self.re*r.im+self.im*r.re}}
fn scale(self,x:f64)->Self{Self{re:x*self.re,im:x*self.im}}
fn phase(x:f64)->Self{Self{re:x.cos(),im:x.sin()}}}
struct Plan{n:usize,rev:Vec<usize>,tw:Vec<C>}
impl Plan{
 fn new(n:usize)->Self{assert!(n.is_power_of_two()&&n>=2);let bits=n.trailing_zeros();
 Self{n,rev:(0..n).map(|i|i.reverse_bits()>>(usize::BITS-bits)).collect(),tw:(0..n/2).map(|i|C::phase(-TAU*i as f64/n as f64)).collect()}}
 fn fft(&self,a:&mut[C],inverse:bool){
  let n=self.n;assert_eq!(a.len(),n);
  for i in 0..n{if self.rev[i]>i{a.swap(i,self.rev[i]);}}
  let mut len=2;while len<=n{
   for i in (0..n).step_by(len){for j in 0..len/2{
    let mut w=self.tw[j*n/len];if inverse{w.im=-w.im;}
    let x=a[i+j];let y=a[i+j+len/2].mul(w);a[i+j]=x.add(y);a[i+j+len/2]=x.sub(y);
   }}len*=2;
  }
  if inverse{for x in a{*x=x.scale(1./n as f64);}}
 }
 fn fft2(&self,a:&mut[C],inverse:bool){
  let n=self.n;assert_eq!(a.len(),n*n);
  for row in a.chunks_exact_mut(n){self.fft(row,inverse);}
  let mut col=vec![C::default();n];for x in 0..n{for y in 0..n{col[y]=a[y*n+x];}self.fft(&mut col,inverse);for y in 0..n{a[y*n+x]=col[y];}}
 }
}
fn kernel(l:f64,theta:f64,sin_theta:f64,t:usize)->f64{
 // Exact endpoints and finite t. Restrict space to uniform w in [0,.5].
 if l==0.{(t+1) as f64}
 else if l==4.{if t%2==0{(t+1) as f64}else{-((t+1) as f64)}}
 else{let h=(((t+1) as f64)*theta).sin()/sin_theta;if l>2.&&t%2==1{-h}else{h}}
}
struct Spectral{plan:Plan,lambda:Vec<f64>,theta:Vec<f64>,sin_theta:Vec<f64>,groups:Vec<(usize,Vec<C>)>}
impl Spectral{
 fn new(n:usize,w:f64,events:&[Event])->Self{
  assert!(w.is_finite()&&w>=0.&&w<=0.5);
  let plan=Plan::new(n);let mut lambda=vec![];let mut theta=vec![];let mut sin_theta=vec![];
  // Numerically stable λ computed with sin²; θ with half-angle asin, rather than acos(1−λ/2).
  for y in 0..n{for x in 0..n{let a=(std::f64::consts::PI*x as f64/n as f64).sin();let b=(std::f64::consts::PI*y as f64/n as f64).sin();
   let l=4.*w*(a*a+b*b);assert!(l<=4.);
   let th=2.*(0.5*if l<=2.{l.sqrt()}else{(4.-l).sqrt()}).asin();lambda.push(l);theta.push(th);sin_theta.push(th.sin());
  }}
  let mut by_delay=BTreeMap::new();
  for e in events{assert!(e.source<n*n&&e.gain.is_finite());let grid=by_delay.entry(e.delay).or_insert_with(||vec![C::default();n*n]);grid[e.source].re+=e.gain;assert!(grid[e.source].re.is_finite());}
  let mut groups=vec![];for (t,mut f) in by_delay{plan.fft2(&mut f,false);groups.push((t,f));}
  Self{plan,lambda,theta,sin_theta,groups}
 }
 fn seek(&self,t:usize)->Vec<f64>{
  let mut out=vec![C::default();self.plan.n*self.plan.n];
  for (start,f) in &self.groups{
   if *start>t{break;}let h=t-start;
   for k in 0..out.len(){let g=kernel(self.lambda[k],self.theta[k],self.sin_theta[k],h);out[k]=out[k].add(f[k].scale(g));}
  }
  self.plan.fft2(&mut out,true);
  out.into_iter().map(|z|{assert!(z.re.is_finite()&&z.im.is_finite());assert!(z.im.abs()<1e-8);z.re}).collect()
 }
 fn logical_bytes(&self)->usize{self.lambda.len()*24+self.groups.iter().map(|g|g.1.len()*16+8).sum::<usize>()+self.plan.rev.len()*8+self.plan.tw.len()*16}
}
struct Direct{n:usize,w:f64,old:Vec<f64>,u:Vec<f64>,next:Vec<f64>,events:Vec<Event>,t:usize}
impl Direct{
 fn new(n:usize,w:f64,events:&[Event])->Self{Self{n,w,old:vec![0.;n*n],u:vec![0.;n*n],next:vec![0.;n*n],events:events.to_vec(),t:0}}
 fn tick(&mut self){
  let n=self.n;let m=n-1;for y in 0..n{let a=((y+n-1)&m)*n;let b=((y+1)&m)*n;let r=y*n;
   for x in 0..n{let p=r+x;let v=self.u[p];self.next[p]=2.*v-self.old[p]+self.w*(self.u[r+((x+n-1)&m)]+self.u[r+((x+1)&m)]+self.u[a+x]+self.u[b+x]-4.*v);}
  }
  for e in self.events.iter().filter(|e|e.delay==self.t){self.next[e.source]+=e.gain;}
  std::mem::swap(&mut self.old,&mut self.u);std::mem::swap(&mut self.u,&mut self.next);self.t+=1;
 }
 fn seek(n:usize,w:f64,ev:&[Event],t:usize)->Vec<f64>{let mut d=Self::new(n,w,ev);for _ in 0..=t{d.tick();}d.u}
}
fn compare(a:&[f64],b:&[f64])->f64{assert_eq!(a.len(),b.len());a.iter().zip(b).map(|(x,y)|{assert!(x.is_finite()&&y.is_finite());(x-y).abs()}).fold(0.,f64::max)}
fn events(n:usize)->Vec<Event>{(0..8).map(|i|Event{source:((i*13+3)%n)*n+(i*7+1)%n,delay:(i/2)*16,gain:if i%2==0{1.}else{-0.6}}).collect()}
fn ms(t:Instant)->f64{t.elapsed().as_secs_f64()*1000.}
fn med(v:&mut[f64])->f64{v.sort_by(f64::total_cmp);v[v.len()/2]}
fn validate()->Result<(),Box<dyn std::error::Error>>{
 let n=8;let w=0.125;let ev=events(n);let mut edges=vec![];
 for y in 0..n{for x in 0..n{let p=y*n+x;edges.push((p,y*n+(x+1)%n,w));edges.push((p,((y+1)%n)*n+x,w));}}
 let m=Model::new(n*n,&edges,0.)?;let source=ev.iter().map(|e|e.source).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>();
 let rec=(0..n*n).collect::<Vec<_>>();let out=m.direct(&source,&rec,98,&ev)?;let s=Spectral::new(n,w,&ev);
 let mut err=0f64;let mut err2=0f64;for t in [0,1,7,15,16,32,64,97]{let y=s.seek(t);err=err.max(compare(&y,&out[t*n*n..(t+1)*n*n]));err2=err2.max(compare(&y,&Direct::seek(n,w,&ev,t)));}
 assert!(err<1e-9&&err2<1e-9);
 // Highest-frequency endpoint at CFL equality, only a finite algebraic test, not stability guarantee.
 assert_eq!(kernel(4.,std::f64::consts::PI,0.,3),-4.);
 assert_eq!(kernel(0.,0.,0.,3),4.);
 for l in [2f64.powi(-60),1e-12,4.-1e-12,4.-2f64.powi(-50)]{
  let th=2.*(0.5*if l<=2.{l.sqrt()}else{(4.-l).sqrt()}).asin();
  let mut prev=0.;let mut cur=1.;for t in 0..64{
   let val=kernel(l,th,th.sin(),t);assert!((val-cur).abs()<1e-9, "endpoint near {l}, tick {t}, {val} vs {cur}");
   let next=(2.-l)*cur-prev;prev=cur;cur=next;
  }
 }

 let n=16;let e=[Event{source:0,delay:0,gain:1.}];let a=Spectral::new(n,0.5,&e);let endpoint=compare(&a.seek(31),&Direct::seek(n,0.5,&e,31));assert!(endpoint<1e-9);
 println!("# independent core and direct max errors {err:.9e},{err2:.9e}; endpoint finite recurrence {endpoint:.9e}");
 let n=32;let e=[Event{source:3*n+7,delay:0,gain:1.}];let a=Spectral::new(n,0.125,&e);
 let q=a.seek(2);let d=Direct::seek(n,0.125,&e,2);
 let spurious=d.iter().zip(&q).filter(|(x,y)|**x==0.&&**y!=0.).count();
 let tiny=d.iter().zip(&q).filter(|(x,_)|**x==0.).map(|(_,y)|y.abs()).fold(0.,f64::max);
 println!("# exact-zero numerical diagnostic: {spurious} nonzero rounded outputs on analytically zero cells, max {tiny:.9e}; no support certificate inherited");
 Ok(())
}
fn sorted_direct(n:usize,w:f64,ev:&[Event],times:&[usize])->Vec<Vec<f64>>{
 let mut order=(0..times.len()).collect::<Vec<_>>();order.sort_by_key(|&i|times[i]);
 let mut d=Direct::new(n,w,ev);let mut out=vec![Vec::new();times.len()];
 for i in order{while d.t<=times[i]{d.tick();}out[i]=d.u.clone();}
 out
}
fn bench(n:usize,times:&[usize],reps:usize){
 let w=0.125;let ev=events(n);let mut d=vec![];let mut s=vec![];let mut setup=vec![];let mut complete=vec![];let mut sorted=vec![];let mut err=0f64;let mut bytes=0;
 // Alternating order, both paths materialize all frames, times are independent/random seeks.
 for i in 0..reps{
  let timing_direct=||{let t=Instant::now();let y=times.iter().map(|&k|Direct::seek(n,w,&ev,k)).collect::<Vec<_>>();(ms(t),y)};
  let timing_spectral=||{let t=Instant::now();let p=Spectral::new(n,w,&ev);let prep=ms(t);let t=Instant::now();let y=times.iter().map(|&k|p.seek(k)).collect::<Vec<_>>();(prep,ms(t),p.logical_bytes(),y)};
  let ((dt,a),(pt,st,bbytes,b))=if i%2==0{let a=timing_direct();let b=timing_spectral();(a,b)}else{let b=timing_spectral();let a=timing_direct();(a,b)};
  d.push(dt);s.push(st);setup.push(pt);complete.push(pt+st);bytes=bbytes;
  let now=Instant::now();let c=sorted_direct(n,w,&ev,times);sorted.push(ms(now));for (x,y) in a.iter().zip(c){assert_eq!(*x,y);}

  for (x,y) in a.iter().zip(b){err=err.max(compare(x,&y));}
 }
 assert!(err<1e-7);
 println!("seek,{n},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{bytes},{:.9e}",times.len(),times.iter().max().unwrap(),med(&mut d),med(&mut sorted),med(&mut setup),med(&mut s),med(&mut complete),err);
}
fn sequential(n:usize,frames:usize){
 let ev=events(n);let w=0.125;let mut dp=vec![];let mut sp=vec![];let mut cp=vec![];let mut err=0f64;
 for i in 0..3{
  let direct=||{let now=Instant::now();let mut d=Direct::new(n,w,&ev);let mut y=vec![];for _ in 0..frames{d.tick();y.push(d.u.clone());}(ms(now),y)};
  let spectral=||{let now=Instant::now();let p=Spectral::new(n,w,&ev);let prep=ms(now);let now=Instant::now();let y=(0..frames).map(|t|p.seek(t)).collect::<Vec<_>>();(prep,ms(now),y)};
  let ((d,a),(p,s,b))=if i%2==0{let a=direct();let b=spectral();(a,b)}else{let b=spectral();let a=direct();(a,b)};
  dp.push(d);sp.push(s);cp.push(p+s);
  for (u,v) in a.iter().zip(b){err=err.max(compare(u,&v));}
 }
 assert!(err<1e-8);println!("# sequential,{n},{frames},{:.6},{:.6},{:.6},{err:.9e}",med(&mut dp),med(&mut sp),med(&mut cp));
}
fn main()->Result<(),Box<dyn std::error::Error>>{
 validate()?;
 println!("case,n,frames,max_tick,direct_restart_ms,direct_sorted_batch_ms,preparation_ms,spectral_seek_ms,spectral_total_ms,logical_cache_bytes,max_abs_error");
 for n in [32,64,128,256]{bench(n,&[8],3);bench(n,&[512],3);bench(n,&[512,128,768,256,384,640,896,64],3);}
 for n in [64,128]{sequential(n,64);}
 Ok(())
}
