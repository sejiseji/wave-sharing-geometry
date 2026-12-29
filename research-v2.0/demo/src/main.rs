// Discrete wave-inspired hearing mechanic; not acoustic pressure, dB, or actual audio.
use std::{env,fs::File,io::Write};
use wsg_dynamic_observation::{Rat,Matrix,Model,Timeline,Strategy};
use wsg_dynamic_observation::hybrid::{HybridRuntime,HybridRetention,HybridMode};
use wsg_dynamic_observation::rolling::{CandidateBank,RollingRuntime,RollingError};
const W:usize=5;const H:usize=5;const S:usize=W*H;const N:usize=2*S;const T:usize=14;
const GROUPS:[[(usize,usize,&str);3];3]=[
 [(1,1,"left_guard"),(4,1,"hidden_north"),(2,2,"doorway")],
 [(0,2,"source_near"),(3,2,"right_guard"),(4,4,"hidden_south")],
 [(0,4,"left_corner"),(3,3,"right_south"),(4,0,"hidden_far")],
];
fn r(n:i128,d:i128)->Rat{Rat::new(n,d).unwrap()}
fn ix(x:usize,y:usize)->usize{y*W+x}
fn abs(v:Rat)->Rat{let(a,b)=v.parts();r(a.abs(),b)}
fn le(a:Rat,b:Rat)->bool{let(an,ad)=a.parts();let(bn,bd)=b.parts();an*bd<=bn*ad}
fn show(v:Rat)->String{let(n,d)=v.parts();format!("{n}/{d}")}
fn fp(v:Rat)->f64{let(n,d)=v.parts();n as f64/d as f64}
fn class(lo:Rat,hi:Rat,threshold:Rat)->&'static str{if le(threshold,lo){"hears"}else if !le(threshold,hi){"not_heard"}else{"uncertain"}}
fn mv(m:&Matrix,x:&[Rat])->Vec<Rat>{
 (0..m.rows()).map(|i|(0..m.cols()).fold(Rat::ZERO,|v,j|v.plus(m.get(i,j).unwrap().times(x[j]).unwrap()).unwrap())).collect()
}
fn model()->(Vec<Matrix>,Vec<Matrix>,Vec<Vec<Matrix>>){
 let mut a=vec![Rat::ZERO;N*N];let mut b=vec![Rat::ZERO;N];
 for i in 0..S{let(x,y)=(i%W,i/W);let mut degree=0;
 // Wall lies on boundary between columns 1 and 2, except open doorway at y=2.
 for j in 0..S{let(xx,yy)=(j%W,j/W);if x.abs_diff(xx)+y.abs_diff(yy)!=1{continue}
 if (x<2)!=(xx<2)&&y!=2{continue}degree+=1;a[i*N+j]=r(1,4);}
 a[i*N+i]=r(8-degree,4);a[i*N+i+S]=r(-1,1);a[(i+S)*N+i]=Rat::ONE;}
 b[ix(0,2)]=Rat::ONE;
 let groups=GROUPS.iter().map(|g|{let mut c=vec![Rat::ZERO;3*N];for(k,&(x,y,_))in g.iter().enumerate(){c[k*N+ix(x,y)]=Rat::ONE}Matrix::new(3,N,c).unwrap()}).collect::<Vec<_>>();
 (vec![Matrix::new(N,N,a).unwrap();T],vec![Matrix::new(N,1,b).unwrap();T],vec![groups;T+1])
}
fn route(scenario:usize,t:usize)->usize{(scenario+t*2+t*t/4)%GROUPS.len()}
fn main(){
 let dir=env::args().nth(1).unwrap_or("results".into());std::fs::create_dir_all(&dir).unwrap();
 let mut csv=File::create(format!("{dir}/hearing.csv")).unwrap();
 let mut log=File::create(format!("{dir}/verification.txt")).unwrap();
 writeln!(csv,"scenario,epoch,candidate,npc,x,y,wave_exact,abs_amplitude,decimal_amplitude,threshold,exact_class,q_lower,q_upper,quantized_class,mode,rank").unwrap();
 let(a,b,bank)=model();let x0=vec![Rat::ZERO;N];
 let timeline=Timeline::new(Model::new(a.clone(),b.clone(),(0..=T).map(|_|Matrix::zeros(0,N).unwrap()).collect()).unwrap());
 let declared=CandidateBank::new(timeline.clone(),bank.clone()).unwrap();let mut exact_count=0;let mut counts=[0usize;3];let mut refusals=0;
 let threshold=r(3,16);
 for scenario in 0..3{
  let mut rt=RollingRuntime::start(declared.clone(),&x0).unwrap();
  let mut native=HybridRuntime::start(timeline.clone(),&x0).unwrap();let mut oracle=x0.clone();
  let p=rt.enter_reduced(Strategy::Coordinate,HybridRetention::Replay).unwrap();
  writeln!(log,"scenario={scenario} entry={:?} rank {} -> {}",p.route,p.rank_before,p.rank_after).unwrap();
  for t in 0..=T{
   if t==8{let p=rt.enter_direct().unwrap();writeln!(log,"scenario={scenario} epoch={t} return={:?} replay_steps={}",p.route,p.replay_steps).unwrap()}
   if t==10{let p=rt.enter_reduced(Strategy::Coordinate,HybridRetention::Replay).unwrap();writeln!(log,"scenario={scenario} epoch={t} re-entry={:?} rank {} -> {}",p.route,p.rank_before,p.rank_after).unwrap()}
   let id=route(scenario,t);let observed=rt.reveal(t,id).unwrap();let native_result=native.observe(&bank[t][id]).unwrap();let expected=mv(&bank[t][id],&oracle);
   assert_eq!(observed,expected);assert_eq!(native_result,expected);assert_eq!(rt.observe().unwrap(),observed);
   if t==3{let now=rt.time();let gen=rt.generation();let rank=rt.rank();
    assert!(matches!(rt.reveal(t,(id+1)%3),Err(RollingError::AlreadyRevealed{..})));
    assert!(matches!(rt.reveal(t+1,id),Err(RollingError::EpochMismatch{..})));
    assert!(matches!(rt.reveal(t,3),Err(RollingError::InvalidCandidate{..})));
    assert_eq!(rt.time(),now);assert_eq!(rt.generation(),gen);assert_eq!(rt.rank(),rank);assert_eq!(rt.revealed_candidate(),Some(id));assert_eq!(rt.observe().unwrap(),observed);refusals+=3;
    writeln!(log,"scenario={scenario} epoch={t}: conflicting/future/out-of-family reveals refused; state and chosen observations unchanged").unwrap();
   }
   for(k,&wave)in observed.iter().enumerate(){let(x,y,npc)=GROUPS[id][k];let mag=abs(wave);let exact_class=class(mag,mag,threshold);
    // Purely demonstrative conservative amplitude quantization certificate:
    // because k=floor(8*|wave|), k/8 <= |wave| < (k+1)/8. No approximate wave solver.
    let(n,d)=mag.parts();let q=n*8/d;let lo=r(q,8);let hi=r(q+1,8);assert!(le(lo,mag)&&le(mag,hi));
    let quantized_class=class(lo,hi,threshold);if quantized_class!="uncertain"{assert_eq!(exact_class,quantized_class)}
    counts[match quantized_class{"hears"=>0,"not_heard"=>1,_=>2}]+=1;exact_count+=1;
    writeln!(csv,"{scenario},{t},{id},{npc},{x},{y},{},{},{:.8},{},{exact_class},{},{},{quantized_class},{:?},{}",show(wave),show(mag),fp(mag),show(threshold),show(lo),show(hi),rt.mode(),rt.rank()).unwrap();
   }
   if t<T{let input=vec![if t==0{r(1,1)}else if t==1{r(1,2)}else{Rat::ZERO}];rt.advance(&input).unwrap();native.advance(&input).unwrap();oracle=mv(&a[t],&oracle).into_iter().zip(mv(&b[t],&input)).map(|(l,r)|l.plus(r).unwrap()).collect();assert!(rt.revealed_candidate().is_none())}
  }
  let end=rt.enter_direct().unwrap();writeln!(log,"scenario={scenario} final return={:?} replay_steps={} rank {} -> {}",end.route,end.replay_steps,end.rank_before,end.rank_after).unwrap();assert_eq!(rt.mode(),HybridMode::Direct);
 }
 writeln!(log,"exact scalar comparisons={exact_count}; rejected invalid reveals={refusals}; quantization hears={} not_heard={} uncertain={}; all non-uncertain quantized classifications agree with exact",counts[0],counts[1],counts[2]).unwrap();
 println!("exact {exact_count}; refusals {refusals}; quantized class counts {counts:?}; outputs {dir}");
}
