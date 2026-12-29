use std::sync::Arc;
use wsg_dynamic_observation::{Rat, Matrix, Model, Timeline, ObservationPlan, Strategy, ObservationCache};
use wsg_dynamic_observation::runtime::{Runtime, Policy, Retention, SwitchOptions, SwitchRoute, BoundMode};

fn q(x:i128)->Rat{Rat::new(x,1).unwrap()}
fn m(r:usize,c:usize,a:&[i128])->Matrix{Matrix::new(r,c,a.iter().map(|&x|q(x)).collect()).unwrap()}
fn opts(p:Policy,t:i128)->SwitchOptions{SwitchOptions{policy:p,tolerance:q(t),max_work:u64::MAX}}
fn runtime(p:Arc<ObservationPlan>,x:&[i128],ret:Retention,b:BoundMode)->Runtime{Runtime::start_with_bound_mode(p,&x.iter().map(|&v|q(v)).collect::<Vec<_>>(),ret,b).unwrap()}
fn snapshot(r:&Runtime)->(usize,usize,u64,usize,usize,usize,Rat,Vec<Rat>,Vec<Rat>){
    let o=r.observe().unwrap();
    (r.time(),r.rank(),r.generation(),r.retained_input_slots(),r.retained_checkpoint_slots(),r.retained_bound_slots(),r.tolerance(),o.values,o.abs_error)
}
fn assert_obs(r:&Runtime,truth:&[i128],exact:bool){
    let o=r.observe().unwrap();assert_eq!(o.values.len(),truth.len());assert_eq!(o.abs_error.len(),truth.len());
    for ((&v,&cap),&x) in o.values.iter().zip(&o.abs_error).zip(truth){
        let (n,d)=v.parts();let (en,ed)=cap.parts();assert!(en>=0&&ed>0);
        assert!((n-x*d).abs()*ed<=en*d,"truth {x} estimate {v:?} error {cap:?}");
        if exact{assert_eq!(cap,q(0));assert_eq!(v,q(x));}
    }
}
fn fixture(h:usize,a:&[i128],b:&[i128])->Arc<Timeline>{
    Timeline::new(Model::new(vec![m(2,2,a);h],vec![m(2,1,b);h],vec![m(0,2,&[]);h+1]).unwrap())
}
fn suffix(t:&Arc<Timeline>,at:usize,row:&[i128],s:Strategy)->Arc<ObservationPlan>{
    t.compile_at(at,vec![m(row.len()/2,2,row);t.horizon()-at+1],s).unwrap()
}

#[test]
fn suffix_epochs_and_foreign_are_atomic(){
    let t=fixture(3,&[1,1,0,1],&[1,2]);
    let foreign=fixture(3,&[1,1,0,1],&[1,2]);
    let first=suffix(&t,0,&[1,0],Strategy::Coordinate);
    for strategy in [Strategy::RowSpace,Strategy::Coordinate,Strategy::Full]{
        let late=suffix(&t,2,&[0,1],strategy);
        assert_eq!(late.valid_from(),2);assert!(late.basis(0).is_none());assert!(late.rank_at(1).is_none());
        assert!(Runtime::start(late.clone(),&[q(2),q(7)],Retention::Replay).is_err());
        let mut r=runtime(first.clone(),&[2,7],Retention::Replay,BoundMode::Disabled);
        for epoch in 0..2{
            assert_eq!(r.time(),epoch);
            let before=snapshot(&r);assert!(r.switch(late.clone(),opts(Policy::AutoExact,0)).is_err());assert_eq!(snapshot(&r),before);
            r.advance(&[q(1)]).unwrap();
        }
        let before=snapshot(&r);assert!(r.switch(suffix(&foreign,2,&[0,1],strategy),opts(Policy::FastExact,0)).is_err());assert_eq!(snapshot(&r),before);
        r.switch(late,opts(Policy::FastExact,0)).unwrap();assert_obs(&r,&[11],true);r.advance(&[q(3)]).unwrap();assert_obs(&r,&[17],true);
    }
    assert!(t.compile_at(4,vec![],Strategy::Coordinate).is_err());
    assert!(t.compile_at(2,vec![m(1,2,&[1,0])],Strategy::Coordinate).is_err());
    assert!(t.compile_at(2,vec![m(1,1,&[1]),m(1,2,&[1,0])],Strategy::Coordinate).is_err());
}

#[test]
fn cache_key_order_epoch_strategy_and_eviction(){
    let t=fixture(3,&[1,0,0,1],&[1,2]);
    let mut cache=ObservationCache::new(t.clone(),1).unwrap();
    let obs=vec![m(2,2,&[1,0,0,1]);3];
    let p=cache.compile_at(1,obs.clone(),Strategy::Coordinate).unwrap();
    let again=cache.compile_at(1,obs.clone(),Strategy::Coordinate).unwrap();
    assert!(Arc::ptr_eq(&p,&again));
    let reordered=vec![m(2,2,&[0,1,1,0]);3];
    let different=cache.compile_at(1,reordered,Strategy::Coordinate).unwrap();assert!(!Arc::ptr_eq(&p,&different));
    let missed=cache.compile_at(1,obs.clone(),Strategy::Coordinate).unwrap();assert!(!Arc::ptr_eq(&p,&missed));
    let strat=cache.compile_at(1,obs.clone(),Strategy::RowSpace).unwrap();assert!(!Arc::ptr_eq(&missed,&strat));
    let terminal=cache.compile_at(3,vec![obs[0].clone()],Strategy::RowSpace).unwrap();assert_eq!(terminal.valid_from(),3);
    let p2=cache.compile_at(1,obs.clone(),Strategy::RowSpace).unwrap();assert!(!Arc::ptr_eq(&terminal,&p2));
    let f=fixture(3,&[1,0,0,1],&[1,2]);let mut foreign=ObservationCache::new(f.clone(),1).unwrap();
    let fplan=foreign.compile_at(1,obs.clone(),Strategy::RowSpace).unwrap();assert!(!Arc::ptr_eq(&fplan,&p2));
    let mut r=runtime(suffix(&t,0,&[1,0],Strategy::Coordinate),&[2,7],Retention::Replay,BoundMode::Disabled);
    r.advance(&[q(1)]).unwrap();let before=snapshot(&r);assert!(r.switch(fplan,opts(Policy::FastExact,0)).is_err());assert_eq!(snapshot(&r),before);
    // An evicted Arc is still a valid immutable plan for its own timeline.
    r.switch(p,opts(Policy::FastExact,0)).unwrap();assert_obs(&r,&[3,9],true);
    let mut disabled=ObservationCache::new(t,0).unwrap();
    let a=disabled.compile_at(1,obs.clone(),Strategy::Coordinate).unwrap();let b=disabled.compile_at(1,obs,Strategy::Coordinate).unwrap();assert!(!Arc::ptr_eq(&a,&b));
}

#[test]
fn lazy_and_eager_approximation_refresh_then_exact_recovery(){
    let t=fixture(4,&[1,0,0,-2],&[1,-3]);
    let old=suffix(&t,0,&[1,0],Strategy::Coordinate);
    let mut eager=runtime(old.clone(),&[2,7],Retention::Replay,BoundMode::Eager);
    let mut lazy=runtime(old,&[2,7],Retention::Replay,BoundMode::Lazy);
    assert_eq!(lazy.retained_bound_slots(),0);assert_eq!(eager.retained_bound_slots(),2);
    for r in [&mut eager,&mut lazy]{r.advance(&[q(-1)]).unwrap();assert_obs(r,&[1],true);}
    let new=suffix(&t,1,&[0,2],Strategy::Coordinate);
    eager.switch(new.clone(),opts(Policy::ApproxOnly,100000)).unwrap();lazy.switch(new.clone(),opts(Policy::ApproxOnly,100000)).unwrap();
    assert_eq!(eager.observe().unwrap(),lazy.observe().unwrap());assert_obs(&eager,&[-22],false);
    assert!(eager.observe().unwrap().abs_error[0].parts().0>0);
    for r in [&mut eager,&mut lazy]{r.advance(&[q(2)]).unwrap();assert_obs(r,&[32],false);r.refresh_checkpoint().unwrap();}
    let future=suffix(&t,2,&[1,1],Strategy::RowSpace);
    for r in [&mut eager,&mut lazy]{
        r.switch(future.clone(),opts(Policy::ApproxOnly,100000)).unwrap();assert_obs(r,&[19],false);
        r.advance(&[q(-3)]).unwrap();assert_obs(r,&[-23],false);
    }
    // Rebuilding from fresh checkpoint may give a tighter cap than evolving an older magnitude bound;
    // both must remain sound. Exact replay must independently restore the original state.
    for r in [&mut eager,&mut lazy]{r.switch(suffix(&t,3,&[0,1],Strategy::Coordinate),opts(Policy::DirectReplayOnly,0)).unwrap();assert_obs(r,&[-23],true);}
    assert_eq!(lazy.retained_bound_slots(),0);
}

#[test]
fn no_bound_and_no_replay_refuse_only_the_unavailable_routes(){
    let t=fixture(2,&[1,0,0,1],&[1,2]);
    let first=suffix(&t,0,&[1,0],Strategy::Coordinate);
    for (mode,ret) in [(BoundMode::Disabled,Retention::Replay),(BoundMode::Lazy,Retention::None),(BoundMode::Lazy,Retention::CheckpointOnly)]{
        let mut r=runtime(first.clone(),&[2,7],ret,mode);r.advance(&[q(3)]).unwrap();
        let before=snapshot(&r);let new=suffix(&t,1,&[0,1],Strategy::Coordinate);
        assert!(r.switch(new,opts(Policy::ApproxOnly,10000)).is_err());assert_eq!(snapshot(&r),before);
        r.switch(suffix(&t,1,&[2,0],Strategy::RowSpace),opts(Policy::FastExact,0)).unwrap();assert_obs(&r,&[10],true);
        r.advance(&[q(-1)]).unwrap();assert_obs(&r,&[8],true);
    }
    let mut at0=runtime(first.clone(),&[2,7],Retention::CheckpointOnly,BoundMode::Lazy);
    at0.switch(suffix(&t,0,&[0,1],Strategy::Coordinate),opts(Policy::ApproxOnly,10000)).unwrap();assert_obs(&at0,&[7],false);
}

#[test]
fn exact_hidden_magnitude_overflow_not_licensed_for_approximation(){
    let t=fixture(1,&[1,0,0,2],&[0,0]);let x=[4,1i128<<110];let p=suffix(&t,0,&[1,0],Strategy::Coordinate);
    let mut eager=runtime(p.clone(),&x,Retention::Replay,BoundMode::Eager);let before=snapshot(&eager);assert!(eager.advance(&[q(0)]).is_err());assert_eq!(snapshot(&eager),before);
    for mode in [BoundMode::Disabled,BoundMode::Lazy]{
        let mut r=runtime(p.clone(),&x,Retention::Replay,mode);r.advance(&[q(0)]).unwrap();assert_obs(&r,&[4],true);
        let before=snapshot(&r);let hidden=suffix(&t,1,&[0,1],Strategy::Coordinate);
        assert!(r.switch(hidden,opts(Policy::ApproxOnly,1<<20)).is_err());assert_eq!(snapshot(&r),before);
        let mut opt=opts(Policy::FastExact,0);opt.max_work=0;
        assert!(r.switch(suffix(&t,1,&[2,0],Strategy::Coordinate),opt).is_err());assert_eq!(snapshot(&r),before);
    }
}

#[derive(Clone)]
struct M{rows:usize,cols:usize,values:Vec<i128>}
impl M{
    fn rand(r:usize,c:usize,rng:&mut Rng)->Self{Self{rows:r,cols:c,values:(0..r*c).map(|_|rng.signed()).collect()}}
    fn matrix(&self)->Matrix{m(self.rows,self.cols,&self.values)}
    fn mv(&self,x:&[i128])->Vec<i128>{assert_eq!(x.len(),self.cols);(0..self.rows).map(|i|(0..self.cols).map(|j|self.values[i*self.cols+j]*x[j]).sum()).collect()}
}
struct Rng(u64);
impl Rng{fn n(&mut self,n:usize)->usize{self.0=self.0.wrapping_mul(6364136223846793005).wrapping_add(1);((self.0>>32)as usize)%n}fn signed(&mut self)->i128{self.n(5)as i128-2}}
#[test]
fn independent_variable_dims_online_suffix_and_lazy_oracle(){
    let mut rng=Rng(20261229);let h=4;let mut checks=0;let mut scalar=0;let mut approx_nonzero=0;let mut nonexact=0;let mut zero_dims=0;
    for _case in 0..64{
        let dims:Vec<_>=(0..=h).map(|_|rng.n(5)).collect();let inputs:Vec<_>=(0..h).map(|_|rng.n(3)).collect();
        zero_dims+=dims.iter().filter(|&&x|x==0).count();
        let a:Vec<_>=(0..h).map(|t|M::rand(dims[t+1],dims[t],&mut rng)).collect();
        let b:Vec<_>=(0..h).map(|t|M::rand(dims[t+1],inputs[t],&mut rng)).collect();
        let base=Model::new(a.iter().map(M::matrix).collect(),b.iter().map(M::matrix).collect(),dims.iter().map(|&n|m(0,n,&[])).collect()).unwrap();
        let timeline=Timeline::new(base);
        let initial:Vec<_>=(0..=h).map(|t|M::rand(rng.n(4),dims[t],&mut rng)).collect();
        let initial=timeline.compile_at(0,initial.iter().map(M::matrix).collect(),Strategy::Coordinate).unwrap();
        let mut x:Vec<_>=(0..dims[0]).map(|_|rng.signed()).collect();
        let mut rts:Vec<_>=[BoundMode::Eager,BoundMode::Disabled,BoundMode::Lazy].iter().map(|&mode|runtime(initial.clone(),&x,Retention::Replay,mode)).collect();
        for t in 0..=h{
            let cs:Vec<_>=(t..=h).map(|k|M::rand(rng.n(4),dims[k],&mut rng)).collect();let truth=cs[0].mv(&x);
            let strategy=[Strategy::RowSpace,Strategy::Coordinate,Strategy::Full][rng.n(3)];
            let target=timeline.compile_at(t,cs.iter().map(M::matrix).collect(),strategy).unwrap();
            for (idx,r) in rts.iter_mut().enumerate(){
                let (policy,tol)=if idx==1{(Policy::FastExact,0)}else{match rng.n(4){0=>(Policy::ApproxOnly,1<<35),1=>(Policy::AutoBounded,1<<35),_=>(Policy::FastExact,0)}};
                r.switch(target.clone(),opts(policy,tol)).unwrap_or_else(|e|panic!("epoch {t} strategy {strategy:?} policy {policy:?} dims {dims:?}: {e:?}"));
                let exact=policy==Policy::FastExact;assert_obs(r,&truth,exact);checks+=1;scalar+=truth.len();
                let obs=r.observe().unwrap();approx_nonzero+=obs.abs_error.iter().filter(|&&cap|!cap.is_zero()).count();nonexact+=obs.values.iter().zip(&truth).filter(|(v,x)|**v!=q(**x)).count();
                if idx>0{assert_eq!(r.retained_bound_slots(),0);}
                if t==2{r.refresh_checkpoint().unwrap();}
            }
            if t<h{
                let u:Vec<_>=(0..inputs[t]).map(|_|rng.signed()).collect();
                let newa=a[t].mv(&x);let newb=b[t].mv(&u);x=newa.iter().zip(newb).map(|(a,b)|a+b).collect();
                let u:Vec<_>=u.iter().map(|&v|q(v)).collect();for r in &mut rts{r.advance(&u).unwrap();}
                let truth=cs[1].mv(&x);for (idx,r) in rts.iter().enumerate(){assert_obs(r,&truth,idx==1);checks+=1;scalar+=truth.len();}
            }
        }
    }
    assert!(approx_nonzero>0&&nonexact>0&&zero_dims>0);
    eprintln!("v04 peer independent random: {checks} observation-vector checks, {scalar} scalar comparisons, {approx_nonzero} positive caps, {nonexact} actually nonexact scalars, {zero_dims} zero-dimension epochs");
}

#[test]
fn fast_identity_preserves_prior_error_and_preflights_current_output(){
    let t=fixture(1,&[1,0,0,1],&[0,0]);
    let old=suffix(&t,0,&[1,0],Strategy::Coordinate);let hidden=suffix(&t,0,&[0,1],Strategy::Coordinate);
    let mut no_replay=runtime(old.clone(),&[2,7],Retention::None,BoundMode::Eager);
    no_replay.switch(hidden.clone(),opts(Policy::ApproxOnly,100)).unwrap();
    let before=snapshot(&no_replay);assert!(before.8[0].parts().0>0);
    assert!(no_replay.switch(hidden.clone(),opts(Policy::FastExact,0)).is_err());assert_eq!(snapshot(&no_replay),before);
    let mut retained=runtime(old,&[2,7],Retention::Replay,BoundMode::Lazy);
    retained.switch(hidden.clone(),opts(Policy::ApproxOnly,100)).unwrap();
    let exact=retained.switch(hidden,opts(Policy::FastExact,0)).unwrap();assert!(exact.exact_state);
    assert!(matches!(exact.route,SwitchRoute::PartialReplay|SwitchRoute::DirectReplay));assert_obs(&retained,&[7],true);
    let zero_h=fixture(0,&[1,0,0,1],&[0,0]);
    let safe=suffix(&zero_h,0,&[0,1],Strategy::Full);let overflow=suffix(&zero_h,0,&[2,0],Strategy::Full);
    let mut r=runtime(safe,&[1i128<<110,1],Retention::None,BoundMode::Disabled);let before=snapshot(&r);
    assert!(r.switch(overflow,opts(Policy::FastExact,0)).is_err());assert_eq!(snapshot(&r),before);
}
