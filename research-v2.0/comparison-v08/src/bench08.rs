#[path="bench08_fixtures/holdout.rs"]mod holdout;
use holdout::*;
use std::{sync::Arc,time::Instant,hint::black_box};
use wsg_dynamic_observation::{Matrix,Rat,Model,Timeline,Strategy};
use wsg_dynamic_observation::hybrid::{HybridRuntime,HybridRetention,HybridMode};
use wsg_dynamic_observation::rolling::{RollingRuntime,CandidateBank,RollingError};
fn us(t:Instant)->f64{t.elapsed().as_secs_f64()*1e6}
fn mv(m:&Matrix,x:&[Rat])->Vec<Rat>{(0..m.rows()).map(|i|(0..m.cols()).fold(Rat::ZERO,|s,j|s.plus(m.get(i,j).unwrap().times(x[j]).unwrap()).unwrap())).collect()}
fn oracle(a:&[Matrix],b:&[Matrix],bank:&[Vec<Matrix>],route:&[usize],x:&[Rat],u:&[Vec<Rat>])->Vec<Vec<Rat>>{
let mut z=x.to_vec();let mut ys=vec![];for t in 0..bank.len(){ys.push(mv(&bank[t][route[t]],&z));if t<u.len(){z=mv(&a[t],&z).into_iter().zip(mv(&b[t],&u[t])).map(|(l,r)|l.plus(r).unwrap()).collect()}}ys}
#[derive(Default)]struct M{wall:f64,bank:f64,start:f64,enter:f64,ret:f64,adv:f64,obs:f64,verify:f64,compared:usize,peak:usize,min_rank:usize,peak_rank:usize,cp:usize,history:usize,union_entries:usize,union_rows:usize,return_route:String}
fn check(m:&mut M,got:Vec<Rat>,y:&[Rat]){let p=Instant::now();assert_eq!(got,y);m.compared+=got.len();m.verify+=us(p)}
fn account(m:&mut M,r:&RollingRuntime){m.peak=m.peak.max(r.logical_slots());m.min_rank=m.min_rank.min(r.rank());m.peak_rank=m.peak_rank.max(r.rank());m.cp=m.cp.max(r.retained_checkpoint_slots());m.history=m.history.max(r.retained_input_slots());}
fn native(c:Case,tl:&Arc<Timeline>,bank:&[Vec<Matrix>],route:&[usize],x:&[Rat],u:&[Vec<Rat>],y:&[Vec<Rat>])->(M,Result<(),String>){
let mut m=M{min_rank:c.w*c.h*2,peak_rank:c.w*c.h*2,peak:c.w*c.h*2,..Default::default()};let w=Instant::now();let status=(||->Result<(),String>{let p=Instant::now();let mut rt=HybridRuntime::start(tl.clone(),x).map_err(|e|format!("{e:?}"))?;m.start=us(p);
for t in 0..=c.steps{if t>0{let p=Instant::now();rt.advance(&u[t-1]).map_err(|e|format!("{e:?}"))?;m.adv+=us(p)}let p=Instant::now();let got=black_box(rt.observe(&bank[t][route[t]]).map_err(|e|format!("{e:?}"))?);m.obs+=us(p);check(&mut m,got,&y[t])}Ok(())})();m.wall=us(w)-m.verify;(m,status)}
fn rolling(c:Case,tl:&Arc<Timeline>,families:&[Vec<Matrix>],route:&[usize],x:&[Rat],u:&[Vec<Rat>],y:&[Vec<Rat>],v:&str)->(M,Result<(),String>){
let mut m=M{min_rank:c.w*c.h*2,..Default::default()};let w=Instant::now();let status=(||->Result<(),String>{
let p=Instant::now();let bank=CandidateBank::new(tl.clone(),families.to_vec()).map_err(|e|format!("bank {e:?}"))?;m.bank=us(p);m.union_entries=bank.union_entries();m.union_rows=(0..=c.steps).map(|t|bank.union_rows(t).unwrap()).max().unwrap();
let p=Instant::now();let mut rt=RollingRuntime::start(bank,x).map_err(|e|format!("start {e:?}"))?;m.start=us(p);account(&mut m,&rt);
if v!="rolling_direct"{let p=Instant::now();let strategy=if v.starts_with("row"){Strategy::RowSpace}else if v.starts_with("coord"){Strategy::Coordinate}else{Strategy::Full};let keep=if v.ends_with("return"){HybridRetention::Replay}else{HybridRetention::None};rt.enter_reduced(strategy,keep).map_err(|e|format!("enter {e:?}"))?;m.enter=us(p);account(&mut m,&rt)}
for t in 0..=c.steps{
if t>0{let p=Instant::now();rt.advance(&u[t-1]).map_err(|e|format!("advance{t} {e:?}"))?;m.adv+=us(p);account(&mut m,&rt)}
if t==c.steps/2&&v.ends_with("return"){let p=Instant::now();let s=rt.enter_direct().map_err(|e|format!("return {e:?}"))?;m.ret=us(p);m.return_route=format!("{:?}:{}",s.route,s.replay_steps);account(&mut m,&rt)}
let p=Instant::now();let got=black_box(rt.reveal(t,route[t]).map_err(|e|format!("reveal{t} {e:?}"))?);m.obs+=us(p);check(&mut m,got,&y[t]);}
Ok(())})();m.wall=us(w)-m.verify;(m,status)}
fn safety(c:Case){let(a,b,bank,route,x,u)=fixture(c,101);let make=||Timeline::new(Model::new(a.clone(),b.clone(),(0..=c.steps).map(|_|Matrix::zeros(0,2*c.w*c.h).unwrap()).collect()).unwrap());
let tl=make();let bank=CandidateBank::new(tl.clone(),bank).unwrap();assert!(matches!(RollingRuntime::start_on(make(),bank.clone(),&x),Err(RollingError::WrongTimeline)));
let mut rt=RollingRuntime::start(bank,&x).unwrap();let y=rt.reveal(0,route[0]).unwrap();assert!(matches!(rt.reveal(0,(route[0]+1)%c.k),Err(RollingError::AlreadyRevealed{..})));assert!(matches!(rt.reveal(1,0),Err(RollingError::EpochMismatch{..})));assert!(matches!(rt.reveal(0,c.k),Err(RollingError::InvalidCandidate{..})));assert_eq!(rt.observe().unwrap(),y);assert_eq!(rt.revealed_candidate(),Some(route[0]));assert_eq!(rt.mode(),HybridMode::Direct);assert_eq!(rt.generation(),0);rt.advance(&u[0]).unwrap();assert!(matches!(rt.advance(&u[1]),Err(RollingError::NotRevealed{..})));assert_eq!(rt.time(),1);assert_eq!(rt.revealed_candidate(),None)}
fn main(){println!("case,rep,variant,status,wall_us,bank_us,start_us,enter_us,return_us,advance_us,reveal_us,compared,peak_logical_slots,min_rank,peak_rank,checkpoint_slots,input_slots,union_entries,union_rows_max,return_route,error");
for c in CASES{for rep in 0..7{let(a,b,bank,route,x,u)=fixture(c,71+rep);let y=oracle(&a,&b,&bank,&route,&x,&u);let tl=Timeline::new(Model::new(a,b,(0..=c.steps).map(|_|Matrix::zeros(0,c.w*c.h*2).unwrap()).collect()).unwrap());
let mut variants=["native_direct","rolling_direct","row_stay","coord_stay","row_return","coord_return","full_stay"];if rep%2==1{variants.reverse()}
for v in variants{let(m,status)=if v=="native_direct"{native(c,&tl,&bank,&route,&x,&u,&y)}else{rolling(c,&tl,&bank,&route,&x,&u,&y,v)};let ok=status.is_ok();let err=status.err().unwrap_or_default().replace(',',";");println!("{},{rep},{v},{},{:.5},{:.5},{:.5},{:.5},{:.5},{:.5},{:.5},{},{},{},{},{},{},{},{},{},{}",c.id,if ok{"ok"}else{"refused"},m.wall,m.bank,m.start,m.enter,m.ret,m.adv,m.obs,m.compared,m.peak,m.min_rank,m.peak_rank,m.cp,m.history,m.union_entries,m.union_rows,m.return_route,err)}
} safety(c);}}
