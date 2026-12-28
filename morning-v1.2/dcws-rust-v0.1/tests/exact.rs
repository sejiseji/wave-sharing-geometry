use dcws_exact_trial::*;
#[test]fn duhamel_and_bounds(){
 let mut checked=0;for k in 0..20{
  let n=8+k%9;let h=9;let b=Q::ring(n,1+k as i128%4,&[],&[]).unwrap();
  let a=Q::ring(n,1+k as i128%4,&[(k%n,(k+3)%n,1+k as i128%2)],&[((k+1)%n,-1)]).unwrap();
  let s=(0..n).collect::<Vec<_>>();let plan=Plan::prepare(&a,&b,&s,h).unwrap();
  for &x in &s{
   checked+=check_identity(&a,&b,x,h).unwrap();
   let aa=unit(&a,x,h).unwrap();let bb=unit(&b,x,h).unwrap();
   for t in 0..h{for r in 0..n{
    assert_eq!(bb[t][r],plan.surrogate(x,r,t).unwrap());let err=(aa[t][r]-bb[t][r]).abs();
    assert!(err<=plan.bound(x,t,Strategy::Global).unwrap());assert!(err<=plan.bound(x,t,Strategy::Residual).unwrap());
    assert!(err<=plan.pair_bound(x,r,t,Strategy::Bidirectional).unwrap());
   }}
  }
 }println!("exact identity and certificate comparisons {checked}");
}
#[test]fn delayed_gain_and_fallback(){
 let n=128;let h=16;let b=Q::ring(n,2,&[],&[]).unwrap();let a=Q::ring(n,2,&[(0,37,1)],&[]).unwrap();
 let ss=[0,1,37,65,72];let p=Plan::prepare(&a,&b,&ss,h).unwrap();let rec=[0,37,64,65,70];
 let far=[Event{source:65,delay:0,gain:256},Event{source:72,delay:4,gain:-256}];
 let near=[Event{source:0,delay:0,gain:256},Event{source:37,delay:3,gain:-128},Event{source:1,delay:5,gain:MAX_GAIN}];
 let f=p.query(&far,&rec,0,Strategy::Residual).unwrap();assert_eq!(f.fallback_ticks,0);assert_eq!(f.values,direct(&a,h,&far,&rec).unwrap());
 assert!(p.query(&far,&rec,0,Strategy::Global).unwrap().fallback_ticks>0);
 let d=direct(&a,h,&near,&rec).unwrap();
 for budget in [0,1,32,256,MAX_BUDGET]{for st in [Strategy::Global,Strategy::Residual,Strategy::Min]{
  let y=p.query(&near,&rec,budget,st).unwrap();for t in 0..h{for i in 0..rec.len(){
   let err=(y.values[t*rec.len()+i]-d[t*rec.len()+i]).abs();assert!(err<=budget*denom(t).unwrap());assert!(err<=y.bounds[t*rec.len()+i]);
  }}
 }}
}
#[test]fn reject_and_overflow(){
 assert!(Q::from_dense(&[vec![0,1],vec![0,0]]).is_err());assert!(Q::from_dense(&[vec![65]]).is_err());
 assert!(matches!(Q::from_dense(&[vec![i128::MIN]]),Err(Error::Overflow)));
 let b=Q::ring(16,2,&[],&[]).unwrap();let a=Q::ring(16,2,&[(0,7,1)],&[]).unwrap();
 assert!(matches!(Plan::prepare(&b,&a,&[0],8),Err(Error::NonCirculant)));
 assert!(Plan::prepare(&a,&b,&[0,0],8).is_err());assert!(Plan::prepare(&a,&b,&[0],MAX_H+1).is_err());
 let p=Plan::prepare(&a,&b,&[0],8).unwrap();
 assert!(matches!(p.query(&[Event{source:1,delay:0,gain:1}],&[0],0,Strategy::Min),Err(Error::MissingSource)));
 assert!(p.query(&[Event{source:0,delay:8,gain:1}],&[0],0,Strategy::Min).is_err());
 assert!(p.query(&[Event{source:0,delay:0,gain:MAX_GAIN+1}],&[0],0,Strategy::Min).is_err());
 assert!(p.query(&[],&[0],MAX_BUDGET+1,Strategy::Min).is_err());
}
#[test]fn no_defect_and_exact_zero(){
 let b=Q::ring(32,3,&[],&[]).unwrap();let p=Plan::prepare(&b,&b,&[0],16).unwrap();
 let e=[Event{source:0,gain:MAX_GAIN,delay:0}];let rec=[0,1,16,17];let y=p.query(&e,&rec,0,Strategy::Min).unwrap();
 assert_eq!(y.fallback_ticks,0);assert_eq!(y.values,direct(&b,16,&e,&rec).unwrap());assert!(y.bounds.iter().all(|x|*x==0));
}

#[test]fn bidirectional_certifies_far_receivers(){
 let n=128;let b=Q::ring(n,2,&[],&[]).unwrap();let a=Q::ring(n,2,&[(0,37,1)],&[]).unwrap();
 let sources=[0,37];let receivers=[0,37,63,70,85];let h=16;
 let p=Plan::prepare_bidir(&a,&b,&sources,&receivers,h).unwrap();
 let ev=[Event{source:0,delay:0,gain:256},Event{source:37,delay:3,gain:-128}];
 let truth=direct(&a,h,&ev,&receivers).unwrap();let u=p.query(&ev,&receivers,0,Strategy::Min).unwrap();
 let v=p.query(&ev,&receivers,0,Strategy::Bidirectional).unwrap();assert!(v.fallback_values<u.fallback_values);
 for (i,&x) in v.values.iter().enumerate(){assert_eq!(x,truth[i]);}
 for t in 0..h{for &r in &receivers{
  let x=unit(&a,0,h).unwrap();let y=unit(&b,0,h).unwrap();
  assert!((x[t][r]-y[t][r]).abs()<=p.pair_bound(0,r,t,Strategy::Bidirectional).unwrap());
 }}
 assert!(matches!(p.query(&ev,&[11],0,Strategy::Bidirectional),Err(Error::MissingReceiver)));
 assert!(matches!(p.query(&[Event{source:70,delay:0,gain:1}],&receivers,0,Strategy::Bidirectional),Err(Error::MissingSource)));
}

#[test]fn forced_matches_independent_event_sum(){
 let n=12;let h=16;let a=Q::ring(n,2,&[(0,5,1)],&[(9,-2)]).unwrap();
 let ev=[Event{source:0,delay:0,gain:MAX_GAIN},Event{source:5,delay:1,gain:-MAX_GAIN},
 Event{source:8,delay:7,gain:256},Event{source:0,delay:7,gain:-128}];
 let r=(0..n).collect::<Vec<_>>();let d=direct(&a,h,&ev,&r).unwrap();
 let kernels=ev.iter().map(|e|unit(&a,e.source,h-e.delay).unwrap()).collect::<Vec<_>>();
 for t in 0..h{for j in 0..n{
  let expected=ev.iter().zip(&kernels).filter(|(e,_)|e.delay<=t).map(|(e,k)|e.gain*k[t-e.delay][j]*denom(e.delay).unwrap()).sum::<i128>();
  assert_eq!(d[t*n+j],expected);
 }}
 let b=Q::ring(n,2,&[],&[]).unwrap();let p=Plan::prepare_global(&a,&b,&[0],h).unwrap();
 assert!(matches!(p.query(&[],&[0],0,Strategy::Residual),Err(Error::MissingCertificate)));
}

#[test]fn endpoint_contract_and_nonzero_certificate(){
 let n=128;let h=16;let b=Q::ring(n,2,&[],&[]).unwrap();let a=Q::ring(n,2,&[(0,37,1)],&[]).unwrap();
 let ss=[10,27];let r=[16,18,20,21];let ev=[Event{source:10,delay:0,gain:256},Event{source:27,delay:3,gain:-128}];
 let p=Plan::prepare_bidir(&a,&b,&ss,&r,h).unwrap();let truth=direct(&a,h,&ev,&r).unwrap();
 assert!(truth.iter().any(|&x|x!=0));
 let v=p.query(&ev,&r,0,Strategy::Bidirectional).unwrap();assert_eq!(v.fallback_values,0);assert_eq!(v.values,truth);
 assert!(p.query(&ev,&r,0,Strategy::Residual).unwrap().fallback_values>0);
 for st in [Strategy::Global,Strategy::Residual,Strategy::Min,Strategy::Bidirectional]{
  assert!(matches!(p.pair_bound(10,n,0,st),Err(Error::Invalid)));
  assert!(matches!(p.pair_bound(16,16,0,st),Err(Error::MissingSource)));
 }
}
