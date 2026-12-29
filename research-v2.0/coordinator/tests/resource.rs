use wsg_recovery_coordinator::{Coordinator,Limits,Refusal,Source};
use wsg_dynamic_observation::{Matrix,ObservationPlan,Rat,Strategy,Error};
use wsg_dynamic_observation::hybrid::{HybridError,HybridMode,HybridRetention,HybridRoute};
use std::sync::Arc;
fn q(n:i128)->Rat{Rat::new(n,1).unwrap()}
fn m(r:usize,c:usize,v:&[i128])->Matrix{Matrix::new(r,c,v.iter().map(|&n|q(n)).collect()).unwrap()}
fn obs(i:usize)->Matrix{if i==0{m(1,2,&[1,0])}else{m(1,2,&[0,1])}}
fn new(h:usize,x:[Rat;2],limits:Limits)->Coordinator{
    Coordinator::start(vec![m(2,2,&[1,0,0,2]);h],vec![m(2,1,&[1,1]);h],
        vec![m(0,2,&[]);h+1],&x,limits).unwrap()
}
fn cap(slots:u64,steps:u64,ops:u64)->Limits{Limits{max_logical_slots:slots,max_replay_steps:steps,max_replay_scalar_ops:ops}}
fn plan(g:&Coordinator,t:usize,c:Matrix,s:Strategy)->Arc<ObservationPlan>{
    let tl=g.timeline();tl.compile_at(t,vec![c;tl.horizon()-t+1],s).unwrap()
}
#[test]
fn budget_boundary_and_atomic_synchronous_recovery(){
    // Per step dense conservative op upper bound = 2*(2*2+2*1)+2=14;
    // projection check at rank1 is 4; initial logical slots 1+2=3.
    for (limits,expected) in [(cap(4,10,1000),Refusal::LogicalSlots),
        (cap(20,1,1000),Refusal::ReplaySteps),(cap(20,10,18),Refusal::ReplayWork)]{
        let mut r=new(4,[q(2),q(3)],limits);
        r.enter_reduced(plan(&r,0,obs(0),Strategy::Coordinate),HybridRetention::Replay).unwrap();
        r.advance(&[q(4)]).unwrap();
        let before=r.receipt().unwrap();
        assert_eq!((before.logical_slots,before.replay_steps,before.replay_scalar_ops),(4,1,18));
        assert_eq!(r.advance(&[q(1)]),Err(expected));
        assert_eq!(r.receipt().unwrap(),before);
        assert_eq!(r.observe(&obs(0)).unwrap(),vec![q(6)]);
        assert_eq!(r.enter_direct().unwrap().route,HybridRoute::ReplayRecovery);
        assert_eq!(r.observe(&m(2,2,&[1,0,0,1])).unwrap(),vec![q(6),q(10)]);
        let tail=r.receipt().unwrap();assert_eq!((tail.source,tail.logical_slots,tail.replay_steps),(Source::NativeDirect,2,0));
        r.advance(&[q(1)]).unwrap();assert_eq!(r.observe(&obs(1)).unwrap(),vec![q(21)]);
    }
}
#[test]
fn refuse_last_source_drop_and_no_rank_loss_on_advance(){
    let mut r=new(3,[q(1),q(3)],cap(50,50,1000));
    let p=plan(&r,0,obs(0),Strategy::Coordinate);
    assert_eq!(r.enter_reduced(p.clone(),HybridRetention::None),Err(Refusal::WouldLoseSource));
    assert_eq!(r.receipt().unwrap().mode,HybridMode::Direct);
    r.enter_reduced(p.clone(),HybridRetention::Replay).unwrap();
    let before=r.receipt().unwrap();
    assert_eq!(r.enter_reduced(p,HybridRetention::None),Err(Refusal::WouldLoseSource));
    assert_eq!(r.receipt().unwrap(),before);
    r.enter_direct().unwrap();
    let t=r.timeline();
    let decreasing=t.compile_at(0,vec![m(2,2,&[1,0,0,1]),obs(0),obs(0),obs(0)],Strategy::Coordinate).unwrap();
    r.enter_reduced(decreasing,HybridRetention::None).unwrap();
    assert_eq!(r.receipt().unwrap().source,Source::FullRank);
    let before=r.receipt().unwrap();
    assert_eq!(r.advance(&[q(1)]),Err(Refusal::WouldLoseSource));
    assert_eq!(r.receipt().unwrap(),before);
    // Install retention while full state is still recoverable, then progress.
    r.enter_reduced(plan(&r,0,obs(0),Strategy::Coordinate),HybridRetention::Replay).unwrap();
    r.advance(&[q(1)]).unwrap();assert_eq!(r.enter_direct().unwrap().replay_steps,1);
    assert_eq!(r.observe(&obs(1)).unwrap(),vec![q(7)]);
}
#[test]
fn numeric_recovery_failure_preserves_actual_source_and_state(){
    let mut r=new(3,[q(1),q(1i128<<110)],cap(50,50,1000));
    r.enter_reduced(plan(&r,0,obs(0),Strategy::Coordinate),HybridRetention::Replay).unwrap();
    r.advance(&[q(0)]).unwrap(); // unobserved x1 exceeds Rat's range
    let before=r.receipt().unwrap();
    assert!(matches!(before.source,Source::RetainedReplay{checkpoint_epoch:0}));
    let e=Err(Refusal::Hybrid(HybridError::Computation(Error::NumeratorLimit)));
    assert_eq!(r.enter_direct(),e);
    assert_eq!(r.receipt().unwrap(),before);
    assert_eq!(r.enter_reduced(plan(&r,1,obs(1),Strategy::Coordinate),HybridRetention::Replay),e);
    assert_eq!(r.receipt().unwrap(),before);
    assert_eq!(r.observe(&obs(0)).unwrap(),vec![q(1)]);
}
#[test]
fn rebind_vs_replay_projects_and_source_epoch(){
    let mut r=new(4,[q(2),q(3)],cap(50,50,1000));
    r.enter_reduced(plan(&r,0,obs(0),Strategy::Coordinate),HybridRetention::Replay).unwrap();
    r.advance(&[q(4)]).unwrap();
    let before=r.receipt().unwrap();
    assert_eq!(r.enter_reduced(plan(&r,1,obs(0),Strategy::RowSpace),HybridRetention::Replay).unwrap().route,HybridRoute::ExactRebind);
    assert_eq!(r.receipt().unwrap().source,before.source);
    assert_eq!(r.receipt().unwrap().replay_steps,1);
    assert_eq!(r.enter_reduced(plan(&r,1,obs(1),Strategy::Coordinate),HybridRetention::Replay).unwrap().route,HybridRoute::ReplayProject);
    let receipt=r.receipt().unwrap();assert_eq!((receipt.source,receipt.replay_steps,receipt.logical_slots),(Source::RetainedReplay{checkpoint_epoch:1},0,3));
    r.advance(&[q(1)]).unwrap();
    assert_eq!(r.enter_direct().unwrap().replay_steps,1);
    assert_eq!(r.observe(&m(2,2,&[1,0,0,1])).unwrap(),vec![q(7),q(21)]);
}
#[test]
fn invalid_input_epoch_foreign_contract_and_direct_reserve(){
    let mut r=new(1,[q(1),q(3)],cap(3,50,1000));
    let other=new(1,[q(1),q(3)],cap(3,50,1000));
    let before=r.receipt().unwrap();
    assert_eq!(r.enter_reduced(plan(&other,0,obs(0),Strategy::Coordinate),HybridRetention::Replay),Err(Refusal::Hybrid(HybridError::WrongTimeline)));
    assert_eq!(r.enter_reduced(plan(&r,1,obs(0),Strategy::Coordinate),HybridRetention::Replay),Err(Refusal::InvalidEpoch));
    assert_eq!(r.advance(&[]),Err(Refusal::InvalidInput));
    assert_eq!(r.receipt().unwrap(),before);
    // dimension expansion into a live full-state reserve of 5 slots.
    let mut r=Coordinator::start(vec![m(5,1,&[1,0,0,0,0])],vec![m(5,0,&[])],
        vec![m(0,1,&[]),m(0,5,&[])],&[q(2)],cap(4,2,100)).unwrap();
    let tl=r.timeline();let p=tl.compile_at(0,vec![m(1,1,&[1]),m(1,5,&[1,0,0,0,0])],Strategy::Coordinate).unwrap();
    r.enter_reduced(p,HybridRetention::Replay).unwrap();
    let before=r.receipt().unwrap();
    assert_eq!(r.advance(&[]),Err(Refusal::LogicalSlots));
    assert_eq!(r.receipt().unwrap(),before);
}
#[test]
fn zero_dim_and_empty_horizon(){
    let mut r=Coordinator::start(vec![],vec![],vec![m(0,0,&[])],&[],cap(0,0,0)).unwrap();
    let t=r.timeline();
    let p=t.compile_at(0,vec![m(2,0,&[])],Strategy::RowSpace).unwrap();
    r.enter_reduced(p,HybridRetention::Replay).unwrap();
    assert_eq!(r.receipt().unwrap().logical_slots,0);
    assert_eq!(r.observe(&m(2,0,&[])).unwrap(),vec![q(0),q(0)]);
    assert_eq!(r.enter_direct().unwrap().route,HybridRoute::FullRankRecovery);
    assert_eq!(r.advance(&[]),Err(Refusal::InvalidEpoch));
}
#[test]
fn variable_dimensions_independent_replay_and_bounds(){
    let mut checks=0;
    for seed in 0..60{
        let h=6;
        // Include empty dimensions and non-uniform input sizes. Values small.
        let ns:Vec<usize>=(0..=h).map(|t|(seed+t*7)%5).collect();
        let us:Vec<usize>=(0..h).map(|t|(seed+t*3)%3).collect();
        let av:Vec<Vec<i128>>=(0..h).map(|t|(0..ns[t]*ns[t+1]).map(|i|((seed+i*3+t)%3)as i128-1).collect()).collect();
        let bv:Vec<Vec<i128>>=(0..h).map(|t|(0..us[t]*ns[t+1]).map(|i|((seed+i*2+t)%3)as i128-1).collect()).collect();
        let a=(0..h).map(|t|m(ns[t+1],ns[t],&av[t])).collect();
        let b=(0..h).map(|t|m(ns[t+1],us[t],&bv[t])).collect();
        let c:Vec<Matrix>=(0..=h).map(|t|m(0,ns[t],&[])).collect();
        let mut x:Vec<i128>=(0..ns[0]).map(|i|i as i128+1).collect();
        let mut r=Coordinator::start(a,b,c.clone(),&x.iter().map(|&v|q(v)).collect::<Vec<_>>(),cap(1000,100,10000)).unwrap();
        let tl=r.timeline();
        let mut anchor=0;let mut work=0;let mut inputs=0;
        let p=tl.compile_at(0,c.clone(),Strategy::Coordinate).unwrap();
        r.enter_reduced(p,HybridRetention::Replay).unwrap();
        for t in 0..h{
            let input:Vec<i128>=(0..us[t]).map(|i|((seed+t+i)%5)as i128-2).collect();
            // Independent signed integer matrix-vector reference, no WSG plan.
            let xx=(0..ns[t+1]).map(|j|
                (0..ns[t]).map(|i|av[t][j*ns[t]+i]*x[i]).sum::<i128>()+
                (0..us[t]).map(|i|bv[t][j*us[t]+i]*input[i]).sum::<i128>()).collect::<Vec<_>>();
            x=xx;
            r.advance(&input.iter().map(|&v|q(v)).collect::<Vec<_>>()).unwrap();
            inputs+=us[t];work+=2*ns[t+1]*(ns[t]+us[t])+ns[t+1];
            let receipt=r.receipt().unwrap();
            assert_eq!(receipt.rank,0);
            assert_eq!((receipt.logical_slots,receipt.replay_steps,receipt.replay_scalar_ops),( (ns[anchor]+inputs) as u64, (t+1-anchor) as u64, work as u64));
            if t%2==1 {
                r.enter_direct().unwrap();
                let ident=(0..ns[t+1]*ns[t+1]).map(|i|i128::from(i/ns[t+1]==i%ns[t+1])).collect::<Vec<_>>();
                assert_eq!(r.observe(&m(ns[t+1],ns[t+1],&ident)).unwrap(),x.iter().map(|&v|q(v)).collect::<Vec<_>>());
                anchor=t+1;work=0;inputs=0;
                r.enter_reduced(tl.compile_at(t+1,c[t+1..].to_vec(),Strategy::Coordinate).unwrap(),HybridRetention::Replay).unwrap();
                checks+=1;
            }
        }
    }
    println!("{checks} independent variable-dimension exact recoveries");
}
