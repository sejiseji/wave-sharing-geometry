use std::sync::Arc;
use wsg_dynamic_observation::{Rat,Matrix,Model,Timeline,Strategy};
use wsg_dynamic_observation::runtime::{BoundMode,Retention,RuntimeError,SwitchRoute,Observation};
use wsg_dynamic_observation::bounded_rolling::{BoundedFamily,BoundedRolling,Replacement,RollingError};
fn q(n:i128)->Rat{Rat::new(n,1).unwrap()}
fn m(r:usize,c:usize,vals:&[i128])->Matrix{Matrix::new(r,c,vals.iter().copied().map(q).collect()).unwrap()}
fn timeline()->Arc<Timeline>{
    Timeline::new(Model::new(vec![m(2,2,&[1,0,0,2]);2],
        vec![m(2,2,&[1,-1,-1,1]);2],vec![m(0,2,&[]);3]).unwrap())
}
fn family(t:&Arc<Timeline>,at:usize,rows:Vec<Matrix>)->Arc<BoundedFamily>{
    BoundedFamily::compile(t,at,vec![rows;3-at],Strategy::RowSpace).unwrap()
}
fn x1()->Matrix{m(1,2,&[1,0])}
fn x2()->Matrix{m(1,2,&[0,1])}
fn full()->Matrix{m(2,2,&[1,0,0,1])}
fn twice_x2()->Matrix{m(1,2,&[0,2])}
fn exact()->Replacement{Replacement::Exact{max_work:u64::MAX}}
fn replay()->Replacement{Replacement::ReplayExact{max_work:u64::MAX}}
fn preserve()->Replacement{Replacement::Preserve{max_work:u64::MAX}}
fn approx(tol:i128)->Replacement{Replacement::ApproveApprox{tolerance:q(tol),max_work:u64::MAX}}
fn state(r:&BoundedRolling)->(usize,u64,usize,usize,Option<usize>,Rat,bool){
    (r.time(),r.generation(),r.rank(),r.candidate_count(),r.revealed(),r.tolerance(),r.has_replay_source())
}
// Independent scalar evolution (does not use Matrix::dense_mv, quotient, or replay).
fn next(x:[i128;2],u:[i128;2])->[i128;2]{[x[0]+u[0]-u[1],2*x[1]-u[0]+u[1]]}
fn assert_oracle(o:&Observation,expect:&[i128]){
    assert_eq!(o.values.len(),expect.len());assert_eq!(o.abs_error.len(),expect.len());
    for ((v,e),&x) in o.values.iter().zip(&o.abs_error).zip(expect){
        let (vn,vd)=v.parts();let (en,ed)=e.parts();
        assert!(en>=0);
        assert!((vn-x*vd).abs()*ed<=en*vd, "{v:?} +/- {e:?} excludes {x}");
    }
}
#[test]
fn exact_approximate_inherit_and_direct_recover(){
    let t=timeline();let f=family(&t,0,vec![x1(),m(2,2,&[2,0,-1,0])]);
    let mut r=BoundedRolling::start(f,&[q(2),q(3)],Retention::Replay,BoundMode::Lazy).unwrap();
    let mut x=[2,3];
    let first=r.reveal(r.time(),1).unwrap(); assert_oracle(&first,&[4,-2]);
    assert_eq!(first.abs_error,[Rat::ZERO;2]);
    assert_eq!(r.reveal(r.time(),1).unwrap(),first);
    assert_eq!(r.reveal(r.time(),0),Err(RollingError::AlreadyRevealed));
    let before=state(&r);
    assert_eq!(r.advance(&[q(1)]),Err(RollingError::Runtime(RuntimeError::Computation(wsg_dynamic_observation::Error::Shape))));
    assert_eq!(state(&r),before);
    assert_eq!(r.replace_family(family(&t,0,vec![x2()]),approx(100)),Err(RollingError::AlreadyRevealed));
    let input=[4,4];r.advance(&input.map(q)).unwrap();x=next(x,input);
    let target=family(&t,1,vec![x2(),twice_x2()]);
    let before=state(&r);
    // First candidate alone would fit 12, but union includes double-x2, requiring 24.
    assert_eq!(r.replace_family(target.clone(),approx(12)),Err(RollingError::Runtime(RuntimeError::UncertifiedTolerance)));
    assert_eq!(state(&r),before);
    let rep=r.replace_family(target,approx(24)).unwrap();
    assert_eq!(rep.route,SwitchRoute::ApproxRebind);assert!(!rep.exact_state);
    assert_eq!(rep.max_observation_error,q(24));
    let rep=r.replace_family(family(&t,1,vec![twice_x2(),x2()]),preserve()).unwrap();
    assert_eq!(rep.route,SwitchRoute::BoundedRebind);assert!(!rep.exact_state);
    assert_eq!(r.tolerance(),q(24));
    let o=r.reveal(r.time(),1).unwrap();assert_oracle(&o,&[x[1]]);assert_eq!(o.abs_error,[q(6)]);
    let input=[3,1];r.advance(&input.map(q)).unwrap();x=next(x,input);
    let rep=r.replace_family(family(&t,2,vec![full(),x2()]),replay()).unwrap();
    assert_eq!(rep.route,SwitchRoute::DirectReplay);assert!(rep.exact_state);
    assert_eq!(r.tolerance(),Rat::ZERO);
    let o=r.reveal(r.time(),0).unwrap();assert_oracle(&o,&x);assert_eq!(o.abs_error,[Rat::ZERO;2]);
    let before=state(&r);assert!(r.advance(&[q(0),q(0)]).is_err());assert_eq!(state(&r),before);
}

#[test]
fn lost_source_retains_uncertainty_without_inventing_recovery(){
    let t=timeline();
    let mut r=BoundedRolling::start(family(&t,0,vec![x1()]),&[q(2),q(3)],Retention::CheckpointOnly,BoundMode::Lazy).unwrap();
    assert_eq!(r.replace_family(family(&t,0,vec![x2()]),approx(12)).unwrap().route,SwitchRoute::ApproxRebind);
    assert_oracle(&r.reveal(r.time(),0).unwrap(),&[3]);r.advance(&[q(4),q(4)]).unwrap();
    assert!(!r.has_replay_source());
    let before=state(&r);
    assert_eq!(r.replace_family(family(&t,1,vec![full()]),replay()),Err(RollingError::Runtime(RuntimeError::NoReplaySource)));
    assert_eq!(state(&r),before);
    assert!(r.replace_family(family(&t,1,vec![x2()]),exact()).is_err());
    assert_eq!(state(&r),before);
    assert!(r.replace_family(family(&t,1,vec![x1()]),approx(100)).is_err());
    assert_eq!(state(&r),before);
    assert_eq!(r.replace_family(family(&t,1,vec![x2()]),preserve()).unwrap().route,SwitchRoute::BoundedRebind);
    let o=r.reveal(r.time(),0).unwrap();assert_oracle(&o,&[6]);assert_eq!(o.abs_error,[q(6)]);
}

#[test]
fn invalid_family_epoch_timeline_shape_and_reveal_guards(){
    let t=timeline();let wrong=timeline();
    assert!(matches!(BoundedFamily::compile(&t,3,vec![],Strategy::RowSpace),Err(RollingError::InvalidEpoch)));
    assert!(BoundedFamily::compile(&t,0,vec![vec![x1()]],Strategy::RowSpace).is_err());
    assert!(matches!(BoundedFamily::compile(&t,2,vec![vec![]],Strategy::RowSpace),Err(RollingError::EmptyFamily)));
    assert!(matches!(BoundedFamily::compile(&t,2,vec![vec![x1();65]],Strategy::RowSpace),Err(RollingError::CandidateLimit)));
    assert!(BoundedFamily::compile(&t,2,vec![vec![full();33]],Strategy::RowSpace).is_err());
    assert!(BoundedFamily::compile(&t,2,vec![vec![m(0,3,&[])]],Strategy::RowSpace).is_err());
    assert!(matches!(BoundedRolling::start(family(&t,1,vec![x1()]),&[q(1),q(2)],Retention::Replay,BoundMode::Eager),Err(RollingError::InvalidEpoch)));
    let mut r=BoundedRolling::start(family(&t,0,vec![m(0,2,&[]),x1()]),&[q(1),q(2)],Retention::None,BoundMode::Disabled).unwrap();
    let before=state(&r);
    assert_eq!(r.reveal(r.time(),2),Err(RollingError::InvalidCandidate));
    assert_eq!(r.advance(&[q(0),q(0)]),Err(RollingError::RevealRequired));
    assert_eq!(r.replace_family(family(&wrong,0,vec![x1()]),preserve()),Err(RollingError::WrongTimeline));
    assert_eq!(r.replace_family(family(&t,1,vec![x1()]),preserve()),Err(RollingError::InvalidEpoch));
    assert!(r.replace_family(family(&t,0,vec![x1()]),Replacement::Preserve{max_work:0}).is_err());
    assert_eq!(r.replace_family(family(&t,0,vec![x2()]),approx(-1)),Err(RollingError::Runtime(RuntimeError::InvalidTolerance)));
    assert_eq!(state(&r),before);
    let empty=r.reveal(r.time(),0).unwrap();assert!(empty.values.is_empty());assert!(empty.abs_error.is_empty());
    assert_eq!(r.reveal(r.time(),1),Err(RollingError::AlreadyRevealed));
    r.advance(&[q(1),q(2)]).unwrap();assert_eq!(r.revealed(),None);
    assert_eq!(r.reveal(0,0),Err(RollingError::InvalidEpoch));
    assert_eq!(r.reveal(2,0),Err(RollingError::InvalidEpoch));
    assert_eq!(r.replace_family(family(&t,0,vec![x1()]),preserve()),Err(RollingError::InvalidEpoch));
}

#[test]
fn many_signed_sessions_compare_against_direct_scalar_oracle(){
    let t=timeline();let mut checked=0;
    for i in -16i128..16 {
        let x0=[i,i+3];
        for mode in [BoundMode::Eager,BoundMode::Lazy] {
            let mut r=BoundedRolling::start(family(&t,0,vec![x1()]),&x0.map(q),Retention::Replay,mode).unwrap();
            assert_oracle(&r.reveal(r.time(),0).unwrap(),&[x0[0]]);checked+=1;
            let u=[i%5,2];let x=next(x0,u);r.advance(&u.map(q)).unwrap();
            let rep=r.replace_family(family(&t,1,vec![x2(),m(2,2,&[-1,0,0,-2])]),approx(1000)).unwrap();
            assert_eq!(rep.route,SwitchRoute::ApproxRebind);
            let new=family(&t,1,vec![m(2,2,&[-1,0,0,-2]),x2()]);
            r.replace_family(new,preserve()).unwrap();
            if i%2==0{assert_oracle(&r.reveal(r.time(),0).unwrap(),&[-x[0],-2*x[1]]);checked+=2}
            else{assert_oracle(&r.reveal(r.time(),1).unwrap(),&[x[1]]);checked+=1}
            let u=[-i%3,1];let x=next(x,u);r.advance(&u.map(q)).unwrap();
            let rep=r.replace_family(family(&t,2,vec![full()]),replay()).unwrap();
            assert!(rep.exact_state);let o=r.reveal(r.time(),0).unwrap();assert_oracle(&o,&x);
            assert_eq!(o.abs_error,[Rat::ZERO;2]);checked+=2;
        }
    }
    assert_eq!(checked,288);
}

#[test]
fn full_family_entry_cap_includes_shared_dynamics(){
    let dim=64;
    let z=Matrix::zeros(dim,dim).unwrap();
    let empty=Matrix::zeros(0,dim).unwrap();
    let t=Timeline::new(Model::new(vec![z.clone();16],vec![z.clone();16],vec![empty;17]).unwrap());
    // A/B 131,072 + union 69,632 = 200,704 > existing model limit 200,000.
    assert!(matches!(BoundedFamily::compile(&t,0,vec![vec![z];17],Strategy::RowSpace),
        Err(RollingError::Compilation(wsg_dynamic_observation::DynamicError::Computation(wsg_dynamic_observation::Error::SizeLimit)))));
}
