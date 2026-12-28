use wsg_edge::*;
const ID:u64=1;
fn packet<const R:usize>(coefficient:i16,a:u8)->Vec<u8>{
 let mut b=b"WSI1".to_vec();b.extend_from_slice(&ID.to_le_bytes());
 b.push(S as u8);b.extend_from_slice(&(R as u16).to_le_bytes());b.push(H as u8);b.push(K_FRAC);b.push(1);
 b.extend(std::iter::repeat(0).take(S*R));b.push(a);b.extend_from_slice(&0u16.to_le_bytes());
 for _ in a as usize..H {b.extend_from_slice(&coefficient.to_le_bytes())}
 b
}
#[test] fn exactly_tight_i32_guard(){
 let p=packet::<256>(i16::MIN,0);
 let b=Bank::<256>::parse(&p,ID).unwrap();
 let mut s=Session::new(&b,ID).unwrap();
 let r=s.step(&[Input{source:0,gain:-MAX_GAIN};MAX_EVENTS]).unwrap();
 assert_eq!(r.values,[MAX_ACC;256]);assert_eq!(r.macs,4096);assert_eq!(r.visits,4096);
 for _ in 1..H{assert_eq!(s.step(&[]).unwrap().values,[MAX_ACC;256]);}
 assert!(matches!(s.step(&[]),Err(Error::Finished)));
 let mut s=Session::new(&b,ID).unwrap();
 assert_eq!(s.step(&[Input{source:0,gain:MAX_GAIN};MAX_EVENTS]).unwrap().values,[-MAX_ACC;256]);
}
#[test] fn prefix_and_reject_transaction(){
 let p=packet::<4>(17,5);let b=Bank::<4>::parse(&p,ID).unwrap();let mut s=Session::new(&b,ID).unwrap();
 assert!(matches!(s.step(&[Input{source:1,gain:1},Input{source:8,gain:1}]),Err(Error::InvalidEvent)));
 assert_eq!(s.tick(),0);
 assert_eq!(s.step(&[Input{source:2,gain:3}]).unwrap().values,[0;4]);
 for _ in 1..5{assert_eq!(s.step(&[]).unwrap().values,[0;4]);}
 assert_eq!(s.step(&[]).unwrap().values,[51;4]);
 assert!(b.coefficient(S,0,0).is_none());assert!(b.coefficient(0,4,0).is_none());
 assert!(b.coefficient(0,0,H).is_none());
 assert!(matches!(Session::new(&b,ID+1),Err(Error::Contract)));
}
#[test] fn corruption_shape_checks(){
 let p=packet::<4>(17,0);
 for n in 0..p.len(){assert!(Bank::<4>::parse(&p[..n],ID).is_err());}
 for (i,x) in [(0,0),(12,0),(13,5),(15,65),(16,9),(17,65),(18,1),(18+S*4,64),(19+S*4,1)]{
   let mut b=p.clone();b[i]=x;assert!(Bank::<4>::parse(&b,ID).is_err());
 }
 let mut b=p.clone();b.push(0);assert!(Bank::<4>::parse(&b,ID).is_err());
}
