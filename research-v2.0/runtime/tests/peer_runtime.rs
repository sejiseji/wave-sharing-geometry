use std::sync::Arc;
use wsg_dynamic_observation::{Rat,Matrix,Model,Timeline,ObservationPlan};
use wsg_dynamic_observation::runtime::{Runtime,Policy,Retention,SwitchOptions,SwitchRoute};

fn q(v:i128)->Rat{Rat::new(v,1).unwrap()}
fn qs(v:&[i128])->Vec<Rat>{v.iter().map(|&v|q(v)).collect()}
fn m(rows:usize,cols:usize,v:&[i128])->Matrix{Matrix::new(rows,cols,qs(v)).unwrap()}
fn opts(policy:Policy,tol:i128)->SwitchOptions{SwitchOptions{tolerance:q(tol),policy,max_work:u64::MAX}}
fn assert_observed(runtime:&Runtime,truth:&[i128],must_exact:bool){
    let obs=runtime.observe().unwrap();assert_eq!(obs.values.len(),truth.len());assert_eq!(obs.abs_error.len(),truth.len());
    for ((&v,&cap),&t) in obs.values.iter().zip(&obs.abs_error).zip(truth){
        assert!(cap.parts().0>=0);
        let (vn,vd)=v.parts();let (en,ed)=cap.parts();
        // All oracle fixtures are tiny signed integer data and exact rational runtime caps.
        assert!((vn-t*vd).abs()*ed<=en*vd,"actual {t}, estimate {v:?}, cap {cap:?}");
        if must_exact{assert_eq!(cap,q(0));assert_eq!(v,q(t))}
    }
}
fn snapshot(r:&Runtime)->(usize,usize,u64,usize,usize,Rat,Vec<Rat>,Vec<Rat>){
    let o=r.observe().unwrap();
    (r.time(),r.rank(),r.generation(),r.retained_input_slots(),r.retained_checkpoint_slots(),r.tolerance(),o.values,o.abs_error)
}
fn fixture(h:usize,a:&[i128],b:&[i128])->Arc<Timeline>{
    let a=m(2,2,a);let b=m(2,1,b);let z=m(0,2,&[]);
    Timeline::new(Model::new(vec![a;h],vec![b;h],vec![z;h+1]).unwrap())
}
fn plan(t:&Arc<Timeline>,row:&[i128])->Arc<ObservationPlan>{
    t.compile(vec![m(row.len()/2,2,row);t.horizon()+1]).unwrap()
}
#[test]
fn inherited_approximation_is_never_laundered_by_exact_factor(){
    let t=fixture(3,&[1,0,0,1],&[1,2]);
    let old=plan(&t,&[1,0]);let hidden=plan(&t,&[0,1]);let scaled=plan(&t,&[0,2]);
    let (x0,y0)=(2,7);
    // With a replayable exact checkpoint the approximation is a chosen route, not forced by lack of information.
    let mut r=Runtime::start(old.clone(),&[q(x0),q(y0)],Retention::Replay).unwrap();
    let a=r.switch(hidden.clone(),opts(Policy::ApproxOnly,1000)).unwrap();
    assert_eq!(a.route,SwitchRoute::ApproxRebind);
    assert!(!a.exact_state);
    assert_observed(&r,&[y0],false);
    let cap=r.observe().unwrap().abs_error[0];assert!(cap.parts().0>0);
    let before=snapshot(&r);
    // Rebinding the old approximate hidden coordinate cannot magically remove its error.
    assert!(r.switch(scaled.clone(),opts(Policy::RebindOnly,0)).is_err());
    assert_eq!(snapshot(&r),before);
    let b=r.switch(scaled.clone(),opts(Policy::RebindOnly,1000)).unwrap();
    assert_eq!(b.route,SwitchRoute::BoundedRebind);assert!(!b.exact_state);
    assert_observed(&r,&[2*y0],false);assert!(r.observe().unwrap().abs_error[0].parts().0>0);
    // True inputs advance both model and estimate; cap must continue to hold.
    r.advance(&[q(3)]).unwrap();assert_observed(&r,&[2*(y0+6)],false);
    let c=r.switch(hidden,opts(Policy::DirectReplayOnly,0)).unwrap();
    assert_eq!(c.route,SwitchRoute::DirectReplay);assert!(c.exact_state);
    assert_observed(&r,&[y0+6],true);
}
#[test]
fn unavailable_checkpoints_cannot_be_invented_and_errors_are_atomic(){
    let t=fixture(2,&[1,0,0,1],&[1,2]);
    let old=plan(&t,&[1,0]);let new=plan(&t,&[0,1]);
    let foreign=plan(&fixture(2,&[1,0,0,1],&[1,2]),&[1,0]);
    for retention in [Retention::None,Retention::CheckpointOnly]{
        let mut r=Runtime::start(old.clone(),&[q(2),q(7)],retention).unwrap();
        r.advance(&[q(3)]).unwrap();
        let gate=snapshot(&r);
        for policy in [Policy::RebindOnly,Policy::DirectReplayOnly,Policy::PartialReplayOnly,Policy::AutoExact]{
            assert!(r.switch(new.clone(),opts(policy,0)).is_err(),"{retention:?}, {policy:?}");
            assert_eq!(snapshot(&r),gate);
        }
        assert!(r.switch(foreign.clone(),opts(Policy::AutoBounded,10000)).is_err());
        assert_eq!(snapshot(&r),gate);
        assert!(r.advance(&[]).is_err());assert_eq!(snapshot(&r),gate);
        r.advance(&[q(1)]).unwrap();let terminal=snapshot(&r);
        assert!(r.advance(&[q(1)]).is_err());assert_eq!(snapshot(&r),terminal);
        assert_observed(&r,&[6],true);
    }
}
#[test]
fn future_tolerance_is_not_current_observation_tolerance(){
    // Current selected obs is zero but at the next time hidden coordinate grows by 100.
    let t=fixture(1,&[1,0,0,100],&[0,0]);let old=plan(&t,&[1,0]);
    let revised=t.compile(vec![m(0,2,&[]),m(1,2,&[0,1])]).unwrap();
    let mut r=Runtime::start(old,&[q(1),q(7)],Retention::None).unwrap();
    let before=snapshot(&r);
    assert!(r.switch(revised.clone(),opts(Policy::ApproxOnly,10)).is_err());
    assert_eq!(snapshot(&r),before);
    let accepted=r.switch(revised,opts(Policy::ApproxOnly,100000)).unwrap();
    assert!(!accepted.exact_state);
    assert!(r.observe().unwrap().values.is_empty());
    r.advance(&[q(0)]).unwrap();
    assert_observed(&r,&[700],false);
    assert!(r.observe().unwrap().abs_error[0].parts().0>0);
}
#[test]
fn malformed_input_cross_model_and_overflow_are_atomic(){
    let t=fixture(1,&[2,0,0,1],&[0,0]);let old=plan(&t,&[1,0]);
    let mut r=Runtime::start(old.clone(),&[q(1i128<<110),q(1)],Retention::Replay).unwrap();
    let before=snapshot(&r);assert!(r.advance(&[q(0)]).is_err());assert_eq!(snapshot(&r),before);
    let mut limited=opts(Policy::RebindOnly,0);limited.max_work=0;
    assert!(r.switch(old,limited).is_err());assert_eq!(snapshot(&r),before);
}
#[derive(Clone,Debug)]
struct M{rows:usize,cols:usize,a:Vec<Vec<i128>>}
impl M{
 fn rand(rows:usize,cols:usize,r:&mut Rng)->Self{Self{rows,cols,a:(0..rows).map(|_|(0..cols).map(|_|r.signed()).collect()).collect()}}
 fn matrix(&self)->Matrix{Matrix::new(self.rows,self.cols,self.a.iter().flatten().map(|&v|q(v)).collect()).unwrap()}
 fn mv(&self,v:&[i128])->Vec<i128>{assert_eq!(v.len(),self.cols);self.a.iter().map(|r|r.iter().zip(v).map(|(a,b)|a*b).sum()).collect()}
 fn rmul(&self,v:&[i128])->Vec<i128>{assert_eq!(v.len(),self.rows);(0..self.cols).map(|j|v.iter().zip(&self.a).map(|(x,row)|x*row[j]).sum()).collect()}
}
struct Rng(u64);
impl Rng{
 fn next(&mut self,n:usize)->usize{self.0=self.0.wrapping_mul(6364136223846793005).wrapping_add(1);((self.0>>32)as usize)%n}
 fn signed(&mut self)->i128{self.next(5)as i128-2}
}
fn gcd(mut a:i128,mut b:i128)->i128{a=a.abs();b=b.abs();while b!=0{(a,b)=(b,a%b)}a}
fn rank(mut a:Vec<Vec<i128>>,n:usize)->usize{
 let mut k=0;
 for j in 0..n{
  let Some(i)=(k..a.len()).find(|&i|a[i][j]!=0)else{continue};
  a.swap(i,k);let p=a[k][j];
  for i in k+1..a.len(){
   let c=a[i][j];if c==0{continue}
   for z in j..n{a[i][z]=p*a[i][z]-c*a[k][z]}
   let d=a[i].iter().copied().fold(0,gcd);
   if d>1{for x in &mut a[i]{*x/=d}}
  }
  k+=1;
 }
 k
}
fn stacked(a:&[M],c:&[M],s:usize)->Vec<Vec<i128>>{
 let mut out=Vec::new();for t in s..c.len(){for rr in &c[t].a{let mut r=rr.clone();for k in (s..t).rev(){r=a[k].rmul(&r)}out.push(r)}}out
}
#[test]
fn independent_timevarying_oracle_random_exact_routes(){
 let mut r=Rng(0x55524745); let mut yes=0;let mut no=0;let mut zero=0;let mut routes=[0usize;3];
 for _ in 0..100{
  let h=4;
  let ns:Vec<usize>=(0..=h).map(|_|r.next(5)).collect();
  let ms:Vec<usize>=(0..h).map(|_|r.next(3)).collect();
  let a:Vec<M>=(0..h).map(|t|M::rand(ns[t+1],ns[t],&mut r)).collect();
  let b:Vec<M>=(0..h).map(|t|M::rand(ns[t+1],ms[t],&mut r)).collect();
  let cs:Vec<Vec<M>>=(0..4).map(|_|(0..=h).map(|t|{let p=r.next(4);M::rand(p,ns[t],&mut r)}).collect()).collect();
  let timeline=Timeline::new(Model::new(a.iter().map(M::matrix).collect(),b.iter().map(M::matrix).collect(),cs[0].iter().map(M::matrix).collect()).unwrap());
  let plans:Vec<_>=cs.iter().map(|c|timeline.compile(c.iter().map(M::matrix).collect()).unwrap()).collect();
  let mut x:Vec<i128>=(0..ns[0]).map(|_|r.signed()).collect();
  let mut old=0;
  let mut s=Runtime::start(plans[old].clone(),&qs(&x),Retention::Replay).unwrap();
  for t in 0..=h{
   let target=r.next(4);
   let old_rows=stacked(&a,&cs[old],t);let target_rows=stacked(&a,&cs[target],t);
   let old_rank=rank(old_rows.clone(),ns[t]);let new_rank=rank(target_rows.clone(),ns[t]);
   assert_eq!(s.rank(),old_rank);assert_eq!(plans[target].rank_at(t),Some(new_rank));if new_rank==0{zero+=1}
   let expected=rank(old_rows.into_iter().chain(target_rows).collect(),ns[t])==old_rank;
   let before=snapshot(&s);
   let outcome=s.switch(plans[target].clone(),opts(Policy::RebindOnly,0));
   if expected{
    assert!(matches!(outcome,Ok(x) if x.exact_state && x.route==SwitchRoute::ExactRebind));
    yes+=1;routes[0]+=1;
   }else{
    assert!(outcome.is_err());assert_eq!(snapshot(&s),before);
    let recovered=s.switch(plans[target].clone(),opts(Policy::AutoExact,0)).unwrap();
    assert!(recovered.exact_state);
    match recovered.route {SwitchRoute::PartialReplay=>routes[1]+=1,SwitchRoute::DirectReplay=>routes[2]+=1,_=>panic!("impossible exact route {:?}",recovered.route)}
    no+=1;
   }
   assert_observed(&s,&cs[target][t].mv(&x),true);old=target;
   if t<h{
    let u:Vec<i128>=(0..ms[t]).map(|_|r.signed()).collect();
    s.advance(&qs(&u)).unwrap();
    x=a[t].mv(&x).into_iter().zip(b[t].mv(&u)).map(|(a,b)|a+b).collect();
   }
  }
 }
 assert_eq!(yes+no,500);assert!(yes>0&&no>0&&zero>0);
 println!("runtime independent random exact: 500 switches, reuse={yes}, replay={no}, new rank zero={zero}, routes={routes:?}");
}
#[test]
fn forced_partial_replay_and_checkpoint_refresh_match_full_state(){
    let t=fixture(3,&[1,0,0,1],&[1,2]);let old=plan(&t,&[1,0]);let new=plan(&t,&[0,1]);
    let mut r=Runtime::start(old.clone(),&[q(2),q(7)],Retention::Replay).unwrap();
    r.advance(&[q(3)]).unwrap();r.advance(&[q(4)]).unwrap();assert_observed(&r,&[9],true);
    let p=r.switch(new.clone(),opts(Policy::PartialReplayOnly,0)).unwrap();
    assert_eq!(p.route,SwitchRoute::PartialReplay);assert!(p.exact_state);
    assert_observed(&r,&[21],true);
    r.refresh_checkpoint().unwrap();
    r.advance(&[q(5)]).unwrap();
    let d=r.switch(old,opts(Policy::DirectReplayOnly,0)).unwrap();
    assert_eq!(d.route,SwitchRoute::DirectReplay);assert!(d.exact_state);
    assert_observed(&r,&[14],true);
}
#[test]
fn independent_timevarying_bounded_route_oracle(){
    let mut r=Rng(0xABC217);let mut accepted=0;let mut refused=0;let mut positive_caps=0;let mut actual_diffs=0;
    let mut bounded_reuses=0;let mut approx_reuses=0;let mut exact_reuses=0;
    const TOL:i128=1_000_000;
    for _ in 0..100{
        let h=4;
        let ns:Vec<usize>=(0..=h).map(|_|r.next(5)).collect();
        let ms:Vec<usize>=(0..h).map(|_|r.next(3)).collect();
        let a:Vec<M>=(0..h).map(|t|M::rand(ns[t+1],ns[t],&mut r)).collect();
        let b:Vec<M>=(0..h).map(|t|M::rand(ns[t+1],ms[t],&mut r)).collect();
        let cs:Vec<Vec<M>>=(0..4).map(|_|(0..=h).map(|t|{let p=r.next(4);M::rand(p,ns[t],&mut r)}).collect()).collect();
        let timeline=Timeline::new(Model::new(a.iter().map(M::matrix).collect(),b.iter().map(M::matrix).collect(),cs[0].iter().map(M::matrix).collect()).unwrap());
        let plans:Vec<_>=cs.iter().map(|c|timeline.compile(c.iter().map(M::matrix).collect()).unwrap()).collect();
        let mut x:Vec<i128>=(0..ns[0]).map(|_|r.signed()).collect();
        let mut old=0;
        let mut s=Runtime::start(plans[old].clone(),&qs(&x),Retention::None).unwrap();
        for t in 0..=h{
            let target=r.next(4);let before=snapshot(&s);
            let result=s.switch(plans[target].clone(),opts(Policy::AutoBounded,TOL));
            match result{
                Ok(report)=>{
                    accepted+=1;old=target;
                    match report.route{
                       SwitchRoute::ExactRebind=>exact_reuses+=1,
                       SwitchRoute::BoundedRebind=>bounded_reuses+=1,
                       SwitchRoute::ApproxRebind=>approx_reuses+=1,
                       other=>panic!("retention None cannot replay: {:?}",other),
                    }
                    let (en,ed)=report.max_observation_error.parts();assert!(en>=0&&en<=TOL*ed);
                    if report.exact_state{assert_observed(&s,&cs[old][t].mv(&x),true)}
                },
                Err(_)=>{refused+=1;assert_eq!(snapshot(&s),before);}
            }
            let truth=cs[old][t].mv(&x);assert_observed(&s,&truth,false);
            let obs=s.observe().unwrap();
            for ((v,cap),true_v) in obs.values.iter().zip(&obs.abs_error).zip(&truth){
                let (en,ed)=cap.parts();assert!(en<=TOL*ed);
                if en>0{positive_caps+=1} if *v!=q(*true_v){actual_diffs+=1}
            }
            if t<h{
                let u:Vec<i128>=(0..ms[t]).map(|_|r.signed()).collect();
                s.advance(&qs(&u)).unwrap();
                x=a[t].mv(&x).into_iter().zip(b[t].mv(&u)).map(|(a,b)|a+b).collect();
                assert_observed(&s,&cs[old][t+1].mv(&x),false);
            }
        }
    }
    assert_eq!(accepted+refused,500);
    assert!(approx_reuses>0 && positive_caps>0 && actual_diffs>0);
    println!("bounded random: accepted={accepted}, refused={refused}, exact={exact_reuses}, bounded={bounded_reuses}, approx={approx_reuses}, positive scalar caps={positive_caps}, actual differences={actual_diffs}");
}
#[test]
fn exact_replay_wins_equal_proxy_against_bounded_rebind(){
    let a=m(2,2,&[1,0,0,1]);let b=m(2,8,&[0;16]);let z=m(0,2,&[]);
    let t=Timeline::new(Model::new(vec![a],vec![b],vec![z;2]).unwrap());
    let old=plan(&t,&[1,0]); let all=plan(&t,&[1,0,0,1]);
    let setup=||{
        let mut r=Runtime::start(old.clone(),&[q(2),q(7)],Retention::Replay).unwrap();
        let p=r.switch(all.clone(),opts(Policy::ApproxOnly,1000)).unwrap();
        assert!(!p.exact_state);
        r.advance(&[q(0);8]).unwrap();
        r
    };
    let mut bounded=setup();
    let b=bounded.switch(all.clone(),opts(Policy::RebindOnly,1000)).unwrap();
    assert_eq!(b.route,SwitchRoute::BoundedRebind);
    let mut replay=setup();
    let d=replay.switch(all.clone(),opts(Policy::DirectReplayOnly,1000)).unwrap();
    assert_eq!(d.route,SwitchRoute::DirectReplay);
    // Verify the actual public proxies tie; both equal on the revised implementation (actual proxy measured below).
    assert_eq!(b.work,d.work);
    let mut r=setup();
    let got=r.switch(all,opts(Policy::AutoBounded,1000)).unwrap();
    assert_eq!(got.work,b.work);
    assert!(got.exact_state,"equal-work auto selection preferred nonzero error: {got:?}");
    assert_observed(&r,&[2,7],true);
    println!("verified bounded/direct same work {}, auto exact {:?}",got.work,got.route);
}
