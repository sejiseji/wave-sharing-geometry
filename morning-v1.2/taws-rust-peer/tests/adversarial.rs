use taws::{Schedule,Plan,Strategy,Error,minimum_unit_cover,Query};
type Raw=Vec<Vec<(usize,usize,i64)>>;
fn oracle(raw:&Raw,n:usize,q:&[Query])->Vec<i128>{
 q.iter().map(|&(s,d,r,t)|{
  let mut old=vec![0i128;n];let mut cur=vec![0i128;n];cur[s]=1;
  for k in d..t{
   let mut a=vec![vec![0i128;n];n];
   for &(x,y,w) in &raw[k]{a[x][y]=w as i128;}
   let y=(0..n).map(|i|a[i].iter().zip(&cur).try_fold(0i128,|acc,(&x,&v)|acc.checked_add(x.checked_mul(v)?)).unwrap().checked_sub(old[i].checked_mul(16).unwrap()).unwrap()).collect::<Vec<_>>();
   old=cur;cur=y;
  }cur[r]
 }).collect()
}
fn brute(l:usize,r:usize,edges:&[(usize,usize)])->usize{
 (0..1usize<<(l+r)).filter(|&m|edges.iter().all(|&(i,j)|m&(1<<i)!=0||m&(1<<(l+j))!=0)).map(|m|m.count_ones()as usize).min().unwrap()
}
fn check_cover(l:usize,r:usize,edges:&[(usize,usize)]){
 let (cl,cr,m)=minimum_unit_cover(l,r,edges).unwrap();
 assert_eq!(cl.len(),l);assert_eq!(cr.len(),r);assert!(edges.iter().all(|&(i,j)|cl[i]||cr[j]));
 assert_eq!(cl.iter().filter(|&&x|x).count()+cr.iter().filter(|&&x|x).count(),m);
 assert_eq!(m,brute(l,r,edges));
}
#[test]fn exhaustive_cover(){
 let mut count=0;
 for l in 0..=3{for r in 0..=3{
  for m in 0..1usize<<(l*r){
   let mut edges=vec![];for i in 0..l{for j in 0..r{if m&(1<<(i*r+j))!=0{edges.push((i,j));}}}
   check_cover(l,r,&edges);count+=1;
   if let Some(e)=edges.first().copied(){edges.push(e);check_cover(l,r,&edges);}
  }
 }}
 let mut z=20261229u64;for _ in 0..256{let mut edges=vec![];for i in 0..5{for j in 0..5{z=z.wrapping_mul(6364136223846793005).wrapping_add(1);if z>>63==1{edges.push((i,j));}}}check_cover(5,5,&edges);count+=1;}
 println!("cover graphs exhaustive/sampled {count}");
 assert!(minimum_unit_cover(1,1,&[(1,0)]).is_err());assert!(minimum_unit_cover(0,1,&[(0,0)]).is_err());
}
fn verify(raw:&Raw,n:usize,q:&[Query])->usize{
 let a=Schedule::new(n,raw.clone()).unwrap();let expected=oracle(raw,n,q);
 let mut lm=std::collections::BTreeMap::new();let mut rm=std::collections::BTreeMap::new();
 for &(s,d,r,t) in q{if d==t{continue}let l=lm.len();lm.entry((s,d)).or_insert(l);let v=rm.len();rm.entry((r,t)).or_insert(v);}
 let edges=q.iter().filter(|e|e.1!=e.3).map(|&(s,d,r,t)|(lm[&(s,d)],rm[&(r,t)])).collect::<Vec<_>>();
 let m=if lm.len()+rm.len()<=16{Some(brute(lm.len(),rm.len(),&edges))}else{None};
 for strategy in [Strategy::Forward,Strategy::Adjoint,Strategy::UnitCover]{
  let p=Plan::new(&a,q,strategy).unwrap();let got=p.execute(&a).unwrap();assert_eq!(got,expected);
  let stat=p.stats();
  match strategy{
   Strategy::Forward=>{assert_eq!(stat.forward_groups,lm.len());assert_eq!(stat.adjoint_groups,0)},
   Strategy::Adjoint=>{assert_eq!(stat.adjoint_groups,rm.len());assert_eq!(stat.forward_groups,0)},
   Strategy::UnitCover=>if let Some(m)=m{assert_eq!(stat.cover_matching,m);assert_eq!(stat.forward_groups+stat.adjoint_groups,m)},
  }
  assert_eq!(stat.direct_pairs,q.iter().filter(|e|e.1==e.3).count());
  let clone=Schedule::new(n,raw.clone()).unwrap();assert!(matches!(p.execute(&clone),Err(Error::WrongOrigin)));
 }expected.len()*3
}
#[test]fn time_tags_noncommutation_and_mixed_cover(){
 let x=vec![(1,0,4),(0,1,4),(2,2,4)];let y=vec![(0,0,4),(1,2,4),(2,1,4)];
 let xy=vec![x.clone(),y.clone()];let yx=vec![y,x];
 let q=[(0,0,2,2),(2,0,0,2),(1,1,2,2),(0,2,0,2),(1,2,0,2),(0,0,0,2),(0,0,2,2)];
 assert_eq!(oracle(&xy,3,&q)[0..2],[16,0]);assert_eq!(oracle(&yx,3,&q)[0..2],[0,16]);verify(&xy,3,&q);verify(&yx,3,&q);
 let raw=vec![vec![(0,0,3),(1,0,1),(2,1,-2),(3,2,3),(4,3,1)];5];
 let q=[(0,0,1,2),(0,0,1,3),(0,0,2,4),(1,0,4,5),(1,1,4,5),(2,1,4,5),(2,2,2,2)];
 verify(&raw,5,&q);let a=Schedule::new(5,raw).unwrap();let p=Plan::new(&a,&q,Strategy::UnitCover).unwrap();let s=p.stats();assert_eq!(s.forward_groups,1);assert_eq!(s.adjoint_groups,1);
}
#[test]fn independent_random_signed_time_varying(){
 let mut z=94031u64;let mut rng=||{z=z.wrapping_mul(6364136223846793005).wrapping_add(1);(z>>32)as usize};let mut count=0;
 for _ in 0..44{
  let n=2+rng()%5;let h=1+rng()%8;let mut raw=vec![vec![];h];
  for t in 0..h{for r in 0..n{for c in 0..n{let w=(rng()%9)as i64-4;if w!=0{raw[t].push((r,c,w));}}}}
  let q=(0..=h).flat_map(|d|(d..=h).flat_map(move |t|(0..n).flat_map(move|s|(0..n).map(move|r|(s,d,r,t))))).collect::<Vec<_>>();count+=verify(&raw,n,&q);
  let short=(0..7).map(|_|{let d=rng()%(h+1);let t=d+rng()%(h-d+1);(rng()%n,d,rng()%n,t)}).collect::<Vec<_>>();count+=verify(&raw,n,&short);
 }println!("independent dense direct values {count}");
}
#[test]fn limits_empty_constant_and_overflow(){
 let a=Schedule::new(1,vec![vec![];3]).unwrap();
 for s in [Strategy::Forward,Strategy::Adjoint,Strategy::UnitCover]{
  assert!(Plan::new(&a,&[(0,1,0,0)],s).is_err());assert!(Plan::new(&a,&[(0,0,1,1)],s).is_err());assert!(Plan::new(&a,&[(0,0,0,4)],s).is_err());
  assert_eq!(Plan::new(&a,&[],s).unwrap().execute(&a).unwrap(),Vec::<i128>::new());assert_eq!(Plan::new(&a,&[(0,3,0,3),(0,0,0,2)],s).unwrap().execute(&a).unwrap(),vec![1,-16]);
 }
 let n=16;let m=(0..n).flat_map(|r|(0..n).map(move|c|(r,c,16))).collect::<Vec<_>>();let a=Schedule::new(n,vec![m;32]).unwrap();
 for s in [Strategy::Forward,Strategy::Adjoint,Strategy::UnitCover]{assert!(matches!(Plan::new(&a,&[(0,0,0,32)],s).unwrap().execute(&a),Err(Error::Overflow)));}
}
