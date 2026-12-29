use wsg_dynamic_observation::{Rat,Matrix,Model,Plan,Strategy,Error};
fn r(n:i128,d:i128)->Rat{Rat::new(n,d).unwrap()}
fn m(rows:usize,cols:usize,v:&[i128])->Matrix{Matrix::new(rows,cols,v.iter().map(|&x|r(x,1)).collect()).unwrap()}
fn direct_mv(a:&Matrix,x:&[Rat])->Vec<Rat>{(0..a.rows()).map(|i|(0..a.cols()).fold(Rat::ZERO,|v,j|v.plus(a.get(i,j).unwrap().times(x[j]).unwrap()).unwrap())).collect()}
fn mm(a:&Matrix,b:&Matrix)->Matrix{Matrix::new(a.rows(),b.cols(),(0..a.rows()).flat_map(|i|(0..b.cols()).map(move|j|(0..a.cols()).fold(Rat::ZERO,|v,k|v.plus(a.get(i,k).unwrap().times(b.get(k,j).unwrap()).unwrap()).unwrap()))).collect()).unwrap()}
fn check(a:&[Matrix],b:&[Matrix],c:&[Matrix],mut x:Vec<Rat>,u:Vec<Vec<Rat>>)->Vec<usize>{
 let model=Model::new(a.to_vec(),b.to_vec(),c.to_vec()).unwrap();let row=Plan::new(&model,Strategy::RowSpace).unwrap();
 let y=row.run(&model,&x,&u).unwrap();
 for s in [Strategy::Full,Strategy::Coordinate]{assert_eq!(Plan::new(&model,s).unwrap().run(&model,&x,&u).unwrap(),y);}
 for t in 0..c.len(){
  assert_eq!(direct_mv(&c[t],&x),y[t]);
  let basis=row.basis(t).unwrap();let d=row.reduced_c(t).unwrap();assert_eq!(mm(&d,basis),c[t]);
  if t<a.len(){
   assert_eq!(mm(&row.reduced_a(t).unwrap(),basis),mm(row.basis(t+1).unwrap(),&a[t]));
   assert_eq!(row.reduced_b(t).unwrap(),mm(row.basis(t+1).unwrap(),&b[t]));
   x=direct_mv(&a[t],&x).iter().zip(direct_mv(&b[t],&u[t])).map(|(&a,b)|a.plus(b).unwrap()).collect();
  }
 }
 row.stats().dims
}
#[test]fn noncoordinate_sum_and_future(){
 let a=[m(2,2,&[0,1,1,0])];let b=[m(2,1,&[1,2])];let c=[m(1,2,&[1,1]),m(1,2,&[2,2])];
 let model=Model::new(a.to_vec(),b.to_vec(),c.to_vec()).unwrap();let p=Plan::new(&model,Strategy::RowSpace).unwrap();
 assert_eq!(p.basis(0).unwrap(),&m(1,2,&[1,1]));assert_eq!(p.pivots(0),Some(&[0][..]));
 assert_eq!(Plan::new(&model,Strategy::Coordinate).unwrap().stats().dims,[2,2]);
 let u=vec![vec![r(3,2)]];
 assert_eq!(p.run(&model,&[r(5,1),r(-3,1)],&u).unwrap(),p.run(&model,&[r(1,1),r(1,1)],&u).unwrap());
 assert_eq!(check(&a,&b,&c,vec![r(5,1),r(-3,1)],u.clone()),[1,1]);
 let c=[m(1,2,&[1,0]),m(1,2,&[1,0])];
 assert_eq!(check(&a,&b,&c,vec![r(5,1),r(-3,1)],u),[2,1]);
}
#[test]fn zero_rank_and_changing_dim(){
 let a=[m(3,2,&[0;6]),m(1,3,&[1,0,1]),m(0,1,&[])];
 let b=[m(3,1,&[0,1,2]),m(1,2,&[1,-1]),m(0,0,&[])];
 let c=[m(0,2,&[]),m(2,3,&[0,1,0,1,0,1]),m(1,1,&[2]),m(2,0,&[])];
 assert_eq!(check(&a,&b,&c,vec![r(13,7),r(-2,3)],vec![vec![r(7,2)],vec![r(2,3),r(-1,5)],vec![]]),[0,2,1,0]);
 // Fully zero state at first time, then exogenous controls create observable state.
 assert_eq!(check(&[m(1,0,&[])],&[m(1,1,&[2])],&[m(1,0,&[]),m(1,1,&[3])],vec![],vec![vec![r(4,3)]]),[0,1]);
 // No transitions: arbitrary initial vector projected into final sensor rows.
 assert_eq!(check(&[],&[],&[m(2,2,&[1,1,2,2])],vec![r(1,3),r(2,7)],vec![]),[1]);
}
#[test]fn random_exact_general(){
 let mut v=987654321u64;let mut rng=||{v=v.wrapping_mul(6364136223846793005).wrapping_add(1);(v>>32)as usize};
 for _ in 0..72{
  let h=1+rng()%4;let n=(0..=h).map(|_|rng()%6).collect::<Vec<_>>();let u=(0..h).map(|_|rng()%4).collect::<Vec<_>>();let p=(0..=h).map(|_|rng()%4).collect::<Vec<_>>();
  let mut mat=|rows,cols|Matrix::new(rows,cols,(0..rows*cols).map(|_|r((rng()%5)as i128-2,1+(rng()%3)as i128)).collect()).unwrap();
  let a=(0..h).map(|t|mat(n[t+1],n[t])).collect::<Vec<_>>();let b=(0..h).map(|t|mat(n[t+1],u[t])).collect::<Vec<_>>();let c=(0..=h).map(|t|mat(p[t],n[t])).collect::<Vec<_>>();
  for _ in 0..3{let x=(0..n[0]).map(|_|r((rng()%5)as i128-2,1+(rng()%3)as i128)).collect();let input=u.iter().map(|&m|(0..m).map(|_|r((rng()%5)as i128-2,1+(rng()%3)as i128)).collect()).collect();check(&a,&b,&c,x,input);}
 }
}
#[test]fn checked_bounds_provenance(){
 assert_eq!(Rat::new(-6,-8).unwrap(),r(3,4));assert_eq!(Rat::new(0,7).unwrap(),Rat::ZERO);assert!(matches!(Rat::new(1,0),Err(Error::DivisionByZero)));assert!(matches!(Rat::new(1,1i128<<63),Err(Error::DenominatorLimit)));
 assert!(matches!(r(1i128<<110,1).times(r(2,1)),Err(Error::NumeratorLimit)));
 let c=Matrix::new(1,2,vec![r(1i128<<110,1),Rat::ONE]).unwrap();
 let model=Model::new(vec![],vec![],vec![c.clone()]).unwrap();
 let p=Plan::new(&model,Strategy::Full).unwrap();
 assert_eq!(p.run(&model,&[Rat::ZERO,Rat::ONE],&[]).unwrap(),[vec![Rat::ONE]]);
 assert!(matches!(Plan::new(&model,Strategy::RowSpace),Err(Error::DenominatorLimit)));
 let equal=Model::new(vec![],vec![],vec![c]).unwrap();assert!(matches!(p.run(&equal,&[Rat::ZERO,Rat::ONE],&[]),Err(Error::WrongOrigin)));
 assert!(matches!(p.run(&model,&[Rat::ONE],&[]),Err(Error::Shape)));assert!(matches!(Matrix::zeros(65,1),Err(Error::SizeLimit)));
}
