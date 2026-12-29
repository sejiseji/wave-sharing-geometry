use wsg_dynamic_observation::{Rat,Matrix,Model,Timeline,ObservationPlan,Session,Switch,DynamicError,Error};
use std::sync::Arc;
fn q(x:i128)->Rat { Rat::new(x,1).unwrap() }
fn m(rows:usize,cols:usize,x:&[i128])->Matrix{
    Matrix::new(rows,cols,x.iter().copied().map(q).collect()).unwrap()
}
fn fixture(h:usize)->Arc<Timeline>{
    let a=m(3,3,&[1,1,0,1,1,0,0,0,1]);
    let b=m(3,1,&[2,-1,3]);
    let c=m(0,3,&[]);
    Timeline::new(Model::new(vec![a;h],vec![b;h],vec![c;h+1]).unwrap())
}
fn plan(t:&Arc<Timeline>,row:&[i128])->Arc<ObservationPlan>{
    t.compile(vec![m(row.len()/3,3,row);t.horizon()+1]).unwrap()
}
fn step_i(x:[i128;3], u:i128)->[i128;3]{
    [x[0]+x[1]+2*u,x[0]+x[1]-u,x[2]+3*u]
}
fn expect(s:&Session,x:[i128;3],row:&[i128]){
    let y=row.chunks(3).map(|c|q(c[0]*x[0]+c[1]*x[1]+c[2]*x[2])).collect::<Vec<_>>();
    assert_eq!(s.observe().unwrap(),y)
}
#[test]
fn same_rowspace_noncoordinate_and_replay() {
    let t=fixture(4);
    let p=plan(&t,&[1,1,0]);let same=plan(&t,&[2,2,0,-1,-1,0]);
    let incompatible=plan(&t,&[0,0,1]);let all=plan(&t,&[1,0,0,0,1,0,0,0,1]);
    let mut x=[4,1,20];
    let (mut s,ck)=Session::start(p.clone(),&x.map(q),true).unwrap();
    expect(&s,x,&[1,1,0]);s.advance(&[q(2)]).unwrap();x=step_i(x,2);
    assert_eq!(s.try_switch(same.clone()).unwrap(),Switch::Reused{old_rank:1,new_rank:1,transform_nonzero:1});
    expect(&s,x,&[2,2,0,-1,-1,0]);
    assert_eq!(s.try_switch(incompatible.clone()),Err(DynamicError::NeedsRecovery));
    expect(&s,x,&[2,2,0,-1,-1,0]);
    let other=Session::start(p,&[q(4),q(1),q(91)],true).unwrap().1;
    assert_eq!(s.switch_with_checkpoint(incompatible.clone(),&other),Err(DynamicError::WrongEpoch));
    assert_eq!(s.switch_with_checkpoint(incompatible,&ck).unwrap(),Switch::Replayed{old_rank:1,new_rank:1,steps:1});
    expect(&s,x,&[0,0,1]);s.advance(&[q(-3)]).unwrap();x=step_i(x,-3);
    let ck2=s.refresh_checkpoint(&ck).unwrap();
    assert_eq!((ck2.time(),ck2.retained_state_slots()),(2,3));
    s.advance(&[q(2)]).unwrap();x=step_i(x,2);
    assert_eq!(s.switch_with_checkpoint(all,&ck2).unwrap(),Switch::Replayed{old_rank:1,new_rank:3,steps:1});
    expect(&s,x,&[1,0,0,0,1,0,0,0,1]);
    assert_eq!(s.retained_input_slots(),3);
}
#[test]
fn rank_zero_and_terminal_time() {
    let t=fixture(2);let full=plan(&t,&[1,0,0,0,1,0,0,0,1]);let none=plan(&t,&[]);
    let (mut s,ck)=Session::start(full.clone(),&[q(7),q(9),q(11)],true).unwrap();
    assert_eq!(s.try_switch(none).unwrap(),Switch::Reused{old_rank:3,new_rank:0,transform_nonzero:0});
    assert!(s.observe().unwrap().is_empty());
    assert_eq!(s.advance(&[q(1),q(2)]),Err(DynamicError::Computation(Error::Shape)));
    assert_eq!(s.time(),0);assert_eq!(s.retained_input_slots(),0);
    s.advance(&[q(1)]).unwrap();s.advance(&[q(2)]).unwrap();
    assert_eq!(s.advance(&[q(1)]),Err(DynamicError::InvalidTime));
    assert_eq!(s.time(),2);
    assert_eq!(s.try_switch(full.clone()),Err(DynamicError::NeedsRecovery));
    assert_eq!(s.switch_with_checkpoint(full,&ck).unwrap(),Switch::Replayed{old_rank:0,new_rank:3,steps:2});
    expect(&s,step_i(step_i([7,9,11],1),2),&[1,0,0,0,1,0,0,0,1]);
}
#[test]
fn future_observations_matter_at_same_current_sensor() {
    let t=fixture(2);let old=plan(&t,&[1,1,0]);
    let new=t.compile(vec![m(1,3,&[1,1,0]),m(1,3,&[1,1,0]),m(1,3,&[0,0,1])]).unwrap();
    assert_eq!(old.rank_at(0),Some(1));assert_eq!(new.rank_at(0),Some(2));
    let (mut s,ck)=Session::start(old,&[q(1),q(2),q(11)],true).unwrap();
    assert_eq!(s.observe().unwrap(),vec![q(3)]);
    assert_eq!(s.try_switch(new.clone()),Err(DynamicError::NeedsRecovery));
    assert_eq!(s.switch_with_checkpoint(new,&ck).unwrap(),Switch::Replayed{old_rank:1,new_rank:2,steps:0});
    s.advance(&[q(2)]).unwrap();s.advance(&[q(3)]).unwrap();
    assert_eq!(s.observe().unwrap(),vec![q(26)]);
}
#[test]
fn wrong_timeline_and_no_replay() {
    let t=fixture(2);let u=fixture(2);
    let old=plan(&t,&[1,1,0]);let new=plan(&t,&[0,0,1]);let foreign=plan(&u,&[1,1,0]);
    let (mut s,ck)=Session::start(old,&[q(1),q(2),q(10)],false).unwrap();
    assert_eq!(s.try_switch(foreign),Err(DynamicError::WrongTimeline));
    // Initial same-time trusted checkpoint recovery needs no input history.
    assert_eq!(s.switch_with_checkpoint(new,&ck).unwrap(),Switch::Replayed{old_rank:1,new_rank:1,steps:0});
    s.advance(&[q(5)]).unwrap();
    let incompatible=plan(&t,&[1,1,0]);
    assert_eq!(s.switch_with_checkpoint(incompatible,&ck),Err(DynamicError::NoReplayHistory));
    assert_eq!(s.observe().unwrap(),vec![q(25)]);assert_eq!(s.time(),1);
}
#[test]
fn exact_variable_dimension_and_fractional_inputs() {
    let a=vec![m(2,3,&[1,2,0,0,1,-1]),m(3,2,&[1,0,0,1,1,1])];
    let b=vec![m(2,1,&[1,-1]),m(3,1,&[0,2,0])];
    let c=vec![m(0,3,&[]),m(0,2,&[]),m(0,3,&[])];
    let t=Timeline::new(Model::new(a,b,c.clone()).unwrap());
    let old=t.compile(vec![m(1,3,&[0,0,0]),m(1,2,&[1,0]),m(1,3,&[1,0,0])]).unwrap();
    let new=t.compile(vec![m(0,3,&[]),m(1,2,&[0,1]),m(1,3,&[0,1,0])]).unwrap();
    let third=t.compile(vec![m(0,3,&[]),m(0,2,&[]),m(1,3,&[0,0,1])]).unwrap();
    let (mut s,ck)=Session::start(old,&[q(5),q(6),q(7)],true).unwrap();
    s.advance(&[Rat::new(1,2).unwrap()]).unwrap();
    assert_eq!(s.observe().unwrap(),vec![Rat::new(35,2).unwrap()]);
    assert_eq!(s.try_switch(new.clone()),Err(DynamicError::NeedsRecovery));
    s.switch_with_checkpoint(new,&ck).unwrap();
    assert_eq!(s.observe().unwrap(),vec![Rat::new(-3,2).unwrap()]);
    s.advance(&[Rat::new(3,2).unwrap()]).unwrap();
    assert_eq!(s.observe().unwrap(),vec![Rat::new(3,2).unwrap()]);
    assert_eq!(s.try_switch(third.clone()),Err(DynamicError::NeedsRecovery));
    s.switch_with_checkpoint(third,&ck).unwrap();
    assert_eq!(s.observe().unwrap(),vec![q(16)]);
}
#[test]
fn randomized_switches_against_integer_dense_reference() {
    // 256 trajectories x 5 switches: independent hand-coded exact integer
    // dynamical model (no calls to library's Matrix arithmetic for oracle).
    let t=fixture(5);
    let rows:Vec<Vec<i128>>=vec![vec![1,1,0],vec![2,2,0],vec![0,0,1],vec![1,1,2],vec![],vec![1,0,0,0,1,0,0,0,1]];
    let plans=rows.iter().map(|r|plan(&t,r)).collect::<Vec<_>>();
    let mut seed=123u64;
    let mut rnd=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);((seed>>32)%97)as i128};
    let mut reused=0;let mut replayed=0;
    for _ in 0..256 {
        let mut x=[rnd()-48,rnd()-48,rnd()-48];let init=(rnd() as usize)%rows.len();
        let (mut s,ck)=Session::start(plans[init].clone(),&x.map(q),true).unwrap();
        expect(&s,x,&rows[init]);
        for _ in 0..5 {
            let u=rnd()-48;x=step_i(x,u);s.advance(&[q(u)]).unwrap();
            let i=(rnd() as usize)%rows.len();
            match s.switch_with_checkpoint(plans[i].clone(),&ck).unwrap(){
                Switch::Reused{..}=>reused+=1,Switch::Replayed{..}=>replayed+=1,
            }
            expect(&s,x,&rows[i]);
        }
    }
    assert_eq!(reused+replayed,1280);assert!(reused>0&&replayed>0);
    println!("dynamic randomized: 1280 switch+observe comparisons; reuse={reused}, replay={replayed}");
}
#[test]
fn out_of_contract_overflow_is_transactional() {
    let t=Timeline::new(Model::new(vec![m(1,1,&[2])],vec![m(1,0,&[])],vec![m(1,1,&[1]);2]).unwrap());
    let p=t.compile(vec![m(1,1,&[1]);2]).unwrap();
    let (mut s,_)=Session::start(p,&[q(1i128<<110)],true).unwrap();
    assert_eq!(s.advance(&[]),Err(DynamicError::Computation(Error::NumeratorLimit)));
    assert_eq!(s.time(),0);assert_eq!(s.retained_input_slots(),0);
    assert_eq!(s.observe().unwrap(),vec![q(1i128<<110)]);
}
#[test]
fn invalid_shape_and_observation_bounds() {
    let t=fixture(1);
    assert!(matches!(t.compile(vec![]),Err(DynamicError::Computation(Error::Shape))));
    assert!(matches!(t.compile(vec![m(1,2,&[1,2]);2]),Err(DynamicError::Computation(Error::Shape))));
    let p=plan(&t,&[1,1,0]);
    assert_eq!(p.rank_at(2),None);
    assert!(matches!(Session::start(p,&[q(1)],true),Err(DynamicError::Computation(Error::Shape))));
}
