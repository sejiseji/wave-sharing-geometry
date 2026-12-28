use tdcws_overlay::{Schedule,direct,observe,Overlay,Error};
use std::sync::Arc;
type Raw=Vec<Vec<(usize,usize,i64)>>;
type Key=(usize,usize);
type Query=(usize,usize,usize,usize);
// Independent dense recurrence on a raw time-indexed matrix, without sparse scatter,
// cache, previous revision, support propagation, or overlay machinery.
fn oracle(raw:&Raw,n:usize,queries:&[Query])->Vec<i128>{
 let mut out=vec![];
 for &(s,d,r,t) in queries{
  let mut cur=vec![0i128;n];let mut old=vec![0i128;n];cur[s]=1;
  for q in d..t{
   let mut a=vec![vec![0i128;n];n];for &(x,y,w)in &raw[q]{a[x][y]=w as i128;}
   let next=(0..n).map(|x|a[x].iter().zip(&cur).try_fold(0i128,|acc,(&v,&y)|acc.checked_add(v.checked_mul(y)?)).unwrap().checked_sub(16i128.checked_mul(old[x]).unwrap()).unwrap()).collect::<Vec<_>>();
   old=cur;cur=next;
  }out.push(cur[r]);
 }out
}
fn queries(n:usize,h:usize,keys:&[Key])->Vec<Query>{
 let mut q=vec![];for &(s,d) in keys{for t in d..=h{for r in 0..n{q.push((s,d,r,t));}}}q
}
fn chk(o:&Overlay,raw:&Raw,n:usize,q:&[Query])->usize{
 let expected=oracle(raw,n,q);
 let actual=q.iter().map(|&(s,d,r,t)|o.get(s,d,r,t).unwrap()).collect::<Vec<_>>();
 assert_eq!(actual,expected);assert_eq!(o.nonzero_samples(),actual.iter().filter(|&&v|v!=0).count());
 let m=o.memory();assert_eq!(m.base_value_bytes,q.len()*16);assert!(m.chain_patch_capacity_bytes>=m.chain_patch_payload_bytes);
 expected.len()
}
fn edit(raw:&mut Raw,q:usize,r:usize,c:usize,w:i64){raw[q].retain(|&(x,y,_)|!(x==r&&y==c));if w!=0{raw[q].push((r,c,w));}}
#[test]fn dirty_unchanged_revert_and_branch(){
 let n=4;let h=7;
 let b=vec![vec![(1,0,1),(2,1,2),(3,2,-1),(0,3,3)];h];
 let mut a=b.clone();edit(&mut a,0,1,0,0);
 let mut c=a.clone();edit(&mut c,6,0,3,-2);
 let mut d=c.clone();edit(&mut d,0,1,0,1);
 let bq=Schedule::new(n,b.clone()).unwrap();let aq=Schedule::new(n,a.clone()).unwrap();let cq=Schedule::new(n,c.clone()).unwrap();let dq=Schedule::new(n,d.clone()).unwrap();
 let keys=(0..=h).flat_map(|d|(0..n).map(move|s|(s,d))).collect::<Vec<_>>();let q=queries(n,h,&keys);
 let root=Overlay::from_cache(direct(&bq,&keys).unwrap());
 let (one,_)=root.update(&bq,&aq).unwrap();assert_eq!(root.get(0,0,1,1),Some(1));assert_eq!(one.get(0,0,1,1),Some(0));
 let(two,_)=one.update(&aq,&cq).unwrap();assert_eq!(two.get(0,0,1,1),Some(0)); // prior dirty now untouched
 let(three,_)=two.update(&cq,&dq).unwrap();assert_eq!(three.get(0,0,1,1),Some(1)); // prior zero returns nonzero
 for (o,raw) in [(&root,&b),(&one,&a),(&two,&c),(&three,&d)]{chk(o,raw,n,&q);}
 let comp=three.materialize();chk(&comp,&d,n,&q);assert_eq!(comp.memory().depth,0);assert_eq!(comp.memory().chain_patch_entries,0);
 // Old branch retained and still exact; materialization creates new base bank.
 let (branch,_)=one.update(&aq,&bq).unwrap();chk(&branch,&b,n,&q);chk(&two,&c,n,&q);
 assert!(matches!(three.update(&dq,&bq),Err(Error::DepthLimit)));
 assert!(matches!(two.update(&aq,&bq),Err(Error::WrongOrigin)));
 let same=Schedule::new(n,d.clone()).unwrap();assert!(matches!(comp.update(&same,&bq),Err(Error::WrongOrigin)));
 let (restored,_)=comp.update(&dq,&bq).unwrap();chk(&restored,&b,n,&q);
 let (noop,st)=restored.update(&bq,&bq).unwrap();assert_eq!(st.changed,0);assert_eq!(st.possible_changed,0);assert_eq!(noop.memory().chain_patch_entries,restored.memory().chain_patch_entries);chk(&noop,&b,n,&q);
 assert!(matches!(comp.update(&dq,&Schedule::new(n,vec![]).unwrap()),Err(Error::Incompatible)));
 assert_eq!(root.get(0,0,n,0),None);assert_eq!(root.get(0,0,0,h+1),None);
}
#[test]fn independent_seeded_revision_oracle(){
 let mut z=20261229u64;let mut rng=||{z=z.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);(z>>32)as usize};
 let mut checks=0usize;
 for _ in 0..30{
  let n=3+rng()%4;let h=4+rng()%6;
  let mut raw=vec![vec![];h];for q in 0..h{for r in 0..n{for c in 0..n{let w=(rng()%7)as i64-3;if w!=0{raw[q].push((r,c,w));}}}}
  let mut origin=Schedule::new(n,raw.clone()).unwrap();
  let keys=(0..=h).flat_map(|d|(0..n).map(move|s|(s,d))).collect::<Vec<_>>();let q=queries(n,h,&keys);
  let mut o=Overlay::from_cache(direct(&origin,&keys).unwrap());checks+=chk(&o,&raw,n,&q);
  for j in 0..7{
   if o.memory().depth==3{o=o.materialize();checks+=chk(&o,&raw,n,&q);}
   let previous=o.clone();let raw_previous=raw.clone();
   for _ in 0..(1+rng()%8){let t=rng()%h;let r=rng()%n;let c=rng()%n;let w=(rng()%9)as i64-4;edit(&mut raw,t,r,c,w);}
   if j==3{raw=raw_previous.clone();} // no-op generation still provenance/depth
   let next=Schedule::new(n,raw.clone()).unwrap();
   let (out,st)=o.update(&origin,&next).unwrap();
   checks+=chk(&out,&raw,n,&q);checks+=chk(&previous,&raw_previous,n,&q);
   let old=oracle(&raw_previous,n,&q);let now=oracle(&raw,n,&q);
   let actual=old.iter().zip(&now).filter(|(a,b)|*a!=*b).count();
   assert_eq!(st.changed,actual);assert_eq!(st.samples,q.len());assert_eq!(st.samples,st.possible_changed+st.reused_nonzero+st.reused_zero);
   assert!(st.changed<=st.possible_changed);assert_eq!(out.memory().chain_patch_entries,o.memory().chain_patch_entries+actual);
   assert_eq!(observe(&next,&q).unwrap(),now);checks+=q.len();
   o=out;origin=next;
  }
 }
 println!("independent dense finite-schedule coefficient checks {checks}");
}

#[test]fn temporal_order_no_reciprocity_after_compaction(){
 // Each normalized Q is a symmetric orthogonal permutation; Qnum=4Q.
 let x=vec![(1,0,4),(0,1,4),(2,2,4)];
 let y=vec![(0,0,4),(1,2,4),(2,1,4)];
 let xy=vec![x.clone(),y.clone()];let yx=vec![y,x];
 let a=Schedule::new(3,xy.clone()).unwrap();let b=Schedule::new(3,yx.clone()).unwrap();
 let keys=(0..=2).flat_map(|d|(0..3).map(move|s|(s,d))).collect::<Vec<_>>();
 let q=queries(3,2,&keys);
 let base=Overlay::from_cache(direct(&a,&keys).unwrap());
 assert_eq!(base.get(0,0,2,2),Some(16)); // actual value 1
 assert_eq!(base.get(2,0,0,2),Some(0));
 let updated=base.update(&a,&b).unwrap().0;
 assert_eq!(updated.get(0,0,2,2),Some(0));
 assert_eq!(updated.get(2,0,0,2),Some(16));
 let compact=updated.materialize();chk(&compact,&yx,3,&q);
 let restored=compact.update(&b,&a).unwrap().0.materialize();chk(&restored,&xy,3,&q);
 assert_eq!(restored.get(0,0,2,2),Some(16));
 assert_eq!(restored.get(2,0,0,2),Some(0));
 assert_eq!(restored.get(0,1,2,2),Some(0));
 assert_eq!(restored.get(1,1,2,2),Some(4));
 assert_eq!(restored.get(0,2,0,2),Some(1));
}
