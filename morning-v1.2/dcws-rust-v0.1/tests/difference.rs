use dcws_exact_trial::*;
use dcws_exact_trial::difference::*;
fn edge(a:&mut[Vec<i128>],u:usize,v:usize,w:i128){a[u][v]+=w;a[v][u]+=w;a[u][u]-=w;a[v][v]-=w;}
fn ring(n:usize,step:usize,w:i128)->Vec<Vec<i128>>{
 let mut a=vec![vec![0;n];n];for i in 0..n{a[i][i]=2*D;}
 for i in 0..n{edge(&mut a,i,(i+step)%n,w);}a
}
fn verify_case(a:&Q,b:&Q,h:usize)->(usize,usize,usize){
 let n=a.n();let all=(0..n).collect::<Vec<_>>();
 let c=DPlan::prepare(a,b,&all,&all,h,Mode::Cutoff).unwrap();
 let br=DPlan::prepare(a,b,&all,&all,h,Mode::CutoffBrr).unwrap();
 let cr=DPlan::prepare(a,b,&all,&all,h,Mode::Cone).unwrap();
 let ec=Plan::prepare_bidir(a,b,&all,&all,h).unwrap();
 let mut nz=0;let mut zero=0;let mut improve=0;
 for s in 0..n{let aa=unit(a,s,h).unwrap();let bb=unit(b,s,h).unwrap();
  for t in 0..h{for r in 0..n{
   let err=(aa[t][r]-bb[t][r]).abs();if aa[t][r]!=0{nz+=1;}
   if c.cutoff(s,r).unwrap().before(t){assert_eq!(err,0);zero+=1;}
   let v=br.bound(s,r,t).unwrap().unwrap();let w=cr.bound(s,r,t).unwrap().unwrap();
   assert!(err<=w&&w<=v&&v<=ec.pair_bound(s,r,t,Strategy::Bidirectional).unwrap());
   if w<v{improve+=1;}
   if c.support(s,r).unwrap().before(t){assert_eq!(aa[t][r],0);}
  }}
 }
 (nz,zero,improve)
}
#[test]fn cutoffs_and_cones_many_cases(){
 let mut counts=(0,0,0);let mut compared=0;
 for k in 0..15 {
  let n=8+k%8;let b=ring(n,1,1+(k%3) as i128);let mut a=b.clone();
  if k%3==0{edge(&mut a,0,3,1)}
  else if k%3==1{edge(&mut a,0,1,-1-(k%3) as i128)}
  else{a[0][0]-=1;}
  let b=Q::from_dense(&b).unwrap();let a=Q::from_dense(&a).unwrap();
  let x=verify_case(&a,&b,9);counts.0+=x.0;counts.1+=x.1;counts.2+=x.2;compared+=n*n*9;
 }
 // Disconnected circulant B; a single weak edge opens connection.
 let n=10;let b=ring(n,2,2);let mut a=b.clone();edge(&mut a,0,1,1);
 let b=Q::from_dense(&b).unwrap();let a=Q::from_dense(&a).unwrap();
 let x=verify_case(&a,&b,10);counts.0+=x.0;counts.1+=x.1;counts.2+=x.2;compared+=n*n*10;
 assert!(counts.2>0);
 println!("exact coefficients {compared}, truth nonzero {}, cutoff cert {}, extra cone tighten {}",counts.0,counts.1,counts.2);
}
#[test]fn weak_edges_and_infinite(){
 let n=12;let mut b=ring(n,1,2);
 // Every weak 1/32 long edge is actually present in both models.
 for x in 0..n{edge(&mut b,x,(x+4)%n,1);}
 let mut a=b.clone();a[0][0]-=1;
 let a=Q::from_dense(&a).unwrap();let b=Q::from_dense(&b).unwrap();
 let p=DPlan::prepare(&a,&b,&[0],&[4],5,Mode::Cone).unwrap();
 assert_eq!(p.support(0,4).unwrap(),Distance::Finite(1));
 assert_eq!(p.cutoff(0,4).unwrap(),Distance::Finite(2));
 let x=unit(&a,0,5).unwrap();let y=unit(&b,0,5).unwrap();
 assert_eq!(x[2][4]-y[2][4],-1);assert_eq!(x[1][4],y[1][4]);
 let mut b=vec![vec![0;4];4];for i in 0..4{b[i][i]=2*D;}let mut a=b.clone();a[0][0]-=1;
 let a=Q::from_dense(&a).unwrap();let b=Q::from_dense(&b).unwrap();
 let p=DPlan::prepare(&a,&b,&[0],&[0,1],5,Mode::Cone).unwrap();
 assert_eq!(p.cutoff(0,0).unwrap(),Distance::Finite(1));
 assert_eq!(p.cutoff(0,1).unwrap(),Distance::Infinite);
 assert_eq!(p.bound(0,1,4).unwrap(),Some(0));assert_eq!(p.support(0,1).unwrap(),Distance::Infinite);
}
#[test]fn actual_zero_overrides_surrogate_and_exact_baselines(){
 let n=14;let b=ring(n,1,2);let mut a=vec![vec![0;n];n];for i in 0..n{a[i][i]=2*D;}
 let b=Q::from_dense(&b).unwrap();let a=Q::from_dense(&a).unwrap();let s=[0];let r=[1,2,3];
 let ev=[Event{source:0,delay:0,gain:256}];let t=direct(&a,8,&ev,&r).unwrap();
 assert!(direct(&b,8,&ev,&r).unwrap().iter().any(|&x|x!=0));
 for mode in [Mode::Cutoff,Mode::CutoffBrr,Mode::Cone]{let p=DPlan::prepare(&a,&b,&s,&r,8,mode).unwrap();let z=p.query(&ev,0).unwrap();
  assert_eq!(z.values,t);assert_eq!(z.support_zero_values,24);assert_eq!(z.fallback_values,0);}
 let p=SupportDirect::prepare(&a,&s,&r,8).unwrap();let (z,solved,zero)=p.query(&ev).unwrap();
 assert_eq!(t,z);assert!(!solved);assert_eq!(zero,24);
 let p=ExactCache::prepare(&a,&s,&r,8,None).unwrap();assert_eq!(p.solves(),0);assert_eq!(p.query(&ev).unwrap(),t);
}
#[test]fn signed_delayed_queries_and_reject(){
 let n=40;let b=Q::ring(n,2,&[],&[]).unwrap();let a=Q::ring(n,2,&[(0,17,1)],&[]).unwrap();
 let s=[0,5,17];let r=[2,7,15,27];let h=16;
 let ev=[Event{source:0,delay:0,gain:256},Event{source:5,delay:2,gain:-1024},Event{source:17,delay:7,gain:MAX_GAIN}];
 let truth=direct(&a,h,&ev,&r).unwrap();
 for mode in [Mode::Cutoff,Mode::CutoffBrr,Mode::Cone]{
  let p=DPlan::prepare(&a,&b,&s,&r,h,mode).unwrap();
  for budget in [0,1,32,256,MAX_BUDGET]{
   let y=p.query(&ev,budget).unwrap();
   for i in 0..truth.len(){
    let error=(y.values[i]-truth[i]).abs();assert!(error<=budget*denom(i/r.len()).unwrap());
    if let Some(v)=y.raw_bounds[i]{assert!(error<=v)}else{assert_eq!(error,0);}
   }
  }
  assert!(p.cutoff(n,2).is_err());assert!(p.bound(0,n,0).is_err());assert!(p.bound(0,2,h).is_err());
  assert!(p.query(&[Event{source:1,delay:0,gain:1}],0).is_err());
  assert!(p.query(&ev,-1).is_err());
 }
 assert!(DPlan::prepare(&b,&a,&s,&r,h,Mode::Cone).is_err());
 let p=SupportDirect::prepare(&a,&s,&r,h).unwrap();assert_eq!(p.query(&ev).unwrap().0,truth);
 let reflect=(0..n).map(|x|(17+n-x)%n).collect::<Vec<_>>();
 let p=ExactCache::prepare(&a,&s,&r,h,Some(&reflect)).unwrap();assert_eq!(p.query(&ev).unwrap(),truth);
 let bad=(0..n).map(|x|(x+1)%n).collect::<Vec<_>>();assert!(ExactCache::prepare(&a,&s,&r,h,Some(&bad)).is_err());
}
#[test]fn warm_kernel_contract(){
 let b=Q::ring(32,2,&[],&[]).unwrap();let b_other=b.clone();let a=Q::ring(32,2,&[(0,9,1)],&[]).unwrap();
 let warm=WarmKernel::prepare(&b,12).unwrap();let s=[0,4];let r=[5,12];
 assert!(DPlan::prepare_warm(&a,&b_other,&s,&r,12,Mode::Cone,&warm).is_err());
 assert!(DPlan::prepare_warm(&a,&b,&s,&r,11,Mode::Cone,&warm).is_err());
 let e=[Event{source:0,delay:0,gain:256},Event{source:4,delay:2,gain:-128}];
 for mode in [Mode::Cutoff,Mode::CutoffBrr,Mode::Cone]{
  let cold=DPlan::prepare(&a,&b,&s,&r,12,mode).unwrap();let p=DPlan::prepare_warm(&a,&b,&s,&r,12,mode,&warm).unwrap();
  let x=cold.query(&e,32).unwrap();let y=p.query(&e,32).unwrap();assert_eq!(x.values,y.values);assert_eq!(x.raw_bounds,y.raw_bounds);
 }
 let p=SupportDirect::prepare(&a,&s,&r,12).unwrap();assert_eq!(p.query_values(&e).unwrap().0,direct(&a,12,&e,&r).unwrap());
}
