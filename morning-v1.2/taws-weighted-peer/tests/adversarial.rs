use taws_weighted::{Schedule,Plan,Strategy,Error,minimum_prefix_cover,PrefixRequirement,Query};
type Raw=Vec<Vec<(usize,usize,i64)>>;
fn brute(l:&[Vec<u64>],r:&[Vec<u64>],e:&[PrefixRequirement])->u64{
 fn rec(i:usize,costs:&[&Vec<u64>],nleft:usize,e:&[PrefixRequirement],p:&mut Vec<usize>,acc:u64,best:&mut u64){
  if i==costs.len(){if e.iter().all(|&(l,la,r,ra)|p[l]>=la||p[nleft+r]>=ra){*best=(*best).min(acc);}return}
  for k in 0..=costs[i].len(){p.push(k);rec(i+1,costs,nleft,e,p,acc+costs[i][..k].iter().sum::<u64>(),best);p.pop();}
 }
 let costs=l.iter().chain(r).collect::<Vec<_>>();let mut best=u64::MAX;
 rec(0,&costs,l.len(),e,&mut vec![],0,&mut best);best
}
fn test_prefix(l:&[Vec<u64>],r:&[Vec<u64>],e:&[PrefixRequirement]){
 let (ld,rd,w)=minimum_prefix_cover(l,r,e).unwrap();
 assert_eq!(ld.len(),l.len());assert_eq!(rd.len(),r.len());
 assert!(ld.iter().zip(l).all(|(&d,c)|d<=c.len()));assert!(rd.iter().zip(r).all(|(&d,c)|d<=c.len()));
 assert!(e.iter().all(|&(l,la,r,ra)|ld[l]>=la||rd[r]>=ra));
 let actual=l.iter().zip(&ld).chain(r.iter().zip(&rd)).map(|(c,&d)|c[..d].iter().sum::<u64>()).sum::<u64>();
 assert_eq!(w,actual);assert_eq!(w,brute(l,r,e));
}
#[test]fn brute_prefix_exhaustive_and_seeded(){
 let l=vec![vec![1,9],vec![4,1]];let r=vec![vec![2,5],vec![7,2]];
 let candidates=(0..2).flat_map(|l|(0..2).flat_map(move|r|(1..=2).flat_map(move|la|(1..=2).map(move|ra|(l,la,r,ra))))).collect::<Vec<_>>();
 // Enumerate all masks on 8 distinct requirements, then seeded arbitrary age combinations.
 for m in 0..256{let e=candidates.iter().take(8).enumerate().filter(|(i,_)|m&(1<<i)!=0).map(|(_,v)|*v).collect::<Vec<_>>();test_prefix(&l,&r,&e);}
 let mut z=20261229u64;let mut rng=||{z=z.wrapping_mul(6364136223846793005).wrapping_add(1);(z>>32)as usize};
 for _ in 0..640{
  let nl=1+rng()%3;let nr=1+rng()%3;
  let l=(0..nl).map(|_|(0..(1+rng()%3)).map(|_|1+(rng()%17)as u64).collect::<Vec<_>>()).collect::<Vec<_>>();
  let r=(0..nr).map(|_|(0..(1+rng()%3)).map(|_|1+(rng()%19)as u64).collect::<Vec<_>>()).collect::<Vec<_>>();
  let mut e=(0..rng()%12).map(|_|{let a=rng()%nl;let b=rng()%nr;(a,1+rng()%l[a].len(),b,1+rng()%r[b].len())}).collect::<Vec<_>>();
  test_prefix(&l,&r,&e);if let Some(x)=e.first().copied(){e.push(x);test_prefix(&l,&r,&e);}
 }
 test_prefix(&[],&[],&[]);test_prefix(&[vec![]],&[vec![1]],&[]);
 println!("897+ prefix graph cases, duplicate rechecks extra");
}
#[test]fn capacity_and_age_guards(){
 use Error::*;
 assert!(matches!(minimum_prefix_cover(&[vec![0]],&[vec![1]],&[]),Err(BadQuery)));
 assert!(matches!(minimum_prefix_cover(&[vec![1]],&[vec![1]],&[(0,0,0,1)]),Err(BadQuery)));
 assert!(matches!(minimum_prefix_cover(&[vec![1]],&[vec![1]],&[(0,1,0,2)]),Err(BadQuery)));
 assert!(matches!(minimum_prefix_cover(&[vec![1]],&[vec![1]],&[(1,1,0,1)]),Err(BadQuery)));
 assert!(matches!(minimum_prefix_cover(&[vec![u64::MAX]],&[],&[]),Err(SizeLimit))); // INF=max+1 invalid
 assert!(matches!(minimum_prefix_cover(&[vec![u64::MAX-1]],&[vec![2]],&[]),Err(SizeLimit)));
 let l=[vec![u64::MAX-3]];let r=[vec![2]];let e=[(0,1,0,1)];let (ld,rd,w)=minimum_prefix_cover(&l,&r,&e).unwrap();assert_eq!(w,2);assert_eq!((ld,rd),(vec![0],vec![1])); // sum+1 exactly max
 let many=vec![vec![1;32];1025];assert!(matches!(minimum_prefix_cover(&many,&[],&[]),Err(SizeLimit)));
}
fn direct(raw:&Raw,n:usize,q:&[Query])->Vec<i128>{
 q.iter().map(|&(s,d,r,t)|{let mut old=vec![0i128;n];let mut cur=vec![0i128;n];cur[s]=1;
  for k in d..t{let mut a=vec![vec![0i128;n];n];for &(x,y,w)in &raw[k]{a[x][y]=w as i128;}
   let y=(0..n).map(|i|a[i].iter().zip(&cur).try_fold(0i128,|acc,(&x,&v)|acc.checked_add(x.checked_mul(v)?)).unwrap()-16*old[i]).collect::<Vec<_>>();old=cur;cur=y;}cur[r]}).collect()
}
fn brute_plan(raw:&Raw,n:usize,q:&[Query])->u64{
 // Enumerate edge assignments rather than stage choices, calculate each endpoint's
 // actually needed farthest prefix. Duplicate edges independent but harmless.
 let active=q.iter().filter(|e|e.1!=e.3).collect::<Vec<_>>();
 let mut best=u64::MAX;
 for mask in 0..1usize<<active.len(){
  let mut left=std::collections::BTreeMap::new();let mut right=std::collections::BTreeMap::new();
  for(i,&&(s,d,r,t))in active.iter().enumerate(){let age=t-d;
   if mask&(1<<i)==0{left.entry((s,d)).and_modify(|v:&mut usize|*v=(*v).max(age)).or_insert(age);}
   else{right.entry((r,t)).and_modify(|v:&mut usize|*v=(*v).max(age)).or_insert(age);}
  }
  let w=left.iter().map(|(&(_,d),&a)|raw[d..d+a].iter().map(|s|s.len()+3*n).sum::<usize>()).sum::<usize>()
   +right.iter().map(|(&(_,t),&a)|raw[t-a..t].iter().map(|s|s.len()+3*n).sum::<usize>()).sum::<usize>();
  best=best.min(w as u64);
 }best
}
fn verify(raw:&Raw,n:usize,q:&[Query]){
 let a=Schedule::new(n,raw.clone()).unwrap();let expected=direct(raw,n,q);
 let mut min_other=usize::MAX;
 for mode in [Strategy::Forward,Strategy::Adjoint,Strategy::UnitCover,Strategy::WeightedPrefix]{
  let p=Plan::new(&a,q,mode).unwrap();assert_eq!(p.execute(&a).unwrap(),expected);
  let stats=p.stats();
  if mode==Strategy::WeightedPrefix{assert_eq!(stats.weighted_cut_cost,brute_plan(raw,n,q));assert_eq!(stats.work_upper as u64,stats.weighted_cut_cost);assert!(stats.work_upper<=min_other);}
  else{min_other=min_other.min(stats.work_upper);}
 }
}
#[test]fn integrated_plan_brute_and_dense(){
 let mut z=8243u64;let mut rng=||{z=z.wrapping_mul(6364136223846793005).wrapping_add(1);(z>>32)as usize};
 for _ in 0..180{
  let n=2+rng()%4;let h=1+rng()%6;let mut raw=vec![vec![];h];
  for t in 0..h{for r in 0..n{for c in 0..n{let w=(rng()%9)as i64-4;if w!=0{raw[t].push((r,c,w));}}}}
  let q=(0..(1+rng()%10)).map(|_|{let d=rng()%(h+1);let t=d+rng()%(h-d+1);(rng()%n,d,rng()%n,t)}).collect::<Vec<_>>();verify(&raw,n,&q);
 }
 // UnitCover stage-span negative control: 2 long forward groups vs 3 reverse.
 let raw=vec![vec![(0,0,3),(1,1,2),(1,0,1)];24];
 let q=[(0,0,0,24),(1,0,0,24),(0,0,0,1),(1,0,1,1)];verify(&raw,2,&q);
 let a=Schedule::new(2,raw.clone()).unwrap();assert!(Plan::new(&a,&q,Strategy::WeightedPrefix).unwrap().stats().work_upper<Plan::new(&a,&q,Strategy::UnitCover).unwrap().stats().work_upper);
 let zero=vec![(0,0,0,0),(1,3,0,3),(0,24,0,24)];verify(&raw,2,&zero);verify(&raw,2,&[]);
 let p=Plan::new(&a,&q,Strategy::WeightedPrefix).unwrap();assert!(matches!(p.execute(&Schedule::new(2,raw).unwrap()),Err(Error::WrongOrigin)));
}
