use wsg_exact_bounded_bridge::{Bridge,Mode,Refusal};
use wsg_dynamic_observation::{Matrix,Rat,Strategy,Error};
use wsg_dynamic_observation::runtime::{BoundMode,Policy,SwitchOptions,SwitchRoute,RuntimeError};
use wsg_dynamic_observation::hybrid::HybridError;
fn q(n:i128)->Rat{Rat::new(n,1).unwrap()}
fn m(r:usize,c:usize,v:&[i128])->Matrix{Matrix::new(r,c,v.iter().map(|&n|q(n)).collect()).unwrap()}
fn x1()->Matrix{m(1,2,&[1,0])}
fn x2()->Matrix{m(1,2,&[0,1])}
fn id()->Matrix{m(2,2,&[1,0,0,1])}
fn start(h:usize,x:[Rat;2],cap:u64)->Bridge{
    Bridge::start(vec![m(2,2,&[1,0,0,2]);h],vec![m(2,1,&[1,1]);h],vec![m(0,2,&[]);h+1],&x,cap).unwrap()
}
fn opts(policy:Policy,t:i128)->SwitchOptions{SwitchOptions{policy,tolerance:q(t),max_work:u64::MAX}}
#[test]
fn genuine_interconversion_nonzero_inherited_error_at_t_positive(){
    for mode in [BoundMode::Eager,BoundMode::Lazy]{
        let mut b=start(4,[q(2),q(3)],100);
        let initial=b.compile(0,vec![x1();5],Strategy::Coordinate).unwrap();
        b.advance(&[q(1)]).unwrap(); // native [3,7] at t=1
        let r=b.enter_bounded(&initial,mode).unwrap();
        assert_eq!((r.epoch,r.generation,r.history_steps,r.total_source_slots),(1,1,1,6));
        let target=b.compile(1,vec![x2();4],Strategy::Coordinate).unwrap();
        let rep=b.replace_bounded(&target,opts(Policy::ApproxOnly,56)).unwrap();
        assert_eq!(rep.route,SwitchRoute::ApproxRebind);
        assert!(!rep.exact_state);
        b.advance(&[q(-2)]).unwrap(); // actual [1,12], observed bounded -2 ±14
        let before=b.observe(&x2()).unwrap();
        assert_eq!((before.values.clone(),before.abs_error.clone()),(vec![q(-2)],vec![q(14)]));
        let rep=b.replace_bounded(&target,opts(Policy::RebindOnly,56)).unwrap();
        assert_eq!(rep.route,SwitchRoute::BoundedRebind);assert!(!rep.exact_state);
        assert_eq!(b.observe(&x2()).unwrap(),before);
        let r=b.enter_direct().unwrap();
        assert_eq!((r.epoch,r.generation,r.history_steps,r.total_source_slots),(2,4,2,4));
        assert_eq!(b.observe(&id()).unwrap().values,vec![q(1),q(12)]);
        assert_eq!(b.observe(&x2()).unwrap().abs_error,vec![Rat::ZERO]);
        // Repeat conversion after native recovery: no epoch/history/generation reset.
        b.advance(&[q(3)]).unwrap(); // native [4,27]
        let r=b.enter_bounded(&initial,mode).unwrap();assert_eq!(r.generation,5);
        assert_eq!(b.observe(&x1()).unwrap().values,vec![q(4)]);
        let r=b.enter_direct().unwrap();
        assert_eq!((r.epoch,r.generation,r.history_steps),(3,6,3));
        assert_eq!(b.observe(&id()).unwrap().values,vec![q(4),q(27)]);
    }
}
#[test]
fn cap_and_bad_input_do_not_commit_history(){
    let mut b=start(3,[q(2),q(3)],6);
    let initial=b.compile(0,vec![x1();4],Strategy::RowSpace).unwrap();
    b.advance(&[q(1)]).unwrap();
    b.enter_bounded(&initial,BoundMode::Lazy).unwrap();
    let before=b.receipt().unwrap();
    assert_eq!(before.total_source_slots,6);
    assert_eq!(b.advance(&[]),Err(Refusal::InvalidInput));
    assert_eq!(b.advance(&[q(100)]),Err(Refusal::SourceCap));
    assert_eq!(b.receipt().unwrap(),before);
    b.enter_direct().unwrap();
    assert_eq!(b.observe(&id()).unwrap().values,vec![q(3),q(7)]);
    b.advance(&[q(-1)]).unwrap();
    let before=b.receipt().unwrap();
    assert_eq!(b.enter_bounded(&initial,BoundMode::Lazy),Err(Refusal::SourceCap));
    assert_eq!(b.receipt().unwrap(),before);
    assert_eq!(b.observe(&id()).unwrap().values,vec![q(2),q(13)]);
}
#[test]
fn actual_replay_failure_preserves_bounded_state_and_log(){
    let mut b=start(2,[q(1),q(1i128<<110)],100);
    let initial=b.compile(0,vec![x1();3],Strategy::Coordinate).unwrap();
    b.enter_bounded(&initial,BoundMode::Disabled).unwrap();
    b.advance(&[q(0)]).unwrap(); // hidden coordinate not representable
    let prior=b.receipt().unwrap();let prior_obs=b.observe(&x1()).unwrap();
    assert_eq!(b.enter_direct(),Err(Refusal::Hybrid(HybridError::Computation(Error::NumeratorLimit))));
    assert_eq!(b.receipt().unwrap(),prior);assert_eq!(b.observe(&x1()).unwrap(),prior_obs);
    assert_eq!(prior.history_steps,1);
}
#[test]
fn native_and_bounded_projection_failures_leave_source(){
    let mut b=start(2,[q(1i128<<110),q(1)],100);
    let bad=b.compile(0,vec![m(1,2,&[2,0]);3],Strategy::Coordinate).unwrap();
    let prior=b.receipt().unwrap();
    assert_eq!(b.enter_bounded(&bad,BoundMode::Lazy),Err(Refusal::Bounded(RuntimeError::Computation(Error::NumeratorLimit))));
    assert_eq!(b.receipt().unwrap(),prior);
    assert_eq!(b.advance(&[q(1)]),Err(Refusal::Hybrid(HybridError::Computation(Error::NumeratorLimit))));
    assert_eq!(b.receipt().unwrap(),prior);
    let p=b.compile(0,vec![x1(),m(1,2,&[2,0]),x1()],Strategy::Coordinate).unwrap();
    b.enter_bounded(&p,BoundMode::Disabled).unwrap();
    let prior=b.receipt().unwrap();
    assert_eq!(b.advance(&[q(0)]),Err(Refusal::Bounded(RuntimeError::Computation(Error::NumeratorLimit))));
    assert_eq!(b.receipt().unwrap(),prior);
    b.enter_direct().unwrap();assert_eq!(b.observe(&x1()).unwrap().values,vec![q(1i128<<110)]);
}
#[test]
fn refuse_foreign_early_and_bad_tolerance(){
    let mut b=start(2,[q(2),q(3)],100);
    let other=start(2,[q(2),q(3)],100);
    let foreign=other.compile(0,vec![x1();3],Strategy::Coordinate).unwrap();
    let suffix=b.compile(1,vec![x1();2],Strategy::Coordinate).unwrap();
    let prior=b.receipt().unwrap();
    assert_eq!(b.enter_bounded(&foreign,BoundMode::Eager),Err(Refusal::WrongTimeline));
    assert_eq!(b.enter_bounded(&suffix,BoundMode::Eager),Err(Refusal::InvalidTime));
    assert_eq!(b.receipt().unwrap(),prior);
    let a=b.compile(0,vec![x1();3],Strategy::Coordinate).unwrap();
    let c=b.compile(0,vec![x2();3],Strategy::Coordinate).unwrap();
    b.enter_bounded(&a,BoundMode::Lazy).unwrap();let prior=b.receipt().unwrap();
    assert_eq!(b.observe(&x2()),Err(Refusal::ContractMismatch));
    assert_eq!(b.replace_bounded(&c,opts(Policy::ApproxOnly,11)),Err(Refusal::Bounded(RuntimeError::UncertifiedTolerance)));
    assert_eq!(b.replace_bounded(&foreign,SwitchOptions::default()),Err(Refusal::WrongTimeline));
    assert_eq!(b.receipt().unwrap(),prior);
}
#[test]
fn independent_integer_oracle_across_repeated_switches(){
    let mut n=0;
    for seed in 0..80{
        let mut x=[seed as i128%7-3,seed as i128%5-2];
        let mut b=start(6,[q(x[0]),q(x[1])],100);
        let ini=b.compile(0,vec![x1();7],Strategy::Coordinate).unwrap();
        for t in 0..6{
            if t%2==0 {
                b.enter_bounded(&ini,BoundMode::Lazy).unwrap();
                let c=b.compile(t,vec![x2();7-t],Strategy::Coordinate).unwrap();
                b.replace_bounded(&c,opts(Policy::ApproxOnly,10_000)).unwrap();
            }
            let input=(seed+t)%7;let input=input as i128-3;
            x=[x[0]+input,2*x[1]+input];
            b.advance(&[q(input)]).unwrap();
            if t%2==0{
                let o=b.observe(&x2()).unwrap();
                assert!((o.values[0].parts().0-x[1]).abs()<=o.abs_error[0].parts().0);
                b.enter_direct().unwrap();
            }
            assert_eq!(b.mode(),Mode::Direct);
            assert_eq!(b.observe(&id()).unwrap().values,vec![q(x[0]),q(x[1])]);
            n+=1;
        }
    }
    println!("{n} independent integer oracle epochs with repeated actual branch switches");
}
