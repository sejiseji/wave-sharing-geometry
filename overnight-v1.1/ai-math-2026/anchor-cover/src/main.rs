//! Independent small counterexample for the anchor-source selection heuristic.
//! Existing finite vertex-cover reasoning; not an implementation of AI math 380/120.
use std::collections::VecDeque;
use wsg_core::{Event,Model,Strategy};
const S:[usize;4]=[0,1,2,3];const R:[usize;4]=[4,5,6,7];
fn dist(n:usize,edges:&[(usize,usize,f64)],s:usize)->Vec<usize>{let mut a=vec![vec![];n];for &(x,y,_) in edges{a[x].push(y);a[y].push(x);}let mut d=vec![usize::MAX;n];let mut q=VecDeque::from([s]);d[s]=0;while let Some(i)=q.pop_front(){for &j in &a[i]{if d[j]==usize::MAX{d[j]=d[i]+1;q.push_back(j);}}}d}
fn run(connected:bool,h:usize){let mut edges=vec![(0,4,0.125),(0,5,0.125),(0,6,0.125),(1,7,0.125),(2,7,0.125),(3,7,0.125)];let n=if connected{for i in 8..15{edges.push((i,i+1,0.125));}edges.push((0,8,0.125));edges.push((15,7,0.125));16}else{8};
 let m=Model::new(n,&edges,0.).unwrap();let ds=S.iter().map(|&s|dist(n,&edges,s)).collect::<Vec<_>>();let live=S.iter().enumerate().flat_map(|(i,&s)|{let d=&ds[i];R.iter().filter(move |&&r|d[r]<h).map(move |&r|(s,r))}).collect::<Vec<_>>();
 // Brute-force cover on the 8 anchor candidates; each live pair forces one endpoint.
 let cover=(0u32..256).filter(|&mask|live.iter().all(|&(s,r)|(mask>>s)&1==1||(mask>>r)&1==1)).min_by_key(|m|m.count_ones()).unwrap();let minsolves=cover.count_ones();
 let p=m.prepare(&S,&R,h,&[],Strategy::Composed,1<<20,8).unwrap();
 // Before the mixed-plan use, certify every omitted Cartesian pair is zero throughout the horizon; fail closed on horizon change.
 let can_split=S.iter().enumerate().all(|(i,&s)|R.iter().all(|&r|if (s==0)==(r!=7){true}else{ds[i][r]>=h}));
 if !can_split{assert!(connected&&h>8);println!("connected={connected},H={h},active_pairs={},min_cover={minsolves},core_solves={},mixed_plan=REJECT support certificate",live.len(),p.stats().solves);return}
 let pa=m.prepare(&[0],&R[..3],h,&[],Strategy::Composed,1<<20,8).unwrap();let pb=m.prepare(&S[1..],&[7],h,&[],Strategy::Composed,1<<20,8).unwrap();
 assert_eq!(p.stats().solves,4);assert_eq!(pa.stats().solves+pb.stats().solves,2);assert_eq!(minsolves,2);assert_eq!(cover,(1<<0)|(1<<7));
 let mut maxerr=0_f64;let mut values=0;
 for q in 0..8{let events=S.iter().enumerate().map(|(j,&s)|Event{source:s,delay:(q+j)%h,gain:(if (j+q)%2==0{1.}else{-0.25})*(q+1)as f64/8.}).collect::<Vec<_>>();let d=m.direct(&S,&R,h,&events).unwrap();let a=p.query(&m,&events).unwrap();let x=pa.query(&m,&events[..1]).unwrap();let y=pb.query(&m,&events[1..]).unwrap();let b=x.chunks_exact(3).zip(y).flat_map(|(v,w)|[v[0],v[1],v[2],w]).collect::<Vec<_>>();for ((d,a),b) in d.iter().zip(&a).zip(&b){assert!(d.is_finite()&&a.is_finite()&&b.is_finite());maxerr=maxerr.max((d-a).abs()).max((d-b).abs());assert!((d-b).abs()<1e-12);values+=1;}}
 println!("connected={connected},H={h},active_pairs={},min_cover={minsolves},anchors=[0,7],core_solves={},mixed_solves={},core_logical_B={},mixed_logical_B={},core_retained_B={},mixed_retained_B={},comparisons={values},max_error={maxerr:.12e}",live.len(),p.stats().solves,pa.stats().solves+pb.stats().solves,p.stats().logical_bytes,pa.stats().logical_bytes+pb.stats().logical_bytes,p.stats().retained_capacity_bytes,pa.stats().retained_capacity_bytes+pb.stats().retained_capacity_bytes);
}
fn main(){run(false,8);run(true,8);run(true,20);}
