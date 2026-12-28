// Two coupled scalar fields (toy coupled chains), NOT elastic P/S or Maxwell.
use wsg_core::{Event,Model,Strategy};
const N:usize=24; const H:usize=96;
fn vert(layer:usize,i:usize)->usize{layer*N+i}
fn make(w0:f64,w1:f64,k:f64)->Result<Model,wsg_core::Error>{
 assert!(w0.is_finite() && w1.is_finite() && k.is_finite() && w0 >= 0. && w1 >= 0. && k >= 0., "toy fixture weights must be finite and nonnegative");
 let mut es=Vec::new();
 for (l,w) in [(0,w0),(1,w1)]{
  for i in 0..N-1{es.push((vert(l,i),vert(l,i+1),w));}
 }
 if k>0.{for i in 0..N{es.push((vert(0,i),vert(1,i),k));}}
 Model::new(2*N,&es,0.)
}
fn reference(w0:f64,w1:f64,k:f64,e:&[Event],r:&[usize],h:usize)->Vec<f64>{
 // Separate arrays for two fields; no graph adjacency/core computation.
 let (mut u,mut v)=([0.;N],[0.;N]);let(mut uo,mut vo)=([0.;N],[0.;N]);
 let mut out=Vec::new();
 for t in 0..h{
  let (mut un,mut vn)=([0.;N],[0.;N]);
  for i in 0..N{
   let before=i.saturating_sub(1);let after=(i+1).min(N-1);
   un[i]=2.*u[i]-uo[i]+w0*(u[before]+u[after]-2.*u[i])+k*(v[i]-u[i]);
   vn[i]=2.*v[i]-vo[i]+w1*(v[before]+v[after]-2.*v[i])+k*(u[i]-v[i]);
  }
  for ev in e.iter().filter(|ev|ev.delay==t){
   if ev.source<N{un[ev.source]+=ev.gain;}else{vn[ev.source-N]+=ev.gain;}
  }
  for &p in r{out.push(if p<N{un[p]}else{vn[p-N]});}
  uo=u;u=un;vo=v;v=vn;
 }out
}
fn err(a:&[f64],b:&[f64])->f64{
 assert_eq!(a.len(),b.len());a.iter().zip(b).map(|(&x,&y)|{assert!(x.is_finite()&&y.is_finite());(x-y).abs()}).fold(0.0,f64::max)
}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let s=[vert(0,2),vert(1,2),vert(0,21),vert(1,21)];
 let r=[vert(0,9),vert(1,9),vert(0,14),vert(1,14)];
 let mirror=(0..2*N).map(|i|vert(i/N,N-1-(i%N))).collect::<Vec<_>>();
 let swap=(0..2*N).map(|i|vert(1-i/N,i%N)).collect::<Vec<_>>();
 let mut overall=0.0f64;
 for (name,w0,w1,k) in [("symmetric",0.125,0.125,0.1),("asymmetric",0.125,0.18,0.1),("uncoupled",0.125,0.125,0.)]{
  let m=make(w0,w1,k)?;
  let gens=if w0==w1{vec![mirror.clone(),swap.clone()]}else{
   assert!(m.prepare(&s,&r,H,&[swap.clone()],Strategy::Composed,100000,20).is_err());vec![mirror.clone()]
  };
  let p=m.prepare(&s,&r,H,&gens,Strategy::Composed,100000,20)?;
  let mut max=0.0f64;
  for t in 0..12{
   let e=[Event{source:s[t%4],delay:t,gain:0.3},Event{source:s[(t+1)%4],delay:12+t,gain:-0.1}];
   let oracle=reference(w0,w1,k,&e,&r,H);let out=p.query(&m,&e)?;
   max=max.max(err(&oracle,&out));assert!(err(&oracle,&m.direct(&s,&r,H,&e)?)<1e-10);
  }
  println!("{name},group={},representatives={},solves={},logical={},max_error={max:.9e}",p.stats().automorphism_group_size,p.stats().representative_pairs,p.stats().solves,p.stats().logical_bytes);
  assert!(max<1e-10);overall=overall.max(max);
 }
 let k=0.125;let m=make(0.125,0.125,k)?;
 let all=(0..2*N).collect::<Vec<_>>();let r=[0,N];
 let e=all.iter().map(|&p|Event{source:p,delay:0,gain:if p<N{1.}else{-1.}}).collect::<Vec<_>>();
 let out=m.direct(&all,&r,H,&e)?;
 let theta=(1.-k).acos();
 let analytical=(0..H).flat_map(|t|{let a=((t+1)as f64*theta).sin()/theta.sin();[a,-a]}).collect::<Vec<_>>();
 let modal=err(&out,&analytical);assert!(modal<1e-10);
 let from=m.direct(&[0],&[N],3,&[Event{source:0,delay:0,gain:1.}])?;
 assert_eq!(from[0],0.);assert_eq!(from[1],k);
 let disconnected=make(0.125,0.125,0.)?;
 let z=disconnected.prepare(&[0],&[N],H,&[],Strategy::Zero,0,1)?;
 assert!(z.query(&disconnected,&[Event{source:0,delay:0,gain:1.}])?.iter().all(|&v|v==0.));
 println!("antisymmetric constant-position mode max_error={modal:.9e}; cross-component sample at tick1={:.9e}; uncoupled exact zero",from[1]);
 println!("PASS 36 independent coupled-chain cases, max error={overall:.9e}");
 Ok(())
}
