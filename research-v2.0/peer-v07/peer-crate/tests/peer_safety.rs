use wsg_rolling_safety::{Gain,Transition,SafetySchedule,Decision,SafetyError};
#[derive(Clone)]struct R(u64);impl R {fn n(&mut self,n:u128)->u128{self.0=self.0.wrapping_mul(6364136223846793005).wrapping_add(1);((self.0>>32)as u128)%n}}
fn tr(n:u128,d:u128,b:u128)->Transition{Transition::new(Gain::new(n,d).unwrap(),b)}
#[test]
fn paired_rational_envelope_matches_exhaustive_branch_oracle(){let mut rng=R(0x81ab923);let mut cases=0;let mut sc=[0,0,0];
 for _ in 0..500{let h=rng.n(4)as usize;let mut tf=vec![];let mut rf=vec![];for _ in 0..h{let fs:Vec<_>=(0..1+rng.n(3)).map(|_|(rng.n(5),1+rng.n(4),rng.n(3))).collect();tf.push(fs.iter().map(|&(n,d,b)|tr(n,d,b)).collect());rf.push(fs);}
 let tol:Vec<_>=(0..=h).map(|_|rng.n(24)).collect();let s=SafetySchedule::new(tol.clone(),tf).unwrap();
 for at in 0..=h{for e in 0..5{let mut reachable:Vec<u128>=(0..=e).collect();let mut caps=vec![e];for f in &rf[at..]{let mut next=vec![];for &prior in &reachable{for &(n,d,b) in f{let bound=(n*prior+d-1)/d+b;next.extend(0..=bound)}}next.sort_unstable();next.dedup();caps.push(*next.last().unwrap());reachable=next;}
 for lead in 0..=h+1{let dec=s.decide(at,e,lead);let available=h-at;let safe=|l:usize|caps[..=l].iter().zip(&tol[at..]).all(|(e,t)|e<=t);
 if lead>available||!safe(lead){assert!(matches!(dec,Decision::FailClosed{..}));sc[2]+=1;}else if lead==available||!safe(lead+1){match dec{Decision::StartRecovery{guard,..}=>assert_eq!(guard.bounds,caps[..=lead]),_=>panic!("expected start recovery")};sc[1]+=1;}else{match dec{Decision::Continue{guard}=>assert_eq!(guard.bounds,caps[..=lead+1]),_=>panic!("expected continue")};sc[0]+=1;}cases+=1;}
 }}
 }eprintln!("{cases} rational-family, variable-tolerance, suffix/lead cases: continue/start/fail={sc:?}");}
#[test]
fn edge_overflow_and_horizon_and_pair_correlations(){
 assert_eq!(Gain::new(1,0),Err(SafetyError::ZeroDenominator));
 assert!(SafetySchedule::new(vec![0,1],vec![vec![]]).is_err());
 let s=SafetySchedule::new(vec![99,99],vec![vec![tr(10,1,0),tr(0,1,10)]]).unwrap();assert_eq!(s.next_bound(0,1).unwrap(),10); // no independent maxima amplification
 let s=SafetySchedule::new(vec![u128::MAX;3],vec![vec![tr(1,1,0)],vec![tr(2,1,0)]]).unwrap();
 match s.decide(0,u128::MAX,1){Decision::StartRecovery{guard,reason:SafetyError::ArithmeticOverflow{at:1}}=>assert_eq!(guard.bounds,vec![u128::MAX;2]),v=>panic!("{v:?}")};
 assert!(matches!(s.decide(0,u128::MAX,2),Decision::FailClosed{reason:SafetyError::ArithmeticOverflow{at:1}}));
 assert!(matches!(s.decide(3,0,0),Decision::FailClosed{reason:SafetyError::InvalidEpoch{..}}));
 assert!(matches!(s.decide(2,0,0),Decision::StartRecovery{reason:SafetyError::HorizonInsufficient{..},..}));
 let s=SafetySchedule::new(vec![u128::MAX;2],vec![vec![tr(u128::MAX,u128::MAX,0)]]).unwrap();assert_eq!(s.next_bound(0,u128::MAX).unwrap(),u128::MAX);
}
