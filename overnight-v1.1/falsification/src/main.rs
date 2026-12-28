use wsg_core::{Event,Model,Strategy};
const N:usize=15;
fn chain(open:bool)->Vec<(usize,usize,f64)>{
 (0..N-1).filter(|&i|open||i!=7).map(|i|(i,i+1,0.18)).collect()
}
fn independent(h:usize,events:&[Event],change:Option<usize>,nonlinear:f64)->Vec<f64>{
 let mut old=[0.;N];let mut u=[0.;N];let mut out=Vec::new();
 for t in 0..h {
  let open=change.is_none_or(|c|t<c);
  let mut l=[0.;N];
  for (a,b,w) in chain(open){let flux=w*(u[b]-u[a]);l[a]+=flux;l[b]-=flux;}
  let mut next=[0.;N];
  for i in 0..N{next[i]=2.*u[i]-old[i]+l[i]-nonlinear*u[i]*u[i]*u[i];}
  for e in events.iter().filter(|e|e.delay==t){next[e.source]+=e.gain;}
  out.extend_from_slice(&next);old=u;u=next;
 }
 out
}
fn maxerr(a:&[f64],b:&[f64])->f64{
 assert_eq!(a.len(),b.len());a.iter().zip(b).map(|(a,b)|{assert!(a.is_finite()&&b.is_finite());(a-b).abs()}).fold(0.,f64::max)
}
fn main()->Result<(),Box<dyn std::error::Error>> {
 let h=60;let ss=[2,5];let rr=(0..N).collect::<Vec<_>>();
 let e1=Event{source:2,delay:0,gain:0.30};let e2=Event{source:5,delay:9,gain:-0.25};
 let linear=Model::new(N,&chain(true),0.)?;
 let fixed=linear.prepare(&ss,&rr,h,&[],Strategy::Composed,1_000_000,20)?;
 let from_core=fixed.query(&linear,&[e1,e2])?;
 let ref_fixed=independent(h,&[e1,e2],None,0.);
 let baseline=maxerr(&from_core,&ref_fixed);assert!(baseline<1e-12);
 println!("fixed linear baseline max error = {baseline:.8e}");
 // Counterexample 1: the edge closes while a wave is travelling.
 let dynamic=independent(h,&[e1,e2],Some(7),0.);
 let dynamic_err=maxerr(&dynamic,&from_core);
 let closed=Model::new(N,&chain(false),0.)?;
 assert!(fixed.query(&closed,&[e1,e2]).is_err());assert!(dynamic_err>1e-3);
 println!("changed edge midstream: static-response misuse max error = {dynamic_err:.8e}; stale model rejected");
 // Even all-closed and all-open independently are NOT the time-varying solution.
 let always_closed=closed.direct(&ss,&rr,h,&[e1,e2])?;
 let close_err=maxerr(&dynamic,&always_closed);assert!(close_err>1e-5);
 println!("changed edge midstream: all-closed reference misuse max error = {close_err:.8e}");
 // Counterexample 2: superposition fails with nonlinear restoring term.
 let u=independent(h,&[e1],None,0.08);
 let v=independent(h,&[e2],None,0.08);
 let w=independent(h,&[e1,e2],None,0.08);
 let sum=u.iter().zip(&v).map(|(u,v)|u+v).collect::<Vec<_>>();
 let nonlinear_err=maxerr(&w,&sum);assert!(nonlinear_err>1e-4);
 println!("nonlinear cubic restoring term: independent response sum misuse error = {nonlinear_err:.8e}");
 // Counterexample 3: incorrect stencil radius with squared Laplacian.
 let m=Model::new(3,&[(0,1,0.125),(1,2,0.125)],0.125)?;
 let out=m.direct(&[0],&[2],4,&[Event{source:0,delay:0,gain:1.}])?;
 assert_eq!(out[0],0.);assert_ne!(out[1],0.);
 let c=m.prepare(&[0],&[2],4,&[],Strategy::Composed,1024,10)?;
 assert!(maxerr(&out,&c.query(&m,&[Event{source:0,delay:0,gain:1.}])?)<1e-15);
 println!("beta>0 distance-2 response at t=1 = {:.8e}; radius-1 trimming would be incorrect",out[1]);
 // Counterexample 4: support lower bound is not threshold detection.
 let m=Model::new(11,&(0..10).map(|i|(i,i+1,0.10)).collect::<Vec<_>>(),0.)?;
 let p=m.direct(&[0],&[10],80,&[Event{source:0,delay:0,gain:1.}])?;
 assert!(p[..10].iter().all(|x|*x==0.));assert!(p[10]>0.&&p[10]<1e-6);
 let detected=p.iter().position(|x|x.abs()>0.01);
 println!("hop bound 10; first allowed sample {:.8e}; arbitrary threshold 0.01 crossing {:?}",p[10],detected);
 // Counterexample 5: huge cancellation; finite output does not guarantee relative accuracy.
 let m=Model::new(1,&[],0.)?;
 let cancel=m.direct(&[0],&[0],1,&[
 Event{source:0,delay:0,gain:1e16},Event{source:0,delay:0,gain:1.},Event{source:0,delay:0,gain:-1e16}])?;
 assert_eq!(cancel[0],0.);
 println!("floating point cancellation: exact real sum 1, f64 returned {}; finiteness alone is not relative-accuracy guarantee",cancel[0]);
 println!("PASS five intentionally falsified overgeneralizations");
 Ok(())
}
