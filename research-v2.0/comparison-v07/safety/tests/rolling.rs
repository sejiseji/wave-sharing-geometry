use wsg_rolling_safety::*;
fn tr(n:u128,d:u128,i:u128)->Transition{Transition::new(Gain::new(n,d).unwrap(),i)}
fn schedule(t:Vec<u128>,f:Vec<Vec<Transition>>)->SafetySchedule{SafetySchedule::new(t,f).unwrap()}
#[test]
fn postpone_only_if_recovery_window_remains(){
 let s=schedule(vec![10;5],vec![vec![tr(2,1,0)];4]);
 assert!(matches!(s.decide(0,1,2),Decision::Continue{guard} if guard.bounds==vec![1,2,4,8]));
 assert!(matches!(s.decide(1,2,2),Decision::StartRecovery{guard,reason:SafetyError::ToleranceExceeded{at:4,bound:16,tolerance:10}} if guard.bounds==vec![2,4,8]));
 assert!(matches!(s.decide(2,4,2),Decision::FailClosed{reason:SafetyError::ToleranceExceeded{at:4,bound:16,tolerance:10}}));
}
#[test]
fn zero_lead_and_terminal(){
 let s=schedule(vec![5,1],vec![vec![tr(1,1,0)]]);
 assert!(matches!(s.decide(0,2,0),Decision::StartRecovery{guard,..} if guard.bounds==vec![2]));
 assert!(matches!(s.decide(0,1,0),Decision::Continue{guard} if guard.bounds==vec![1,1]));
 assert!(matches!(s.decide(1,1,0),Decision::StartRecovery{guard,reason:SafetyError::HorizonInsufficient{at:1,needed:1,available:0}} if guard.steps()==0));
 assert!(matches!(s.decide(1,1,1),Decision::FailClosed{reason:SafetyError::HorizonInsufficient{..}}));
 assert!(matches!(s.decide(1,2,0),Decision::FailClosed{reason:SafetyError::ToleranceExceeded{..}}));
}
#[test]
fn malformed_schedule_and_lead(){
 assert_eq!(Gain::new(1,0),Err(SafetyError::ZeroDenominator));
 assert!(matches!(SafetySchedule::new(vec![],vec![]),Err(SafetyError::Shape)));
 assert!(matches!(SafetySchedule::new(vec![1],vec![vec![tr(1,1,0)]]),Err(SafetyError::Shape)));
 assert!(matches!(SafetySchedule::new(vec![1,1],vec![vec![]]),Err(SafetyError::EmptyFamily{at:0})));
 let s=schedule(vec![1],vec![]);
 assert_eq!(s.decide(usize::MAX,0,0),Decision::FailClosed{reason:SafetyError::InvalidEpoch{at:usize::MAX}});
 assert_eq!(s.decide(0,0,usize::MAX),Decision::FailClosed{reason:SafetyError::HorizonInsufficient{at:0,needed:usize::MAX,available:0}});
}
#[test]
fn joint_family_max_not_separate_extrema(){
 let s=schedule(vec![100;2],vec![vec![tr(3,1,0),tr(1,1,5)]]);
 assert_eq!(s.next_bound(0,4),Ok(12)); // not (3*4)+5
 assert_eq!(s.next_bound(0,1),Ok(6));
}
#[test]
fn checked_rounding_zero_and_overflow(){
 let s=schedule(vec![u128::MAX;4],vec![vec![tr(1,2,0)],vec![tr(0,1,7)],vec![tr(u128::MAX,1,0)]]);
 assert_eq!(s.next_bound(0,3),Ok(2));
 assert_eq!(s.next_bound(0,0),Ok(0));
 assert_eq!(s.next_bound(1,u128::MAX),Ok(7));
 assert_eq!(s.next_bound(2,2),Err(SafetyError::ArithmeticOverflow{at:2}));
 assert!(matches!(s.decide(1,4,1),Decision::StartRecovery{guard,reason:SafetyError::ArithmeticOverflow{at:2}} if guard.bounds==vec![4,7]));
 assert_eq!(s.decide(1,4,2),Decision::FailClosed{reason:SafetyError::ArithmeticOverflow{at:2}});
 let add=schedule(vec![u128::MAX;2],vec![vec![tr(1,1,1)]]);
 assert_eq!(add.next_bound(0,u128::MAX),Err(SafetyError::ArithmeticOverflow{at:0}));
 let reduce=schedule(vec![u128::MAX;2],vec![vec![tr(u128::MAX,u128::MAX,0)]]);
 assert_eq!(reduce.next_bound(0,u128::MAX),Ok(u128::MAX));
}
#[test]
fn per_epoch_tolerance_including_completion(){
 let s=schedule(vec![10,10,2],vec![vec![tr(1,1,0)];2]);
 assert!(matches!(s.decide(0,3,1),Decision::StartRecovery{guard,reason:SafetyError::ToleranceExceeded{at:2,..}} if guard.bounds==vec![3,3]));
 assert!(matches!(s.decide(0,3,2),Decision::FailClosed{reason:SafetyError::ToleranceExceeded{at:2,..}}));
}
/// Independent exact integer oracle: enumerate every possible paired future
/// transition sequence, with independent ceiling formula in small bounded inputs.
fn exact_oracle(start:u128,f:&[Vec<(u128,u128,u128)>])->Vec<u128>{
 let mut states=vec![start];let mut out=vec![start];
 for family in f{
   let mut next=vec![];
   for &x in &states{
     for &(n,d,i) in family{next.push((n*x+d-1)/d+i);}
   }
   out.push(*next.iter().max().unwrap());states=next;
 }
 out
}
#[test]
fn independently_enumerated_oracle(){
 let mut cases=0;
 for seed in 0u128..64{
   let fam=(0..4).map(|t|(0..3).map(|j|((seed+t+j*3)%5,1+(seed*3+t*2+j)%4,(seed+t*3+j)%3)).collect::<Vec<_>>()).collect::<Vec<_>>();
   let tol=(0..=4).map(|t|1+(seed*7+t*5)%20).collect::<Vec<_>>();
   let s=schedule(tol.clone(),fam.iter().map(|f|f.iter().map(|&(n,d,i)|tr(n,d,i)).collect()).collect());
   for at in 0..=4{for start in 0..8{for lead in 0..=5{
     let bounds=exact_oracle(start,&fam[at..]);
     let safe=|steps:usize|steps<bounds.len() && (0..=steps).all(|i|bounds[i]<=tol[at+i]);
     let d=s.decide(at,start,lead);
     match d {
       Decision::Continue{guard}=>{assert!(safe(lead+1));assert_eq!(guard.bounds,bounds[..=lead+1]);},
       Decision::StartRecovery{guard,..}=>{assert!(safe(lead));assert!(!safe(lead+1));assert_eq!(guard.bounds,bounds[..=lead]);},
       Decision::FailClosed{..}=>assert!(!safe(lead)),
     }
     cases+=1;
   }}}
 }
 assert_eq!(cases,15_360);
}
