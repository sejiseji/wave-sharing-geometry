use taws_weighted::{minimum_prefix_cover,Schedule,Plan,Strategy,Error,PrefixRequirement};
fn brute(l:&[Vec<u64>],r:&[Vec<u64>],req:&[PrefixRequirement])->u64{
 let costs=l.iter().chain(r).collect::<Vec<_>>();
 let total=costs.iter().map(|c|c.len()+1).product::<usize>();
 let mut best=u64::MAX;
 for mut code in 0..total{
  let mut depths=Vec::new();let mut cost=0;
  for c in &costs{let d=code%(c.len()+1);code/=c.len()+1;depths.push(d);cost+=c[..d].iter().sum::<u64>();}
  if req.iter().all(|&(i,a,j,b)|depths[i]>=a||depths[l.len()+j]>=b){best=best.min(cost);}
 }best
}
fn check(l:&[Vec<u64>],r:&[Vec<u64>],req:&[PrefixRequirement]){
 let(ld,rd,cost)=minimum_prefix_cover(l,r,req).unwrap();
 assert!(req.iter().all(|&(i,a,j,b)|ld[i]>=a||rd[j]>=b));assert_eq!(cost,brute(l,r,req));
 assert_eq!(cost,l.iter().zip(ld).map(|(c,d)|c[..d].iter().sum::<u64>()).sum::<u64>()+r.iter().zip(rd).map(|(c,d)|c[..d].iter().sum::<u64>()).sum::<u64>());
}
#[test]fn every_two_by_two_equal_age_graph(){
 let edges=(0..2).flat_map(|l|(0..2).flat_map(move|r|(1..=2).map(move|a|(l,a,r,a)))).collect::<Vec<_>>();
 for mask in 0..256{let chosen=edges.iter().enumerate().filter(|(i,_)|mask&(1<<i)!=0).map(|(_,e)|*e).collect::<Vec<_>>();
  for (l,r)in [(vec![vec![1,1];2],vec![vec![1,1];2]),(vec![vec![1,7],vec![3,2]],vec![vec![5,1],vec![2,8]])]{check(&l,&r,&chosen);}
 }
}
#[test]fn seeded_heterogeneous_prefix_choices(){
 let mut z=203881u64;let mut rng=||{z=z.wrapping_mul(6364136223846793005).wrapping_add(1);(z>>32)as usize};
 for _ in 0..600{
  let l=(0..3).map(|_|(0..1+rng()%3).map(|_|1+(rng()%17)as u64).collect::<Vec<_>>()).collect::<Vec<_>>();
  let r=(0..2).map(|_|(0..1+rng()%3).map(|_|1+(rng()%17)as u64).collect::<Vec<_>>()).collect::<Vec<_>>();
  let req=(0..rng()%12).map(|_|{let i=rng()%l.len();let j=rng()%r.len();(i,1+rng()%l[i].len(),j,1+rng()%r[j].len())}).collect::<Vec<_>>();
  check(&l,&r,&req)
 }
}
#[test]fn count_vs_work_reversal_and_bounds(){
 let seq=vec![vec![(0,0,4),(1,1,4),(1,0,1)];24];let a=Schedule::new(2,seq).unwrap();
 let q=[(0,0,0,24),(1,0,0,24),(0,0,0,1),(1,0,1,1)];
 let u=Plan::new(&a,&q,Strategy::UnitCover).unwrap();let w=Plan::new(&a,&q,Strategy::WeightedPrefix).unwrap();
 assert_eq!(w.execute(&a).unwrap(),u.execute(&a).unwrap());
 assert_eq!(u.stats().transitions,48);assert_eq!(w.stats().transitions,26);
 assert_eq!(w.stats().weighted_cut_cost,w.stats().work_upper as u64);
 assert!(matches!(minimum_prefix_cover(&[vec![u64::MAX]],&[],&[]),Err(Error::SizeLimit)));
 assert!(matches!(minimum_prefix_cover(&[vec![0]],&[],&[]),Err(Error::BadQuery)));
 assert!(matches!(minimum_prefix_cover(&[vec![1]],&[vec![1]],&[(0,0,0,1)]),Err(Error::BadQuery)));
 assert!(matches!(minimum_prefix_cover(&vec![vec![1;32];1025],&[],&[]),Err(Error::SizeLimit)));
}
