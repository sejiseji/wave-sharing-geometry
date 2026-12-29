use std::sync::Arc;
use wsg_dynamic_observation::{Matrix,Model,Timeline,Rat,Strategy,Error};
use wsg_dynamic_observation::hybrid::{HybridRetention,HybridMode,HybridRoute,HybridError};
use wsg_dynamic_observation::rolling::*;

fn q(n:i128)->Rat{Rat::new(n,1).unwrap()}
fn m(r:usize,c:usize,v:&[i128])->Matrix{Matrix::new(r,c,v.iter().map(|&n|q(n)).collect()).unwrap()}
fn tl(h:usize)->Arc<Timeline>{
 Timeline::new(Model::new(vec![m(3,3,&[1,0,0,0,2,0,0,0,3]);h],vec![m(3,1,&[1,1,1]);h],vec![m(0,3,&[]);h+1]).unwrap())
}
fn family(h:usize)->Vec<Vec<Matrix>>{
 vec![vec![m(1,3,&[1,0,0]),m(2,3,&[0,1,0,1,1,0]),m(0,3,&[])];h+1]
}
#[test]
fn direct_reveal_once_epoch_and_recovery(){
 let t=tl(4);let bank=CandidateBank::new(t,family(4)).unwrap();
 let mut r=RollingRuntime::start(bank,&[q(2),q(3),q(4)]).unwrap();
 assert_eq!(r.observe(),Err(RollingError::NotRevealed{epoch:0}));
 assert_eq!(r.advance(&[q(0)]),Err(RollingError::NotRevealed{epoch:0}));
 assert_eq!(r.reveal(1,0),Err(RollingError::EpochMismatch{expected:0,actual:1}));
 assert_eq!(r.reveal(0,3),Err(RollingError::InvalidCandidate{epoch:0,id:3}));
 assert_eq!(r.reveal(0,1).unwrap(),vec![q(3),q(5)]);
 assert_eq!(r.reveal(0,1).unwrap(),vec![q(3),q(5)]);
 assert_eq!(r.reveal(0,0),Err(RollingError::AlreadyRevealed{epoch:0,chosen:1,requested:0}));
 r.advance(&[q(1)]).unwrap(); // [3,7,13]
 assert_eq!(r.revealed_candidate(),None);
 let sw=r.enter_reduced(Strategy::Coordinate,HybridRetention::Replay).unwrap();
 assert_eq!(sw.route,HybridRoute::Project);assert_eq!(r.rank(),2);
 assert_eq!(r.reveal(1,0).unwrap(),vec![q(3)]);
 r.advance(&[q(-1)]).unwrap(); // [2,13,38]
 assert_eq!(r.reveal(2,1).unwrap(),vec![q(13),q(15)]);
 let sw=r.enter_direct().unwrap();
 assert_eq!(sw.route,HybridRoute::ReplayRecovery);assert_eq!(sw.replay_steps,1);
 assert_eq!(r.observe().unwrap(),vec![q(13),q(15)]);assert_eq!(r.revealed_candidate(),Some(1));
 assert_eq!(r.retained_input_slots(),0);
 r.advance(&[q(0)]).unwrap();
 assert_eq!(r.reveal(3,2).unwrap(),vec![]);
 assert_eq!(r.observe().unwrap(),vec![]);
}
#[test]
fn no_source_cannot_recover_or_enable_replay_by_claim(){
 let bank=CandidateBank::new(tl(2),family(2)).unwrap();
 let mut r=RollingRuntime::start(bank,&[q(1),q(2),q(3)]).unwrap();
 r.enter_reduced(Strategy::RowSpace,HybridRetention::None).unwrap();
 assert_eq!(r.rank(),2);assert_eq!(r.reveal(0,1).unwrap(),vec![q(2),q(3)]);
 let g=r.generation();
 assert_eq!(r.enter_direct(),Err(RollingError::Hybrid(HybridError::NeedsRecovery)));
 assert_eq!(r.enter_reduced(Strategy::Full,HybridRetention::None),Err(RollingError::Hybrid(HybridError::NeedsRecovery)));
 assert_eq!(r.enter_reduced(Strategy::Coordinate,HybridRetention::Replay),Err(RollingError::Hybrid(HybridError::NeedsRecovery)));
 assert_eq!(r.generation(),g);assert_eq!(r.mode(),HybridMode::Reduced);
 assert_eq!(r.revealed_candidate(),Some(1));assert_eq!(r.observe().unwrap(),vec![q(2),q(3)]);
 r.advance(&[q(0)]).unwrap();
 assert_eq!(r.reveal(1,0).unwrap(),vec![q(1)]);
}
#[test]
fn full_rank_basis_recovers_without_replay(){
 let bank=CandidateBank::new(tl(2),family(2)).unwrap();
 let mut r=RollingRuntime::start(bank,&[q(1),q(2),q(3)]).unwrap();
 r.enter_reduced(Strategy::Full,HybridRetention::None).unwrap();
 r.reveal(0,2).unwrap();r.advance(&[q(1)]).unwrap();
 let sw=r.enter_direct().unwrap();assert_eq!(sw.route,HybridRoute::FullRankRecovery);
 assert_eq!(r.reveal(1,1).unwrap(),vec![q(5),q(7)]);
}
#[test]
fn malformed_bank_and_explicit_timeline_identity(){
 let t=tl(1);
 assert!(matches!(CandidateBank::new(t.clone(),family(0)),Err(RollingError::Shape)));
 assert!(matches!(CandidateBank::new(t.clone(),vec![vec![],vec![m(0,3,&[])]]),Err(RollingError::EmptyFamily{epoch:0})));
 assert!(matches!(CandidateBank::new(t.clone(),vec![vec![m(0,2,&[])],vec![m(0,3,&[])]]),Err(RollingError::Shape)));
 assert!(matches!(CandidateBank::new(t.clone(),vec![vec![m(0,3,&[]);65],vec![m(0,3,&[])]]),Err(RollingError::CandidateLimit{epoch:0})));
 assert!(matches!(CandidateBank::new(t.clone(),vec![vec![Matrix::zeros(33,3).unwrap();2],vec![m(0,3,&[])]]),Err(RollingError::UnionRowLimit{epoch:0})));
 let bank=CandidateBank::new(t.clone(),family(1)).unwrap();
 assert_eq!(bank.candidate_count(0),Some(3));assert_eq!(bank.candidate_rows(0,2),Some(0));
 assert_eq!(bank.union_rows(0),Some(3));assert_eq!(bank.union_entries(),18);
 assert!(matches!(RollingRuntime::start_on(tl(1),bank.clone(),&[q(1),q(2),q(3)]),Err(RollingError::WrongTimeline)));
 assert!(matches!(RollingRuntime::start(bank,&[q(1)]),Err(RollingError::Hybrid(HybridError::Computation(Error::Shape)))));
}
#[test]
fn model_entry_cap_enforced(){
 // 16 steps × (64² A +64² B) +17 ×64² C = 200,704 > 200,000
 let t=Timeline::new(Model::new(vec![Matrix::zeros(64,64).unwrap();16],
    vec![Matrix::zeros(64,64).unwrap();16],vec![Matrix::zeros(0,64).unwrap();17]).unwrap());
 assert!(matches!(CandidateBank::new(t,vec![vec![Matrix::zeros(64,64).unwrap()];17]),Err(RollingError::ModelLimit)));
}
#[test]
fn variable_dimensions_zero_rows_and_terminal(){
 let t=Timeline::new(Model::new(vec![m(0,1,&[]),m(2,0,&[])],vec![m(0,0,&[]),m(2,1,&[1,2])],
    vec![m(0,1,&[]),m(0,0,&[]),m(0,2,&[])]).unwrap());
 let bank=CandidateBank::new(t,vec![vec![m(0,1,&[])],vec![m(2,0,&[]),m(0,0,&[])],
    vec![m(2,2,&[1,0,0,1])]]).unwrap();
 let mut r=RollingRuntime::start(bank,&[q(3)]).unwrap();
 r.enter_reduced(Strategy::RowSpace,HybridRetention::None).unwrap();
 assert_eq!(r.reveal(0,0).unwrap(),vec![]);r.advance(&[]).unwrap();
 assert_eq!(r.reveal(1,0).unwrap(),vec![q(0),q(0)]);
 r.advance(&[q(4)]).unwrap();assert_eq!(r.reveal(2,0).unwrap(),vec![q(4),q(8)]);
 assert_eq!(r.advance(&[]),Err(RollingError::Hybrid(HybridError::InvalidTime)));
 assert_eq!(r.revealed_candidate(),Some(0));
 assert_eq!(r.enter_direct().unwrap().route,HybridRoute::FullRankRecovery);
}
#[test]
fn failed_reveal_advance_enter_and_recovery_atomic(){
 let t=tl(2);let f=vec![vec![m(1,3,&[1,0,0]),m(1,3,&[0,0,2])];3];
 let bank=CandidateBank::new(t,f).unwrap();
 let mut r=RollingRuntime::start(bank,&[q(1),q(1),q(1i128<<110)]).unwrap();
 assert_eq!(r.reveal(0,1),Err(RollingError::Hybrid(HybridError::Computation(Error::NumeratorLimit))));
 assert_eq!(r.revealed_candidate(),None);assert_eq!(r.reveal(0,0).unwrap(),vec![q(1)]);
 assert_eq!(r.enter_reduced(Strategy::Coordinate,HybridRetention::Replay),Err(RollingError::Hybrid(HybridError::Computation(Error::NumeratorLimit))));
 assert_eq!(r.mode(),HybridMode::Direct);assert_eq!(r.generation(),0);
 assert_eq!(r.advance(&[]),Err(RollingError::Hybrid(HybridError::Computation(Error::Shape))));
 assert_eq!(r.advance(&[q(0)]),Err(RollingError::Hybrid(HybridError::Computation(Error::NumeratorLimit))));
 assert_eq!(r.revealed_candidate(),Some(0));assert_eq!(r.time(),0);
 let bank=CandidateBank::new(tl(2),family(2)).unwrap();
 let mut r=RollingRuntime::start(bank,&[q(1),q(1),q(1i128<<110)]).unwrap();
 r.enter_reduced(Strategy::Coordinate,HybridRetention::Replay).unwrap();
 r.reveal(0,0).unwrap();r.advance(&[q(0)]).unwrap();
 assert_eq!(r.reveal(1,0).unwrap(),vec![q(1)]);
 let g=r.generation();assert_eq!(r.enter_direct(),Err(RollingError::Hybrid(HybridError::Computation(Error::NumeratorLimit))));
 assert_eq!(r.generation(),g);assert_eq!(r.revealed_candidate(),Some(0));assert_eq!(r.retained_input_slots(),1);
}
#[test]
fn future_union_preserves_unrevealed_choice(){
 // At epoch 0 chosen observation is x0; future alternative x2 depends on x1.
 let t=Timeline::new(Model::new(vec![m(3,3,&[1,0,0,0,1,0,0,1,0])],
    vec![m(3,0,&[])],vec![m(0,3,&[]);2]).unwrap());
 let bank=CandidateBank::new(t,vec![vec![m(1,3,&[1,0,0])],
    vec![m(1,3,&[1,0,0]),m(1,3,&[0,0,1])]]).unwrap();
 let mut r=RollingRuntime::start(bank,&[q(2),q(9),q(5)]).unwrap();
 r.enter_reduced(Strategy::RowSpace,HybridRetention::None).unwrap();
 assert_eq!(r.rank(),2);
 r.reveal(0,0).unwrap();r.advance(&[]).unwrap();
 assert_eq!(r.reveal(1,1).unwrap(),vec![q(9)]);
}
#[test]
fn independent_online_oracle_for_all_strategies(){
 let mut cases=0;
 for seed in 0..64i128{
  for strategy in [Strategy::Full,Strategy::Coordinate,Strategy::RowSpace]{
   let t=tl(5);let bank=CandidateBank::new(t,family(5)).unwrap();
   let mut x=[seed%4-1,seed%5-2,seed%7-3];
   let mut r=RollingRuntime::start(bank,&x.map(q)).unwrap();
   for at in 0..=5{
    if at==1||at==4{r.enter_reduced(strategy,HybridRetention::Replay).unwrap();}
    if at==3{r.enter_direct().unwrap();}
    let id=((seed*3+at as i128*7+seed/3)%3) as usize;
    let expect=match id{0=>vec![q(x[0])],1=>vec![q(x[1]),q(x[0]+x[1])],_=>vec![]};
    assert_eq!(r.reveal(at,id).unwrap(),expect);
    assert_eq!(r.observe().unwrap(),expect);
    if at<5{let u=(seed+at as i128)%5-2;r.advance(&[q(u)]).unwrap();x=[x[0]+u,2*x[1]+u,3*x[2]+u];}
    cases+=1;
   }
  }
 }
 assert_eq!(cases,1152);
}
#[test]
fn unrevealed_future_numeric_failure_is_conservative(){
 let t=Timeline::new(Model::new(vec![m(1,1,&[1])],vec![m(1,0,&[])],vec![m(0,1,&[]);2]).unwrap());
 let bank=CandidateBank::new(t,vec![vec![m(1,1,&[1])],vec![m(1,1,&[1]),m(1,1,&[2])]]).unwrap();
 let mut r=RollingRuntime::start(bank,&[q(1i128<<110)]).unwrap();
 r.enter_reduced(Strategy::Coordinate,HybridRetention::Replay).unwrap();
 assert_eq!(r.reveal(0,0).unwrap(),vec![q(1i128<<110)]);
 assert_eq!(r.advance(&[]),Err(RollingError::Hybrid(HybridError::Computation(Error::NumeratorLimit))));
 assert_eq!(r.time(),0);assert_eq!(r.revealed_candidate(),Some(0));assert_eq!(r.retained_input_slots(),0);
 // Recover whole state legitimately, then direct mode may proceed and reveal
 // only the representable current actual candidate.
 r.enter_direct().unwrap();r.advance(&[]).unwrap();
 assert_eq!(r.reveal(1,0).unwrap(),vec![q(1i128<<110)]);
}
