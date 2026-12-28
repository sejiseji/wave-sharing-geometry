// Independent numerical review; closed, fixed, linear scalar network.
use std::{collections::{BTreeMap,BTreeSet,VecDeque},time::Instant};
const W:usize=76; const H:usize=48; const N:usize=W*H; const STEPS:usize=180;
fn id(x:usize,y:usize)->usize{y*W+x}
fn mirror(p:usize)->usize{id(p%W,H-1-p/W)}
#[derive(Clone)]
struct Graph{open:Vec<bool>,adj:Vec<Vec<(usize,f64)>>,gamma:f64}
impl Graph {
 fn new(slit:Option<usize>,gamma:f64,heterogeneous:bool,asym:bool)->Self {
  let mut open=vec![true;N]; let mut adj=vec![vec![];N]; let mut material=vec![0.16;N];
  for y in 0..H{for x in 0..W {
   let p=id(x,y);
   if let Some(s)=slit {if x==30 && (y<H/2-s/2 || y>=H/2+s/2) {open[p]=false;}}
   if heterogeneous{ material[p] = if x<37 {0.12} else {0.22}; }
   if asym && x>=44 && y>=9 && y<=15 {material[p]=0.09;}
  }}
  for y in 0..H {for x in 0..W {
   let p=id(x,y);if !open[p]{continue}
   for q in [if x+1<W {Some(id(x+1,y))}else{None},if y+1<H{Some(id(x,y+1))}else{None}].into_iter().flatten(){
    if !open[q]{continue} let w=2.*material[p]*material[q]/(material[p]+material[q]);
    adj[p].push((q,w)); adj[q].push((p,w));
   }
  }}
  let m=Self{open,adj,gamma};assert!(m.certify().is_ok());m
 }
 // Certify positive symmetric weights, row-sum zero by construction and a
 // Gershgorin/energy sufficient bound on the eigenvalues of stiffness.
 fn certify(&self)->Result<f64,&'static str>{
  if self.open.len()!=N||self.adj.len()!=N||!self.gamma.is_finite()||self.gamma<0. {return Err("invalid specification");}
  let mut degmax=0_f64;
  for p in 0..N{
   if !self.open[p]&&!self.adj[p].is_empty(){return Err("blocked edge");}
   let mut seen=BTreeSet::new();let mut sum=0.;
   for &(q,w) in &self.adj[p]{
    if q>=N||q==p||!self.open[q]||!w.is_finite()||w<=0.||!seen.insert(q){return Err("invalid edge");}
    if !self.adj[q].iter().any(|&(r,v)|r==p&&v.to_bits()==w.to_bits()){return Err("asymmetric edge");}
    sum+=w;
   }
   degmax=degmax.max(sum);
  }
  let l=2.*degmax;let b=l+self.gamma*l*l;
  if !b.is_finite()||b>=4. {return Err("CFL insufficient");}
  Ok(b)
 }
 fn cert_mirror(&self)->bool {
  (0..N).all(|p|self.open[p]==self.open[mirror(p)]&&self.adj[p].len()==self.adj[mirror(p)].len()&&
   self.adj[p].iter().all(|&(q,w)| self.adj[mirror(p)].iter().any(|&(v,z)| mirror(q)==v&&w.to_bits()==z.to_bits())))
 }
 fn lap(&self,u:&[f64],out:&mut[f64]){
  for (p,es) in self.adj.iter().enumerate(){out[p]=es.iter().map(|&(q,w)|w*(u[q]-u[p])).sum();}
 }
 fn apply_stiffness(&self,u:&[f64],l:&mut[f64],k:&mut[f64]){
  self.lap(u,l);
  if self.gamma==0.{for i in 0..N{k[i]=-l[i];}}
  else {self.lap(l,k);for i in 0..N{k[i]=-l[i]+self.gamma*k[i];}}
 }
 fn distances(&self,s:usize)->Vec<usize>{
  let mut out=vec![usize::MAX;N];out[s]=0;let mut q=VecDeque::from([s]);
  while let Some(p)=q.pop_front(){for &(v,_) in &self.adj[p]{if out[v]==usize::MAX{out[v]=out[p]+1;q.push_back(v);}}}out
 }
 fn lower(&self,d:usize,h:usize)->usize{if d==usize::MAX{h}else{d.div_ceil(if self.gamma==0.{1}else{2}).min(h)}}
}
#[derive(Clone,Copy)]struct Event{source:usize,time:usize,gain:f64}
fn run(m:&Graph,es:&[Event],r:&[usize],h:usize)->Vec<f64>{
 let mut old=vec![0.;N]; let mut u=old.clone();let mut next=u.clone();let mut l=u.clone();let mut k=u.clone();
 let mut out=Vec::with_capacity(r.len()*h);
 let mut events=vec![vec![];h];for &e in es{assert!(e.time<h&&m.open[e.source]&&e.gain.is_finite());events[e.time].push(e);}
 for et in events{
  m.apply_stiffness(&u,&mut l,&mut k);
  for i in 0..N{next[i]=2.*u[i]-old[i]-k[i];}
  for e in et{next[e.source]+=e.gain;}
  for &p in r{out.push(next[p]);}
  std::mem::swap(&mut old,&mut u);std::mem::swap(&mut u,&mut next);
 }out
}
fn impulse(m:&Graph,s:usize,r:&[usize],h:usize)->Vec<f64>{run(m,&[Event{source:s,time:0,gain:1.}],r,h)}
fn err(a:&[f64],b:&[f64])->f64{assert_eq!(a.len(),b.len());let mut e=0_f64;for (&x,&y) in a.iter().zip(b){assert!(x.is_finite()&&y.is_finite());e=e.max((x-y).abs());}e}
fn peak(a:&[f64])->f64{a.iter().map(|x|x.abs()).fold(0.,f64::max)}
fn pulse(source:usize,offset:usize,gain:f64)->Vec<Event>{
 (0..21).map(|i|{let z=(i as f64-10.)/3.5;Event{source,time:i+offset,gain:gain*(1.-z*z)*(-0.5*z*z).exp()}}).collect()
}
struct Row{start:usize,trace:Vec<f64>}
type Key=(usize,usize);
fn key(s:usize,r:usize,mirror_ok:bool)->Key {
 let a=if mirror_ok{r.min(mirror(r))}else{r};
 let b=if mirror_ok&&r!=a{mirror(s)}else{s};
 (a,b)
}
fn comparison(m:&Graph,label:&str){
 let s=[id(8,10),id(8,37),id(12,14),id(12,33),id(16,18),id(16,29),id(20,20),id(20,27)];
 let r=[id(54,15),id(54,32),id(58,10),id(58,37)];
 let es:Vec<_>=s.iter().enumerate().flat_map(|(i,&p)|pulse(p,i*3,1./(i+1)as f64)).collect();
 let t=Instant::now();let oracle=run(m,&es,&r,STEPS);let t_direct=t.elapsed().as_secs_f64()*1000.;
 // Dense reference impulse responses by source, source-major and time-major within.
 let t=Instant::now();let full:Vec<_>=s.iter().map(|&p|impulse(m,p,&r,STEPS)).collect();let t_dense=t.elapsed().as_secs_f64()*1000.;
 let mr=m.cert_mirror();assert!(m.certify().is_ok());
 let t=Instant::now(); let mut req=BTreeMap::<usize,BTreeSet<usize>>::new();
 for &p in &s{for &q in &r{let (a,b)=key(p,q,mr);req.entry(a).or_default().insert(b);}}
 let mut cache=BTreeMap::<Key,Row>::new();let mut solves=0;
 for (a,bs) in req {
  let d=m.distances(a);
  let active:Vec<_>=bs.iter().copied().filter(|&b|m.lower(d[b],STEPS)<STEPS).collect();
  let dense=if active.is_empty(){vec![]}else{solves+=1;impulse(m,a,&active,STEPS)};
  for b in bs{let start=m.lower(d[b],STEPS);let trace=if start==STEPS{vec![]}else{
   let j=active.iter().position(|&x|x==b).unwrap();
   for k in 0..start{assert_eq!(dense[k*active.len()+j],0.);}
   (start..STEPS).map(|k|dense[k*active.len()+j]).collect()
  };cache.insert((a,b),Row{start,trace});}
 }
 let t_cache=t.elapsed().as_secs_f64()*1000.;
 let mut maxpair=0_f64;let mut omitted_count=0;
 for (i,&p) in s.iter().enumerate(){let d=m.distances(p);for (j,&q) in r.iter().enumerate(){
  let k=key(p,q,mr);let row=&cache[&k];assert_eq!(row.start,m.lower(d[q],STEPS));
  for t in 0..STEPS{let v=full[i][t*r.len()+j];if t<row.start{assert_eq!(v,0.);omitted_count+=1;}else{maxpair=maxpair.max((v-row.trace[t-row.start]).abs());}}
 }}
 let t=Instant::now();let mut out=vec![0.;STEPS*r.len()];for e in &es{for (j,&q) in r.iter().enumerate(){let row=&cache[&key(e.source,q,mr)];for (k,&v) in row.trace.iter().enumerate(){let t=e.time+row.start+k;if t>=STEPS{break}out[t*r.len()+j]+=v*e.gain;}}}let t_query=t.elapsed().as_secs_f64()*1000.;
 let err=err(&out,&oracle);assert!(maxpair<1.0e-12&&err<1.0e-12);
 let bytes=cache.values().map(|r|8*r.trace.len()).sum::<usize>();
 println!("{label},{},{:.6},{},{},{},{},{},{:.9e},{:.9e},{:.9e},{:.4},{:.4},{:.4},{:.4}",mr,m.certify().unwrap(),s.len(),solves,8*STEPS*s.len()*r.len(),bytes,omitted_count,maxpair,err,peak(&oracle),t_direct,t_dense,t_cache,t_query);
}
fn energy(m:&Graph,u:&[f64],v:&[f64],l:&mut[f64],k:&mut[f64])->f64{
 m.apply_stiffness(u,l,k);
 0.5*(u.iter().zip(v).map(|(&x,&y)|(x-y)*(x-y)).sum::<f64>()+v.iter().zip(k.iter()).map(|(&x,&y)|x*y).sum::<f64>())
}
fn test_energy(m:&Graph)->f64{
 // Zero velocity (no net accelerating force); nonzero mixed spatial modes.
 let mut u:Vec<f64>=(0..N).map(|p|if m.open[p]{((p*31%143) as f64-71.)/71.}else{0.}).collect();
 let mut old=u.clone();let mut next=vec![0.;N];let mut l=next.clone();let mut k=next.clone();
 let base=energy(m,&u,&old,&mut l,&mut k);let mut drift=0_f64;
 for _ in 0..300{m.apply_stiffness(&u,&mut l,&mut k);for p in 0..N{next[p]=2.*u[p]-old[p]-k[p];}
  std::mem::swap(&mut old,&mut u);std::mem::swap(&mut u,&mut next);
  drift=drift.max((energy(m,&u,&old,&mut l,&mut k)-base).abs()/base);
 }assert!(drift<1.0e-11);drift
}
fn test_modes(){
 // Uniform Neumann path (constant in y). Analytic eigenvalue of weighted discrete Laplacian.
 for gamma in [0.,0.35]{let m=Graph::new(None,gamma,false,false);for k in [2,19,37] {
  let theta=k as f64*std::f64::consts::PI/W as f64;let lambda=0.32*(1.-theta.cos());let stiff=lambda+gamma*lambda*lambda;
  let om=(1.-stiff/2.).acos();let spatial:Vec<_>=(0..N).map(|p|(theta*(p%W) as f64+theta/2.).cos()).collect();
  let mut u=spatial.clone();let mut old:Vec<_>=spatial.iter().map(|&x|x*om.cos()).collect();let mut next=vec![0.;N];let mut l=next.clone();let mut kbuf=next.clone();
  let mut error=0_f64;
  for t in 1..100{m.apply_stiffness(&u,&mut l,&mut kbuf);for p in 0..N{next[p]=2.*u[p]-old[p]-kbuf[p];error=error.max((next[p]-spatial[p]*(om*t as f64).cos()).abs());}
   std::mem::swap(&mut old,&mut u);std::mem::swap(&mut u,&mut next);
  }assert!(error<1.0e-11);
  println!("mode gamma={gamma} k={k} omega={om:.9} maxerror={error:.3e}");
 }}
}
fn test_interface(){
 // An interface on x=37; reflected component visible in difference against
 // homogeneous reference matching the source-side coefficient (0.12).
 let layered=Graph::new(None,0.,true,false);
 let mut uniform=layered.clone();for es in &mut uniform.adj{for (_,w) in es{*w=0.12;}}
 let p=id(24,24);let r=[id(24,24),id(43,24)];
 let e=pulse(p,0,1.);
 let a=run(&layered,&e,&r,160);let b=run(&uniform,&e,&r,160);
 // causality: earliest influence on p from interface requires a round trip
 // across the changed-edge endpoints. Difference shown only as model scattering.
 let early=(0..20).map(|t|(a[t*2]-b[t*2]).abs()).fold(0.,f64::max);
 let late=(65..160).map(|t|(a[t*2]-b[t*2]).abs()).fold(0.,f64::max);
 let trans=(0..160).map(|t|a[t*2+1].abs()).fold(0.,f64::max);
 assert!(early<1.0e-12&&late>1.0e-6&&trans>1.0e-6);
 println!("interface early_difference={early:.3e} later_scattering_difference={late:.3e} transmitted_peak={trans:.3e}");
}
fn test_slit(){
 let m=Graph::new(Some(4),0.,true,false);let b=Graph::new(Some(0),0.,true,false);
 let s=id(16,24);let r=[id(42,12),id(46,24)];let e=pulse(s,0,1.);
 let a=run(&m,&e,&r,180);let z=run(&b,&e,&r,180);
 let p=(0..180).map(|t|a[t*2].abs()).fold(0.,f64::max);assert!(p>1.0e-6&&peak(&z)==0.);
 println!("slit off_axis_peak={p:.3e} closed_wall_peak={:.3e}",peak(&z));
}
fn main(){
 println!("fixture,mirror,CFL_upper,full_solves,shared_solves,full_wave_B,shared_wave_B,zero_samples,pair_err,output_err,output_peak,direct_ms,dense_ms,shared_ms,query_ms");
 for (name,m) in [
  ("layered",Graph::new(Some(6),0.,true,false)),
  ("layered_dispersive",Graph::new(Some(6),0.35,true,false)),
  ("asymmetric",Graph::new(Some(6),0.,true,true)),
  ("closed",Graph::new(Some(0),0.35,true,false))
 ]{
  for _ in 0..3{comparison(&m,name);}
  println!("energy {name} relative_drift={:.3e}",test_energy(&m));
 }
 test_modes();test_interface();test_slit();
 let mut bad=Graph::new(Some(6),0.,true,false);bad.adj[id(5,5)][0].1*=1.01;
 assert!(bad.certify().is_err());let mut cfl=Graph::new(Some(6),0.35,true,false);for e in &mut cfl.adj{for (_,w) in e{*w*=4.;}}assert!(cfl.certify().is_err());
 println!("negative asymmetric_edge and failed_CFL correctly rejected");
}
