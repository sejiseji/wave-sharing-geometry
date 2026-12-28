// CRWS-005 candidate: complex-valued signals on a REAL symmetric operator.
// This is not a Maxwell/electromagnetic propagation simulation.
use wsg_core::{Event,Model,Strategy};
#[derive(Copy,Clone,Debug,Default)]
struct C{re:f64,im:f64}
impl C{
 fn new(re:f64,im:f64)->Self{Self{re,im}}
 fn add(self,b:Self)->Self{Self::new(self.re+b.re,self.im+b.im)}
 fn sub(self,b:Self)->Self{Self::new(self.re-b.re,self.im-b.im)}
 fn scale(self,a:f64)->Self{Self::new(a*self.re,a*self.im)}
 fn norm(self)->f64{self.re.hypot(self.im)}
 fn power(self)->f64{self.re*self.re+self.im*self.im}
 fn conj(self)->Self{Self::new(self.re,-self.im)}
}
#[derive(Clone,Copy)]
struct CE{src:usize,t:usize,g:C}
fn ref_direct(n:usize,edges:&[(usize,usize,f64)],r:&[usize],h:usize,e:&[CE],beta:f64)->Vec<C>{
 let mut u=vec![C::default();n];let mut old=u.clone();let mut out=Vec::new();
 let lap=|v:&[C]|{let mut l=vec![C::default();n];for &(a,b,w) in edges{let q=v[b].sub(v[a]).scale(w);l[a]=l[a].add(q);l[b]=l[b].sub(q);}l};
 for t in 0..h{
  let l=lap(&u);let ll=if beta!=0.{lap(&l)}else{vec![C::default();n]};
  let mut next=(0..n).map(|i|u[i].scale(2.).sub(old[i]).add(l[i]).sub(ll[i].scale(beta))).collect::<Vec<_>>();
  for ev in e.iter().filter(|ev|ev.t==t){next[ev.src]=next[ev.src].add(ev.g);}
  for &i in r{out.push(next[i]);}
  old=u;u=next;
 }
 out
}
fn parts(e:&[CE])->(Vec<Event>,Vec<Event>){
 (e.iter().filter(|x|x.g.re!=0.).map(|x|Event{source:x.src,delay:x.t,gain:x.g.re}).collect(),
  e.iter().filter(|x|x.g.im!=0.).map(|x|Event{source:x.src,delay:x.t,gain:x.g.im}).collect())
}
fn err(a:&[C],b:&[C])->f64{assert_eq!(a.len(),b.len());a.iter().zip(b).map(|(a,b)|{assert!(a.re.is_finite()&&a.im.is_finite()&&b.re.is_finite()&&b.im.is_finite());let d=a.sub(*b).norm();assert!(d.is_finite());d}).fold(0.,f64::max)}
fn run_case(phase:f64,beta:f64,closed:bool)->Result<(f64,f64),Box<dyn std::error::Error>>{
 const W:usize=28;const H:usize=16;
 let n=W*H;let pt=|x:usize,y:usize|y*W+x;
 let mut edges=vec![];
 for y in 0..H{for x in 0..W{
  if x+1<W&&(x!=13||(!closed&&(6..=9).contains(&y))){edges.push((pt(x,y),pt(x+1,y),0.125));}
  if y+1<H{edges.push((pt(x,y),pt(x,y+1),0.125));}
 }}
 let m=Model::new(n,&edges,beta)?;
 let s=[pt(3,5),pt(3,10)];let r=[pt(24,5),pt(24,10),pt(22,7),pt(22,8)];
 let mirror=(0..n).map(|i|pt(i%W,H-1-i/W)).collect::<Vec<_>>();
 let g=C::new(phase.cos(),phase.sin());
 let mut e=vec![];
 // Smooth finite complex carrier. No physical wave frequency or optical units claimed.
 for t in 0..24{
  let z=std::f64::consts::PI*t as f64/23.;
  let carrier=C::new((0.4*t as f64).cos(),(0.4*t as f64).sin()).scale(z.sin().powi(2));
  let second=C::new(carrier.re*g.re-carrier.im*g.im,carrier.re*g.im+carrier.im*g.re);
  e.push(CE{src:s[0],t,g:carrier});e.push(CE{src:s[1],t,g:second});
 }
 let h=128;let reference=ref_direct(n,&edges,&r,h,&e,beta);let (re,im)=parts(&e);
 let a=m.direct(&s,&r,h,&re)?;let b=m.direct(&s,&r,h,&im)?;
 let baseline=a.iter().zip(&b).map(|(&a,&b)|C::new(a,b)).collect::<Vec<_>>();
 let c=m.prepare(&s,&r,h,&[mirror],Strategy::Composed,1_000_000,20)?;
 let a=c.query(&m,&re)?;let b=c.query(&m,&im)?;
 let y=a.iter().zip(&b).map(|(&a,&b)|C::new(a,b)).collect::<Vec<_>>();
 let max=err(&y,&reference).max(err(&baseline,&reference));assert!(max<1e-11);
 if closed{assert!(y.iter().all(|x|x.re==0.&&x.im==0.));}
 let peak=y.iter().map(|x|{let v=x.norm();assert!(v.is_finite());v}).fold(0.,f64::max);
 println!("phase={phase:.5},beta={beta},closed={closed},max_complex_abs_error={max:.9e},peak_complex_magnitude={peak:.9e},logical_cache={}",c.stats().logical_bytes);
 Ok((max,peak))
}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let mut max:f64=0.;
 for beta in [0.,0.125]{for closed in [false,true]{for phase in [0.,std::f64::consts::FRAC_PI_2,std::f64::consts::PI]{
   max=max.max(run_case(phase,beta,closed)?.0);
 }}}
 // Real linear field superposition is exact algebraically, intensity is not.
 let i=C::new(1.,0.);let j=C::new(0.,1.);let minus=C::new(-1.,0.);
 assert_eq!(i.add(i).power(),4.);assert_eq!(i.add(minus).power(),0.);assert_eq!(i.add(j).power(),2.);
 println!("intensity: in-phase 4, quadrature 2, opposite phase 0; naive individual-intensity sum 2 for all");
 // A genuinely complex Hermitian Q does not imply equal swapped scalar entries.
 // For R1=Q, Q[0,1]=i/8 and Q[1,0]=-i/8: conjugate reciprocity, not equality.
 let k01=C::new(0.,-0.125);let k10=C::new(0.,0.125);
 assert!(k01.sub(k10).norm()>0.);assert_eq!(k01.sub(k10.conj()).norm(),0.);
 println!("complex Hermitian counterexample: K(0,1,1)=-i/8, K(1,0,1)=+i/8; raw real-style equality fails");
 println!("PASS 12 paired-real/independent complex wave comparisons, max {max:.9e}");
 Ok(())
}
