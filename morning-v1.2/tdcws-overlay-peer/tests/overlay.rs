use tdcws_overlay::{Schedule,direct,Overlay,Error};
fn compare(o:&Overlay,a:&tdcws_overlay::Cache,n:usize,h:usize,keys:&[(usize,usize)]){
 let mut nonzero=0;
 for &(s,d)in keys{for t in d..=h{for r in 0..n{
  let v=o.get(s,d,r,t);assert_eq!(v,a.get(s,d,r,t));nonzero+=usize::from(v.unwrap()!=0);
 }}}
 assert_eq!(nonzero,o.nonzero_samples());
}
#[test]fn overlapping_reverting_zero_depth(){
 let b=Schedule::new(3,vec![vec![(0,0,1),(1,0,-1)],vec![(2,1,1)],vec![(2,2,2)]]).unwrap();
 let a=Schedule::new(3,vec![vec![(0,0,1)],vec![(2,1,1)],vec![(2,2,2)]]).unwrap();
 let c=Schedule::new(3,vec![vec![(0,0,1),(1,0,1)],vec![(2,1,2)],vec![(2,2,2)]]).unwrap();
 let keys=(0..=3).flat_map(|d|(0..3).map(move|s|(s,d))).collect::<Vec<_>>();
 let root=Overlay::from_cache(direct(&b,&keys).unwrap());
 let (one,st1)=root.update(&b,&a).unwrap();assert_eq!(one.get(0,0,1,1),Some(0));assert_eq!(root.get(0,0,1,1),Some(-1));assert!(st1.changed>0);
 let (two,st2)=one.update(&a,&c).unwrap();assert_eq!(two.get(0,0,1,1),Some(1));assert!(st2.changed>0);
 let (three,st3)=two.update(&c,&b).unwrap();assert_eq!(three.get(0,0,1,1),Some(-1));assert!(st3.changed>0);
 for(o,s)in [(&root,&b),(&one,&a),(&two,&c),(&three,&b)]{compare(o,&direct(s,&keys).unwrap(),3,3,&keys);}
 assert_eq!(three.memory().chain_patch_entries,st1.changed+st2.changed+st3.changed);
 assert!(matches!(three.update(&b,&a),Err(Error::DepthLimit)));
 assert!(matches!(two.update(&a,&b),Err(Error::WrongOrigin)));
 let b2=Schedule::new(3,vec![vec![(0,0,1),(1,0,-1)],vec![(2,1,1)],vec![(2,2,2)]]).unwrap();
 assert!(matches!(three.update(&b2,&a),Err(Error::WrongOrigin)));
 let compact=three.materialize();assert_eq!(compact.memory().depth,0);assert_eq!(compact.memory().chain_patch_entries,0);
 compare(&compact,&direct(&b,&keys).unwrap(),3,3,&keys);
 let next=compact.update(&b,&a).unwrap().0;compare(&next,&direct(&a,&keys).unwrap(),3,3,&keys);
 assert_eq!(one.get(0,0,1,1),Some(0));assert_eq!(three.get(0,0,1,1),Some(-1));
}
#[test]fn seeded_multigeneration(){
 let mut z=76391u64;let mut rng=||{z=z.wrapping_mul(6364136223846793005).wrapping_add(1);(z>>32)as usize};
 for _ in 0..72{
  let n=3+rng()%4;let h=3+rng()%5;
  let mut raw=(0..h).map(|_|(0..n).flat_map(|r|(0..n).map(move|c|(r,c))).filter_map(|(r,c)|{let w=(rng()%5)as i64-2;if w==0{None}else{Some((r,c,w))}}).collect::<Vec<_>>()).collect::<Vec<_>>();
  let mut rev=Schedule::new(n,raw.clone()).unwrap();
  let keys=(0..=h).flat_map(|d|(0..n).map(move|s|(s,d))).collect::<Vec<_>>();
  let mut overlay=Overlay::from_cache(direct(&rev,&keys).unwrap());
  for k in 0..6{
   if k==3{overlay=overlay.materialize();}
   for _ in 0..1+rng()%6{let q=rng()%h;let r=rng()%n;let c=rng()%n;let w=(rng()%7)as i64-3;raw[q].retain(|e|e.0!=r||e.1!=c);if w!=0{raw[q].push((r,c,w));}}
   let new=Schedule::new(n,raw.clone()).unwrap();let fresh=direct(&new,&keys).unwrap();
   let (nxt,st)=overlay.update(&rev,&new).unwrap();
   compare(&nxt,&fresh,n,h,&keys);
   let mut actual=0;for &(s,d)in &keys{for t in d..=h{for r in 0..n{actual+=usize::from(nxt.get(s,d,r,t)!=overlay.get(s,d,r,t));}}}
   assert_eq!(st.changed,actual);assert_eq!(st.samples,st.possible_changed+st.reused_nonzero+st.reused_zero);
   assert_eq!(nxt.memory().chain_patch_entries,overlay.memory().chain_patch_entries+actual);
   overlay=nxt;rev=new;
  }
 }
}
#[test]fn overflow_atomic(){
 let n=16;let b=Schedule::new(n,vec![vec![];32]).unwrap();
 let a=Schedule::new(n,vec![(0..n).flat_map(|r|(0..n).map(move|c|(r,c,16))).collect();32]).unwrap();
 let root=Overlay::from_cache(direct(&b,&[(0,0)]).unwrap());
 assert!(matches!(root.update(&b,&a),Err(Error::Overflow)));
 assert_eq!(root.get(0,0,0,2),Some(-16));assert_eq!(root.memory().depth,0);
}
