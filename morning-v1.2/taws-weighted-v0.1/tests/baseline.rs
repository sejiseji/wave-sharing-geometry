use taws_weighted::{Schedule,Plan,Strategy,Error,minimum_unit_cover,Query,Edge};
fn reference(n:usize,seq:&[Vec<Edge>],(s,d,r,t):Query)->i128{
 let mut old=vec![0i128;n];let mut cur=vec![0i128;n];cur[s]=1;
 for q in d..t{let mut next=old.iter().map(|x|-16*x).collect::<Vec<_>>();for &(r,c,w)in &seq[q]{next[r]+=w as i128*cur[c];}old=cur;cur=next;}
 cur[r]
}
fn all_methods(n:usize,seq:Vec<Vec<Edge>>,q:&[Query]){
 let schedule=Schedule::new(n,seq.clone()).unwrap();
 let expected=q.iter().map(|&x|reference(n,&seq,x)).collect::<Vec<_>>();
 for method in [Strategy::Forward,Strategy::Adjoint,Strategy::UnitCover,Strategy::WeightedPrefix]{
  let plan=Plan::new(&schedule,q,method).unwrap();
  assert_eq!(plan.execute(&schedule).unwrap(),expected);
  if method==Strategy::UnitCover{let s=plan.stats();assert_eq!(s.forward_groups+s.adjoint_groups,s.cover_matching);}
 }
}
#[test]fn ordered_nonreciprocity(){
 let seq=vec![vec![(0,1,1),(1,0,1)],vec![(1,2,1),(2,1,1)]];
 let q=[(0,0,2,2),(2,0,0,2),(0,0,1,1),(0,1,1,2),(0,0,0,2),(0,2,0,2),(0,2,1,2)];
 let expected=q.map(|x|reference(3,&seq,x));assert_eq!(expected,[1,0,1,0,-16,1,0]);
 all_methods(3,seq.clone(),&q);
 let mut reverse=seq;reverse.reverse();assert_eq!(reference(3,&reverse,q[0]),0);all_methods(3,reverse,&q);
}
#[test]fn exhaustive_cover(){
 // Every bipartite graph on 3+3 vertices; brute force every vertex subset.
 for mask in 0..(1usize<<9){
  let edges=(0..9).filter(|&e|mask&(1<<e)!=0).map(|e|(e/3,e%3)).collect::<Vec<_>>();
  let(l,r,m)=minimum_unit_cover(3,3,&edges).unwrap();
  assert!(edges.iter().all(|&(i,j)|l[i]||r[j]));
  let opt=(0..64usize).filter(|&s|edges.iter().all(|&(i,j)|s&(1<<i)!=0||s&(1<<(3+j))!=0)).map(usize::count_ones).min().unwrap() as usize;
  assert_eq!(opt,m);assert_eq!(l.iter().filter(|&&v|v).count()+r.iter().filter(|&&v|v).count(),m);
 }
}
#[test]fn seeded_asymmetric_all_queries(){
 let mut z=0x6dc65u64;let mut rng=||{z=z.wrapping_mul(6364136223846793005).wrapping_add(1);(z>>32)as usize};
 for _ in 0..60{
  let n=2+rng()%5;let h=1+rng()%7;
  let seq=(0..h).map(|_|(0..n).flat_map(|r|(0..n).map(move|c|(r,c))).filter_map(|(r,c)|{let w=(rng()%7)as i64-3;if w==0{None}else{Some((r,c,w))}}).collect::<Vec<_>>()).collect::<Vec<_>>();
  let mut q=Vec::new();for s in 0..n{for r in 0..n{for d in 0..=h{for t in d..=h{q.push((s,d,r,t));}}}}
  all_methods(n,seq,&q);
 }
}
#[test]fn double_star_mixed(){
 let seq=vec![vec![(0,0,3),(1,0,1),(0,1,-1),(1,1,4)];6];
 let mut q=(0..2).flat_map(|r|(2..=6).map(move|t|(0,0,r,t))).collect::<Vec<_>>();
 q.extend((1..5).flat_map(|d|(0..2).map(move|s|(s,d,1,6))));
 let a=Schedule::new(2,seq.clone()).unwrap();let p=Plan::new(&a,&q,Strategy::UnitCover).unwrap();
 assert_eq!(p.stats().forward_groups,1);assert_eq!(p.stats().adjoint_groups,1);assert_eq!(p.stats().cover_matching,2);
 all_methods(2,seq,&q);
}
#[test]fn provenance_bounds_and_overflow(){
 let a=Schedule::new(2,vec![vec![(0,0,4)]]).unwrap();let b=Schedule::new(2,vec![vec![(0,0,4)]]).unwrap();
 let p=Plan::new(&a,&[(0,0,0,1),(0,0,0,1)],Strategy::UnitCover).unwrap();
 assert!(matches!(p.execute(&b),Err(Error::WrongOrigin)));assert_eq!(p.execute(&a.clone()).unwrap(),[4,4]);
 assert!(matches!(Plan::new(&a,&[(0,1,0,0)],Strategy::Forward),Err(Error::BadQuery)));
 assert!(matches!(Schedule::new(1,vec![vec![(0,0,1),(0,0,2)]]),Err(Error::Duplicate)));
 let n=16;let huge=Schedule::new(n,vec![(0..n).flat_map(|r|(0..n).map(move|c|(r,c,16))).collect();32]).unwrap();
 for s in [Strategy::Forward,Strategy::Adjoint,Strategy::UnitCover,Strategy::WeightedPrefix]{assert!(matches!(Plan::new(&huge,&[(0,0,0,32)],s).unwrap().execute(&huge),Err(Error::Overflow)));}
}
