use wsg_guarded_rolling::*;
fn q(n:i128)->Rat{Rat::new(n,1).unwrap()}
fn m(r:usize,c:usize,v:&[i128])->Matrix{Matrix::new(r,c,v.iter().map(|&n|q(n)).collect()).unwrap()}
fn limits(slots:u64,steps:u64,work:u64)->Limits{Limits{max_logical_slots:slots,max_replay_steps:steps,max_replay_scalar_ops:work}}
fn start(l:Limits)->GuardedRolling{
 GuardedRolling::start(vec![m(3,3,&[1,0,0,0,2,0,0,0,3]);4],vec![m(3,1,&[1,1,1]);4],
  vec![3;5],vec![vec![m(1,3,&[1,0,0]),m(1,3,&[0,1,0]),m(0,3,&[])];5],&[q(2),q(3),q(4)],l).unwrap()
}
#[test]
fn real_budget_refusal_preserves_reveal_then_recovers(){
 let mut r=start(limits(8,1,1000));
 assert_eq!(r.observe(),Err(GuardedError::NotRevealed{epoch:0}));
 r.reveal(0,0).unwrap();r.enter_reduced(Strategy::Coordinate,HybridRetention::Replay).unwrap();
 let initial=r.receipt().unwrap();assert_eq!(initial.logical_slots,5);
 assert_eq!(initial.source,Source::RetainedReplay{checkpoint_epoch:0});
 r.advance(&[q(1)]).unwrap();
 assert_eq!(r.reveal(1,1).unwrap(),vec![q(7)]);
 let before=r.receipt().unwrap();
 assert_eq!(before.logical_slots,6);assert_eq!(before.replay_steps,1);
 assert_eq!(r.advance(&[q(1)]),Err(GuardedError::Resource(Refusal::ReplaySteps)));
 assert_eq!(r.receipt().unwrap(),before);assert_eq!(r.revealed_candidate(),Some(1));
 assert_eq!(r.observe().unwrap(),vec![q(7)]);
 // An earlier receipt was not a future permission. Actual native recovery is
 // required to reset retained replay work/steps.
 assert_eq!(initial.replay_steps,0);
 let sw=r.enter_direct().unwrap();assert_eq!(sw.route,HybridRoute::ReplayRecovery);assert_eq!(sw.replay_steps,1);
 assert_eq!(r.receipt().unwrap().source,Source::NativeDirect);
 assert_eq!(r.observe().unwrap(),vec![q(7)]);
 r.advance(&[q(2)]).unwrap();assert_eq!(r.reveal(2,0).unwrap(),vec![q(5)]);
}
#[test]
fn slots_and_no_source_refusal_are_atomic(){
 let mut r=start(limits(4,4,1000));r.reveal(0,1).unwrap();let before=r.receipt().unwrap();
 assert_eq!(r.enter_reduced(Strategy::Coordinate,HybridRetention::Replay),Err(GuardedError::Resource(Refusal::LogicalSlots)));
 assert_eq!(r.enter_reduced(Strategy::Coordinate,HybridRetention::None),Err(GuardedError::Resource(Refusal::WouldLoseSource)));
 assert_eq!(r.receipt().unwrap(),before);assert_eq!(r.observe().unwrap(),vec![q(3)]);
 // Full rank needs no retained source.
 r.enter_reduced(Strategy::Full,HybridRetention::None).unwrap();
 assert_eq!(r.receipt().unwrap().source,Source::FullRank);
 r.advance(&[q(1)]).unwrap();assert_eq!(r.reveal(1,0).unwrap(),vec![q(3)]);
 assert_eq!(r.enter_direct().unwrap().route,HybridRoute::FullRankRecovery);
}
#[test]
fn replay_work_cap_and_bad_input(){
 let mut r=start(limits(100,4,12)); // rank2 * full3 *2 = 12 at t0; next >12
 r.enter_reduced(Strategy::RowSpace,HybridRetention::Replay).unwrap();r.reveal(0,0).unwrap();
 let before=r.receipt().unwrap();assert_eq!(before.replay_scalar_ops,12);
 assert_eq!(r.advance(&[]),Err(GuardedError::Resource(Refusal::InvalidInput)));
 assert_eq!(r.advance(&[q(1)]),Err(GuardedError::Resource(Refusal::ReplayWork)));
 assert_eq!(r.receipt().unwrap(),before);assert_eq!(r.observe().unwrap(),vec![q(2)]);
}
#[test]
fn arbitrary_epoch_and_candidate_reveal_refused(){
 let mut r=start(limits(100,4,1000));
 assert_eq!(r.reveal(1,0),Err(GuardedError::EpochMismatch{expected:0,actual:1}));
 assert_eq!(r.reveal(0,3),Err(GuardedError::InvalidCandidate{epoch:0,id:3}));
 assert_eq!(r.reveal(0,1).unwrap(),vec![q(3)]);
 assert_eq!(r.reveal(0,1).unwrap(),vec![q(3)]);
 assert_eq!(r.reveal(0,0),Err(GuardedError::AlreadyRevealed{epoch:0,chosen:1,requested:0}));
 r.advance(&[q(0)]).unwrap();
 assert_eq!(r.reveal(0,1),Err(GuardedError::EpochMismatch{expected:1,actual:0}));
 assert_eq!(r.observe(),Err(GuardedError::NotRevealed{epoch:1}));
 assert_eq!(r.reveal(1,2).unwrap(),vec![]);
 assert_eq!(r.observe().unwrap(),vec![]);
}
#[test]
fn malformed_inputs_and_bank(){
 let a=vec![m(1,1,&[1])];let b=vec![m(1,0,&[])];let lim=limits(100,4,1000);
 assert!(matches!(GuardedRolling::start(a.clone(),b.clone(),vec![1],vec![vec![m(1,1,&[1])]],&[q(1)],lim),Err(GuardedError::Resource(Refusal::Hybrid(HybridError::Computation(ModelError::Shape))))));
 assert!(matches!(GuardedRolling::start(a.clone(),b.clone(),vec![1,1],vec![vec![m(1,1,&[1])]],&[q(1)],lim),Err(GuardedError::Family(RollingError::Shape))));
 assert!(matches!(GuardedRolling::start(a.clone(),b.clone(),vec![1,1],vec![vec![],vec![m(1,1,&[1])]],&[q(1)],lim),Err(GuardedError::Family(RollingError::EmptyFamily{epoch:0}))));
 assert!(matches!(GuardedRolling::start(a,b,vec![1,1],vec![vec![m(0,1,&[]);65],vec![m(1,1,&[1])]],&[q(1)],lim),Err(GuardedError::Family(RollingError::CandidateLimit{epoch:0}))));
}
#[test]
fn future_direct_reserve_not_just_rank(){
 let mut r=GuardedRolling::start(vec![m(3,1,&[1,1,1])],vec![m(3,0,&[])],vec![1,3],
   vec![vec![m(0,1,&[])],vec![m(0,3,&[])]],&[q(1)],limits(2,4,1000)).unwrap();
 r.enter_reduced(Strategy::Coordinate,HybridRetention::Replay).unwrap();r.reveal(0,0).unwrap();
 let before=r.receipt().unwrap();assert_eq!(before.rank,0);
 assert_eq!(r.advance(&[]),Err(GuardedError::Resource(Refusal::LogicalSlots)));
 assert_eq!(r.receipt().unwrap(),before);assert_eq!(r.revealed_candidate(),Some(0));
}
#[test]
fn actual_replay_failure_does_not_erase_source(){
 let mut r=GuardedRolling::start(vec![m(2,2,&[1,0,0,2])],vec![m(2,0,&[])],vec![2,2],
  vec![vec![m(1,2,&[1,0])];2],&[q(1),q(1i128<<110)],limits(10,1,1000)).unwrap();
 r.enter_reduced(Strategy::Coordinate,HybridRetention::Replay).unwrap();
 r.reveal(0,0).unwrap();r.advance(&[]).unwrap();r.reveal(1,0).unwrap();
 let before=r.receipt().unwrap();assert_eq!(before.source,Source::RetainedReplay{checkpoint_epoch:0});
 assert_eq!(r.enter_direct(),Err(GuardedError::Resource(Refusal::Hybrid(HybridError::Computation(ModelError::NumeratorLimit)))));
 assert_eq!(r.receipt().unwrap(),before);assert_eq!(r.observe().unwrap(),vec![q(1)]);
}
#[test]
fn independent_online_trajectory_oracle(){
 let mut count=0;
 for seed in 0..32i128{for strategy in [Strategy::Full,Strategy::Coordinate,Strategy::RowSpace]{
  let mut r=start(limits(100,4,1000));let mut x=[2,3,4];
  for at in 0..=4{
   if at==1||at==3{r.enter_reduced(strategy,HybridRetention::Replay).unwrap();}
   if at==2||at==4{r.enter_direct().unwrap();}
   let id=((seed+at as i128*2)%3) as usize;
   let expect=if id==2{vec![]}else{vec![q(x[id])]};
   assert_eq!(r.reveal(at,id).unwrap(),expect);
   assert_eq!(r.observe().unwrap(),expect);
   if at<4{
    let u=(seed+at as i128)%5-2;r.advance(&[q(u)]).unwrap();
    x=[x[0]+u,2*x[1]+u,3*x[2]+u];
   }
   count+=1;
  }
 }}
 assert_eq!(count,480);
}
