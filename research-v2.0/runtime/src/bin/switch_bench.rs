// Artificial integer-valued, fixed finite timeline. Not a physical solver.
use std::time::{Duration,Instant};
use std::hint::black_box;
use wsg_dynamic_observation::{Rat,Matrix,Model,Timeline,Session,Switch};
fn r(x:i128)->Rat {Rat::new(x,1).unwrap()}
fn median(mut v:Vec<Duration>)->f64 {v.sort_unstable();v[v.len()/2].as_secs_f64()*1e6}
fn main(){
 let n=32;let h=8;let runs=256;
 let a=Matrix::new(n,n,(0..n*n).map(|i|r((i/n==i%n)as i128)).collect()).unwrap();
 let b=Matrix::new(n,1,(0..n).map(|j|r((j%3)as i128-1)).collect()).unwrap();
 let t=Timeline::new(Model::new(vec![a;h],vec![b;h],vec![Matrix::zeros(0,n).unwrap();h+1]).unwrap());
 let group=|start,groups|Matrix::new(groups,n,(0..groups*n).map(|i|r(((i%n)/4==start+i/n)as i128)).collect()).unwrap();
 let start=Instant::now();let rich=t.compile(vec![group(0,4);h+1]).unwrap();
 let rich_compile=start.elapsed().as_secs_f64()*1e6;
 let start=Instant::now();let poor=t.compile(vec![group(4,4);h+1]).unwrap();
 let poor_compile=start.elapsed().as_secs_f64()*1e6;
 let start=Instant::now();let target=t.compile(vec![group(0,2);h+1]).unwrap();
 let target_compile=start.elapsed().as_secs_f64()*1e6;
 let x=(0..n).map(|j|r(j as i128-12)).collect::<Vec<_>>();
 let mut warm=Vec::new();let mut replay=Vec::new();let mut encode=Vec::new();let mut chk=0;
 for i in 0..runs {
   let input=r(i as i128%7-3);
   let mut dense=x.clone();
   let (mut reuser,_)=Session::start(rich.clone(),&x,false).unwrap();
   let (mut recover,cp)=Session::start(poor.clone(),&x,true).unwrap();
   // Measure warm switch and replay from t=8; forward simulation not timed.
   for _ in 0..h {reuser.advance(&[input]).unwrap();recover.advance(&[input]).unwrap();for (j,v) in dense.iter_mut().enumerate(){*v=v.plus(r((j%3)as i128-1).times(input).unwrap()).unwrap();}}
   assert_eq!(recover.retained_input_slots(),h);assert_eq!(cp.retained_state_slots(),n);
   let now=Instant::now();let s=reuser.try_switch(target.clone()).unwrap();warm.push(now.elapsed());assert!(matches!(s,Switch::Reused{..}));
   let now=Instant::now();let s=recover.switch_with_checkpoint(target.clone(),&cp).unwrap();replay.push(now.elapsed());assert!(matches!(s,Switch::Replayed{steps:8,..}));
   let now=Instant::now();let oracle=(0..2).map(|i|(i*4..i*4+4).fold(Rat::ZERO,|v,j|v.plus(dense[j]).unwrap())).collect::<Vec<_>>();black_box(&oracle);encode.push(now.elapsed());
   assert_eq!(reuser.observe().unwrap(),oracle);assert_eq!(recover.observe().unwrap(),oracle);chk+=2;
 }
 println!("artificial 32-dimensional identity dynamics, h=8, 4->2 rank; {runs} repetitions per case");
 println!("cold plan compile (single run) rich={rich_compile:.3} us incompatible={poor_compile:.3} us target={target_compile:.3} us");
 println!("warm switch reused median={:.3} us; incompatible + checkpoint replay median={:.3} us",median(warm),median(replay));
 println!("already-retained full-state target-group sum median={:.3} us (does not include state evolution)",median(encode));
 println!("exact observed-vector comparisons={chk}; checkpoint payload=32 Rat + replay input payload=8 Rat; rank-2 runtime state payload=2 Rat");
 println!("No generic speedup claim: plan compile, trajectory start/advance, and checkpoint creation are outside timed switch; all A/B matrices copied per plan; RSS unmeasured.");
}
