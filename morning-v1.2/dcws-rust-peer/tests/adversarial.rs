use dcws_exact_trial::*;
use dcws_exact_trial::difference::{DPlan,Mode,Distance,ExactCache,SupportDirect};

// Independent dense scalar recurrence, with integer common denominators.
// All arithmetic here is checked explicitly, separate from unit/direct.
fn oracle(m:&[Vec<i128>],h:usize,events:&[Event],r:&[usize])->Vec<i128>{
 let n=m.len(); let mut old=vec![0i128;n];let mut cur=vec![0i128;n];let mut out=vec![];
 for t in 0..h{
  let mut next=vec![0i128;n];
  for i in 0..n{
   let z=m[i].iter().zip(&cur).try_fold(0i128,|acc,(&a,&b)|acc.checked_add(a.checked_mul(b)?)).unwrap();
   next[i]=z.checked_sub((D*D).checked_mul(old[i]).unwrap()).unwrap();
  }
  for e in events.iter().filter(|e|e.delay==t){ next[e.source]=next[e.source].checked_add(e.gain.checked_mul(D.pow(t as u32)).unwrap()).unwrap(); }
  out.extend(r.iter().map(|&j|next[j]));old=cur;cur=next;
 }out
}
// Independent Floyd distances; do not use crate BFS.
fn distances(m:&[Vec<i128>])->Vec<Vec<usize>>{
 let n=m.len();let inf=n*4;let mut d=vec![vec![inf;n];n];
 for i in 0..n{for j in 0..n{if i==j{d[i][j]=0}else if m[i][j]!=0{d[i][j]=1}}}
 for k in 0..n{for i in 0..n{for j in 0..n{d[i][j]=d[i][j].min(d[i][k]+d[k][j]);}}} d
}
fn conv(v:usize,n:usize)->Distance{if v>=n*4{Distance::Infinite}else{Distance::Finite(v as u16)}}
fn verify(a:&[Vec<i128>],b:&[Vec<i128>],h:usize,s:&[usize],r:&[usize],ev:&[Event])->usize{
 let qa=Q::from_dense(a).unwrap();let qb=Q::from_dense(b).unwrap();
 let da=distances(a);let db=distances(b);let n=a.len();
 let truth=oracle(a,h,ev,r); assert_eq!(truth,direct(&qa,h,ev,r).unwrap());
 let mut checked=0;
 let (base,did_solve,zeros)=SupportDirect::prepare(&qa,s,r,h).unwrap().query(ev).unwrap();
 assert_eq!(base,truth);
 let live=(0..h).flat_map(|t|r.iter().map(move|&rx|(t,rx))).filter(|&(t,rx)|ev.iter().any(|e|e.delay<=t&&e.gain!=0&&da[e.source][rx]<=t-e.delay)).count();
 assert_eq!(zeros,h*r.len()-live);assert_eq!(did_solve,live>0);
 let c=ExactCache::prepare(&qa,s,r,h,None).unwrap();assert_eq!(c.query(ev).unwrap(),truth);checked+=2*truth.len();
 let brr=DPlan::prepare(&qa,&qb,s,r,h,Mode::CutoffBrr).unwrap();
 for &mode in &[Mode::Cutoff,Mode::CutoffBrr,Mode::Cone]{
  let p=DPlan::prepare(&qa,&qb,s,r,h,mode).unwrap();
  for &src in s{for &rx in r{
   let mut cutoff=n*4;
   for i in 0..n{for j in 0..n{if a[i][j]!=b[i][j]{cutoff=cutoff.min(db[src][j]+1+da[i][rx])}}}
   assert_eq!(p.support(src,rx).unwrap(),conv(da[src][rx],n));assert_eq!(p.cutoff(src,rx).unwrap(),conv(cutoff,n));
   let ea=oracle(a,h,&[Event{source:src,delay:0,gain:1}],&[rx]);
   let eb=oracle(b,h,&[Event{source:src,delay:0,gain:1}],&[rx]);
   for t in 0..h{
    if t<cutoff{assert_eq!(ea[t],eb[t]);assert_eq!(p.bound(src,rx,t).unwrap(),Some(0));}
    if t<da[src][rx]{assert_eq!(ea[t],0);}
    if let Some(v)=p.bound(src,rx,t).unwrap(){if mode==Mode::Cone{assert!(v<=brr.bound(src,rx,t).unwrap().unwrap());}assert!((ea[t]-eb[t]).abs()<=v,"pair bound {mode:?} s={src} r={rx} t={t}");}
    checked+=1;
   }
  }}
  for budget in [0,1,32,MAX_BUDGET]{
   let y=p.query(ev,budget).unwrap();assert_eq!(y.values.len(),truth.len());assert_eq!(y.raw_bounds.len(),truth.len());
   for (i,(&v,&z)) in y.values.iter().zip(&truth).enumerate(){
    let t=i/r.len();let e=(v-z).abs();assert!(e<=budget*D.pow(t as u32));
    if let Some(b)=y.raw_bounds[i]{assert!(e<=b)}else{assert_eq!(e,0);}
    checked+=1;
   }
  }
 }
 checked
}
fn circulant(n:usize,diag:i128,w:i128)->Vec<Vec<i128>>{
 let mut a=vec![vec![0;n];n];for i in 0..n{a[i][i]=diag;a[i][(i+1)%n]=w;a[(i+1)%n][i]=w;}a
}
#[test] fn independent_adversarial_graphs(){
 let mut total=0;
 let n=12;let h=16;let s=[0,3,7,11];let r=[11,6,0,4,8];let ev=s.iter().enumerate().map(|(i,&source)|Event{source,delay:i*3,gain:if i%2==0{MAX_GAIN}else{-MAX_GAIN}}).collect::<Vec<_>>();
 let b=circulant(n,10,2);
 for which in 0..4{
  let mut a=b.clone();
  match which{
   0=>{a[3][3]+=1;}, // diagonal-only, no deleted edge
   1=>{a[0][1]=0;a[1][0]=0;a[5][6]=0;a[6][5]=0;},// removal disconnects A
   2=>{a[0][6]=1;a[6][0]=1;},// smallest nonzero dyadic long edge
   _=>{a[3][4]=-2;a[4][3]=-2;},// sign flip, support unchanged
  }
  total+=verify(&a,&b,h,&s,&r,&ev);
 }
 // Disconnected surrogate with a new connecting edge, cancellation in A.
 let b=vec![vec![0;4];4];let mut a=b.clone();
 for (x,y,w) in [(0,1,1),(0,2,1),(1,3,1),(2,3,-1)]{a[x][y]=w;a[y][x]=w;}
 let ev=[Event{source:0,delay:0,gain:256}];let q=Q::from_dense(&a).unwrap();let qb=Q::from_dense(&b).unwrap();
 let p=DPlan::prepare(&q,&qb,&[0],&[3],6,Mode::Cutoff).unwrap();
 assert_eq!(oracle(&a,6,&ev,&[3])[2],0);
 assert_eq!(p.cutoff(0,3).unwrap(),Distance::Finite(2));
 assert_eq!(p.bound(0,3,2).unwrap(),None);
 assert!(p.query(&ev,0).unwrap().fallback_values>0);
 total+=verify(&a,&b,6,&[0,1],&[3,0],&ev);
 // Pseudo-random symmetric signed matrices, arbitrary sparse support.
 let mut state=20261229u64;
 let mut rand=|m:u64|{state=state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);((state>>32)%m)as usize};
 for it in 0..26{
  let n=5+it%6;let b=circulant(n,if it%2==0{0}else{5},if it%3==0{0}else{2});let mut a=b.clone();
  for _ in 0..5{let x=rand(n as u64);let y=rand(n as u64);let w=rand(7)as i128-3;a[x][y]=w;a[y][x]=w;}
  let s=(0..n).collect::<Vec<_>>();let ev=[Event{source:0,delay:0,gain:MAX_GAIN},Event{source:n-1,delay:2,gain:-MAX_GAIN},Event{source:0,delay:2,gain:1}];
  total+=verify(&a,&b,9,&s,&s,&ev);
 }
 println!("Independent exact checked coefficient/query values {total}");
}
#[test] fn invalid_contract_and_extreme_events(){
 let a=Q::from_dense(&[vec![64]]).unwrap();let b=Q::from_dense(&[vec![-64]]).unwrap();
 let h=MAX_H;let ev=(0..MAX_EVENTS).map(|i|Event{source:0,delay:i%h,gain:if i%2==0{MAX_GAIN}else{-MAX_GAIN}}).collect::<Vec<_>>();
 assert!(verify(&[vec![64]],&[vec![-64]],h,&[0],&[0],&ev)>0);
 for mode in [Mode::Cutoff,Mode::CutoffBrr,Mode::Cone]{
  let p=DPlan::prepare(&a,&b,&[0],&[0],h,mode).unwrap();
  assert!(DPlan::prepare(&a,&b,&[0,0],&[0],h,mode).is_err());
  assert!(DPlan::prepare(&a,&b,&[0],&[1],h,mode).is_err());
  assert!(p.cutoff(0,1).is_err()&&p.support(1,0).is_err()&&p.bound(0,0,h).is_err());
  assert!(p.query(&[Event{source:0,delay:0,gain:i128::MIN}],0).is_err());
  assert!(p.query(&ev,MAX_BUDGET+1).is_err());
  assert!(p.query(&[Event{source:1,delay:0,gain:1}],0).is_err());
  assert!(p.query(&[Event{source:0,delay:h,gain:1}],0).is_err());
  let cancel=[Event{source:0,delay:0,gain:MAX_GAIN},Event{source:0,delay:0,gain:-MAX_GAIN}];
  let y=p.query(&cancel,0).unwrap();assert!(y.values.iter().all(|&x|x==0));
 }
 assert!(matches!(Q::from_dense(&[vec![i128::MIN]]),Err(Error::Overflow)));
}


#[test] fn quotient_and_cache_model_contract(){
 let n=8;let h=12;let b=circulant(n,12,2);let mut a=b.clone();a[0][0]-=1;
 let qa=Q::from_dense(&a).unwrap();let qb=Q::from_dense(&b).unwrap();
 let s=[7,1,0];let r=[3,5,7,1,0];let reflect=(0..n).map(|x|(n-x)%n).collect::<Vec<_>>();
 let ev=[Event{source:7,delay:0,gain:512},Event{source:1,delay:3,gain:-256}];
 let c=ExactCache::prepare(&qa,&s,&r,h,Some(&reflect)).unwrap();
 assert_eq!(c.query(&ev).unwrap(),oracle(&a,h,&ev,&r));
 assert_eq!(c.query(&ev).unwrap(),oracle(&a,h,&ev,&r));
 let rotate=(0..n).map(|x|(x+1)%n).collect::<Vec<_>>();
 assert!(ExactCache::prepare(&qa,&s,&r,h,Some(&rotate)).is_err());
 // Exact object identity/lifetime: preparing a new model yields different result;
 // cannot pass model B into an old cache's query. Query refers only to borrowed A.
 let c2=ExactCache::prepare(&qb,&s,&r,h,Some(&rotate)).unwrap();
 assert_eq!(c2.query(&ev).unwrap(),oracle(&b,h,&ev,&r));
 assert_ne!(c.query(&ev).unwrap(),c2.query(&ev).unwrap());
 assert!(ExactCache::prepare(&qa,&s,&r,h,Some(&[0;8])).is_err());
 assert!(c.query(&[Event{source:2,delay:0,gain:1}]).is_err());
}

#[test]fn warm_key_and_sparse_refactor(){
 let n=12;let h=16;let b=circulant(n,12,2);let mut a=b.clone();a[0][6]=1;a[6][0]=1;let mut c=a.clone();c[0][6]=0;c[6][0]=0;c[1][1]-=1;
 let qa=Q::from_dense(&a).unwrap();let qb=Q::from_dense(&b).unwrap();let qc=Q::from_dense(&c).unwrap();
 let identical_b=qb.clone();let incompatible_a=Q::from_dense(&circulant(n,11,2)).unwrap();
 let s=[0,1,3];let r=[0,6,7];let ev=[Event{source:0,delay:0,gain:256},Event{source:1,delay:2,gain:-128}];
 let warm=WarmKernel::prepare(&qb,h).unwrap();assert_eq!(warm.logical_bytes(),n*h*16);
 for mode in [Mode::Cutoff,Mode::CutoffBrr,Mode::Cone]{
  for (m,mat) in [(&qa,&a),(&qc,&c)]{
   let p=DPlan::prepare_warm(m,&qb,&s,&r,h,mode,&warm).unwrap();
   let cold=DPlan::prepare(m,&qb,&s,&r,h,mode).unwrap();
   for &src in &s{for &rx in &r{for t in 0..h{assert_eq!(p.bound(src,rx,t),cold.bound(src,rx,t));}}}
   let ans=p.query(&ev,0).unwrap();let co=cold.query(&ev,0).unwrap();
   assert_eq!(ans.values,oracle(mat,h,&ev,&r));assert_eq!(ans.values,co.values);assert_eq!(ans.raw_bounds,co.raw_bounds);assert_eq!(ans.fallback_values,co.fallback_values);
  }
  assert!(DPlan::prepare_warm(&qa,&identical_b,&s,&r,h,mode,&warm).is_err());
  assert!(DPlan::prepare_warm(&qa,&incompatible_a,&s,&r,h,mode,&warm).is_err());
  assert!(DPlan::prepare_warm(&qa,&qb,&s,&r,h-1,mode,&warm).is_err());
 }
 assert!(WarmKernel::prepare(&qa,h).is_err());
 let p=SupportDirect::prepare(&qa,&s,&r,h).unwrap();
 assert_eq!(p.query_values(&ev).unwrap().0,oracle(&a,h,&ev,&r));
 assert_eq!(p.query_values(&[]).unwrap(),(vec![0;h*r.len()],false));
}
