use std::sync::Arc;
use wsg_dynamic_observation::{Rat,Matrix,Model,Timeline,ObservationPlan,Strategy,ObservationCache};
use wsg_dynamic_observation::runtime::{Runtime,Policy,Retention,SwitchOptions,BoundMode,BoundIntent};
fn q(x:i128)->Rat{Rat::new(x,1).unwrap()}
fn m(r:usize,c:usize,a:&[i128])->Matrix{Matrix::new(r,c,a.iter().map(|&x|q(x)).collect()).unwrap()}
fn opts(p:Policy,t:i128)->SwitchOptions{SwitchOptions{policy:p,tolerance:q(t),max_work:u64::MAX}}
fn fixture(h:usize,a:&[i128],b:&[i128])->Arc<Timeline>{Timeline::new(Model::new(vec![m(2,2,a);h],vec![m(2,1,b);h],vec![m(0,2,&[]);h+1]).unwrap())}
fn suf(t:&Arc<Timeline>,at:usize,row:&[i128],s:Strategy)->Arc<ObservationPlan>{t.compile_at(at,vec![m(row.len()/2,2,row);t.horizon()-at+1],s).unwrap()}
fn runtime(p:Arc<ObservationPlan>,x:&[i128],ret:Retention,mode:BoundMode)->Runtime{Runtime::start_with_bound_mode(p,&x.iter().map(|&v|q(v)).collect::<Vec<_>>(),ret,mode).unwrap()}
fn snap(r:&Runtime)->(usize,usize,u64,usize,usize,usize,BoundMode,Rat,Vec<Rat>,Vec<Rat>){let o=r.observe().unwrap();(r.time(),r.rank(),r.generation(),r.retained_input_slots(),r.retained_checkpoint_slots(),r.retained_bound_slots(),r.bound_mode(),r.tolerance(),o.values,o.abs_error)}
fn check(values:&[Rat],caps:&[Rat],truth:&[i128],exact:bool)->usize{
    assert_eq!(values.len(),truth.len());assert_eq!(caps.len(),truth.len());let mut nonexact=0;
    for ((&v,&cap),&x) in values.iter().zip(caps).zip(truth){let(n,d)=v.parts();let(en,ed)=cap.parts();assert!(en>=0&&ed>0);assert!((n-x*d).abs()*ed<=en*d,"truth {x}, estimate {v:?}, cap {cap:?}");if exact{assert_eq!(cap,q(0));assert_eq!(v,q(x));}if v!=q(x){nonexact+=1;}}
    nonexact
}
#[test]
fn mode_switch_preserves_existing_error_and_generation(){
    let t=fixture(4,&[1,0,0,-2],&[1,-3]);let first=suf(&t,0,&[1,0],Strategy::Coordinate);
    let mut r=runtime(first,&[2,7],Retention::Replay,BoundMode::Eager);
    r.advance(&[q(-1)]).unwrap();r.switch(suf(&t,1,&[0,2],Strategy::Coordinate),opts(Policy::ApproxOnly,100000)).unwrap();
    let before=snap(&r);assert!(before.9[0].parts().0>0);assert!(r.has_replay_source()&&r.can_reconstruct_bound());
    r.change_bound_mode(BoundMode::Disabled).unwrap();let after=snap(&r);
    assert_eq!(after,(before.0,before.1,before.2+1,before.3,before.4,0,BoundMode::Disabled,before.7,before.8.clone(),before.9.clone()));
    r.change_bound_mode(BoundMode::Disabled).unwrap();assert_eq!(snap(&r),after);
    r.advance(&[q(2)]).unwrap();let obs=r.observe().unwrap();check(&obs.values,&obs.abs_error,&[32],false);assert!(obs.abs_error[0].parts().0>0);
    let removed=snap(&r);assert!(r.switch(suf(&t,2,&[1,1],Strategy::Coordinate),opts(Policy::ApproxOnly,100000)).is_err());assert_eq!(snap(&r),removed);
    r.refresh_checkpoint().unwrap();let pre=snap(&r);r.change_bound_mode(BoundMode::Eager).unwrap();let post=snap(&r);
    assert_eq!(post,(pre.0,pre.1,pre.2+1,pre.3,pre.4,2,BoundMode::Eager,pre.7,pre.8,pre.9));
    r.change_bound_mode(BoundMode::Lazy).unwrap();r.advance(&[q(-3)]).unwrap();let obs=r.observe().unwrap();check(&obs.values,&obs.abs_error,&[-46],false);
    // Exact restoration is a separate verified transition, not a side effect of mode changes.
    r.switch(suf(&t,3,&[0,1],Strategy::Coordinate),opts(Policy::FastExact,0)).unwrap();let obs=r.observe().unwrap();check(&obs.values,&obs.abs_error,&[-23],true);
}
#[test]
fn promotion_rejects_missing_or_overflowing_provenance_atomically(){
    let t=fixture(2,&[1,0,0,1],&[1,2]);let p=suf(&t,0,&[1,0],Strategy::Coordinate);
    for ret in [Retention::None,Retention::CheckpointOnly]{let mut r=runtime(p.clone(),&[2,7],ret,BoundMode::Eager);r.advance(&[q(3)]).unwrap();r.change_bound_mode(BoundMode::Lazy).unwrap();let before=snap(&r);
        assert!(!r.has_replay_source()&&!r.can_reconstruct_bound());assert!(r.change_bound_mode(BoundMode::Eager).is_err());assert_eq!(snap(&r),before);
        let hidden=suf(&t,1,&[0,1],Strategy::Coordinate);for policy in [Policy::ApproxOnly,Policy::AutoBounded,Policy::FastExact,Policy::DirectReplayOnly,Policy::PartialReplayOnly]{assert!(r.switch(hidden.clone(),opts(policy,1<<30)).is_err());assert_eq!(snap(&r),before);}
    }
    let t=fixture(1,&[1,0,0,2],&[0,0]);let p=suf(&t,0,&[1,0],Strategy::Coordinate);
    let mut hidden_overflow=runtime(p,&[4,1i128<<110],Retention::Replay,BoundMode::Lazy);hidden_overflow.advance(&[q(0)]).unwrap();let before=snap(&hidden_overflow);
    assert!(hidden_overflow.has_replay_source()&&hidden_overflow.can_reconstruct_bound());assert!(hidden_overflow.change_bound_mode(BoundMode::Eager).is_err());assert_eq!(snap(&hidden_overflow),before);
    assert!(hidden_overflow.refresh_checkpoint().is_err());assert_eq!(snap(&hidden_overflow),before);
    hidden_overflow.change_bound_mode(BoundMode::Disabled).unwrap();let o=hidden_overflow.observe().unwrap();check(&o.values,&o.abs_error,&[4],true);
}

#[derive(Clone)]struct M{r:usize,c:usize,a:Vec<i128>}
impl M{
fn rand(r:usize,c:usize,g:&mut Rng)->Self{Self{r,c,a:(0..r*c).map(|_|g.signed()).collect()}}
fn matrix(&self)->Matrix{m(self.r,self.c,&self.a)}
fn nz(&self,i:usize,j:usize)->bool{self.a[i*self.c+j]!=0}
fn mv(&self,x:&[i128])->Vec<i128>{assert_eq!(self.c,x.len());(0..self.r).map(|i|(0..self.c).map(|j|self.a[i*self.c+j]*x[j]).sum()).collect()}
}
struct Rng(u64);impl Rng{fn n(&mut self,n:usize)->usize{self.0=self.0.wrapping_mul(6364136223846793005).wrapping_add(1);((self.0>>32)as usize)%n}fn signed(&mut self)->i128{self.n(5)as i128-2}}
#[test]
fn estimator_integer_support_matches_independent_mask_and_counts(){
    let mut rng=Rng(0x1033f982);let h=4;let mut masks=0;let mut zeros=0;
    for case in 0..70{let d:Vec<_>=(0..=h).map(|_|rng.n(7)).collect();let input:Vec<_>=(0..h).map(|_|rng.n(4)).collect();
        zeros+=d.iter().filter(|&&n|n==0).count();
        let a:Vec<_>=(0..h).map(|t|M::rand(d[t+1],d[t],&mut rng)).collect();let b:Vec<_>=(0..h).map(|t|M::rand(d[t+1],input[t],&mut rng)).collect();
        let t=Timeline::new(Model::new(a.iter().map(M::matrix).collect(),b.iter().map(M::matrix).collect(),d.iter().map(|&n|m(0,n,&[])).collect()).unwrap());
        for at in 0..=h{let c:Vec<_>=(at..=h).map(|k|M::rand(rng.n(5),d[k],&mut rng)).collect();let req:Vec<_>=c.iter().map(M::matrix).collect();
            let e=t.estimate_suffix(at,&req).unwrap();assert_eq!(e.at,at);assert_eq!(e.layers.len(),h-at+1);
            let mut next=Vec::<bool>::new();
            for k in (at..=h).rev(){let cm=&c[k-at];let mut mask=vec![false;d[k]];
                for i in 0..cm.r{for j in 0..cm.c{mask[j]|=cm.nz(i,j)}}
                if k<h{for i in 0..d[k+1]{if next[i]{for j in 0..d[k]{mask[j]|=a[k].nz(i,j)}}}}
                let row_nz:Vec<_>=(0..cm.r).map(|i|(0..cm.c).filter(|&j|cm.nz(i,j)).count()).collect();let l=&e.layers[k-at];
                let expected_mask=mask.iter().enumerate().fold(0u64,|s,(i,&p)|s|if p{1u64<<i}else{0});
                assert_eq!(l.epoch,k);assert_eq!(l.state_dim,d[k]);assert_eq!(l.retained_coordinate_mask,expected_mask,"case {case} epoch {k}");assert_eq!(l.retained_coordinates,mask.iter().filter(|&&p|p).count());
                assert_eq!(l.observation_rows,cm.r);assert_eq!(l.observation_entries,cm.r*cm.c);assert_eq!(l.observation_nonzero,row_nz.iter().sum::<usize>());
                assert_eq!(l.zero_observation_rows,row_nz.iter().filter(|&&x|x==0).count());assert_eq!(l.singleton_observation_rows,row_nz.iter().filter(|&&x|x==1).count());assert_eq!(l.mixed_observation_rows,row_nz.iter().filter(|&&x|x>1).count());
                let duplicate=(0..cm.r).filter(|&i|row_nz[i]>0&&(0..i).any(|j|cm.a[i*cm.c..(i+1)*cm.c]==cm.a[j*cm.c..(j+1)*cm.c])).count();assert_eq!(l.duplicate_observation_rows,duplicate);
                if k<h{let mut ca=0;let mut cb=0;let mut fa=0;let mut fb=0;
                    for i in 0..d[k+1]{for j in 0..d[k]{if a[k].nz(i,j){fa+=1;if next[i]&&mask[j]{ca+=1}}}for j in 0..input[k]{if b[k].nz(i,j){fb+=1;if next[i]{cb+=1}}}}
                    assert_eq!(l.full_a_nonzero,fa);assert_eq!(l.full_b_nonzero,fb);assert_eq!(l.coordinate_a_nonzero,ca);assert_eq!(l.coordinate_b_nonzero,cb);
                }
                next=mask;masks+=1;
            }
            let plan=t.compile_at(at,req,Strategy::Coordinate).unwrap();for l in &e.layers{assert_eq!(plan.rank_at(l.epoch),Some(l.retained_coordinates));}
        }
    }
    assert_eq!(masks,1050);assert!(zeros>0);eprintln!("independent suffix estimator: {masks} mask/count comparisons; {zeros} zero-dimension epoch draws");
}
#[test]
fn estimator_bit63_bad_epoch_and_cache_probe_do_not_mutate_recency(){
    let t=Timeline::new(Model::new(vec![],vec![],vec![m(0,64,&[])]).unwrap());let mut row=vec![0;64];row[63]=1;let feature=t.estimate_suffix(0,&[m(1,64,&row)]).unwrap();
    assert_eq!(feature.layers[0].retained_coordinate_mask,1u64<<63);assert_eq!(feature.layers[0].retained_coordinates,1);
    assert!(t.estimate_suffix(1,&[]).is_err());assert!(t.estimate_suffix(0,&[]).is_err());assert!(t.estimate_suffix(0,&[m(0,63,&[])]).is_err());
    let t=fixture(1,&[1,0,0,1],&[1,2]);let mut cache=ObservationCache::new(t,2).unwrap();let a=vec![m(1,2,&[1,0]);2];let b=vec![m(1,2,&[0,1]);2];let c=vec![m(1,2,&[1,1]);2];
    cache.compile_at(0,a.clone(),Strategy::Coordinate).unwrap();cache.compile_at(0,b.clone(),Strategy::Coordinate).unwrap();let stats=cache.stats();
    assert!(cache.contains(0,&a,Strategy::Coordinate));assert!(!cache.contains(0,&a,Strategy::Full));assert_eq!(cache.stats(),stats);
    cache.compile_at(0,c,Strategy::Coordinate).unwrap();assert!(!cache.contains(0,&a,Strategy::Coordinate));assert!(cache.contains(0,&b,Strategy::Coordinate));
}

use wsg_dynamic_observation::adaptive::{AdaptiveRuntime,AdaptiveConfig,AdaptiveRequest,Accuracy,AttemptOutcome};
fn req(accuracy:Accuracy,expected_reuse:usize,max_work:u64)->AdaptiveRequest{AdaptiveRequest{expected_reuse,accuracy,max_work}}
fn asnap(r:&AdaptiveRuntime)->((usize,usize,u64,usize,usize,usize,BoundMode,Rat,Vec<Rat>,Vec<Rat>),Strategy,usize,AdaptiveConfig){(snap(r.runtime()),r.strategy(),r.active_owned_plan_payload_bytes(),r.config())}
fn check_adaptive(r:&AdaptiveRuntime,truth:&[i128],exact:bool)->usize{let o=r.observe().unwrap();check(&o.values,&o.abs_error,truth,exact)}
#[test]
fn adaptive_hint_is_not_a_recovery_source_or_approximation_permission(){
    let t=fixture(2,&[1,0,0,1],&[1,2]);let a=vec![m(1,2,&[1,0]);3];let config=AdaptiveConfig{retention:Retention::None,bound_intent:BoundIntent::ExactOnly,cache_capacity:2,..AdaptiveConfig::default()};
    let (mut r,d)=AdaptiveRuntime::start(t,a,&[q(2),q(7)],config,usize::MAX).unwrap();
    assert_eq!(d.chosen,Strategy::Coordinate);assert_eq!(r.rank(),1);assert_eq!(r.bound_mode(),BoundMode::Disabled);
    r.advance(&[q(3)]).unwrap();let before=asnap(&r);let hidden=vec![m(1,2,&[0,1]);2];
    for reuse in [0,1,4,usize::MAX]{for accuracy in [Accuracy::Exact,Accuracy::Bounded{tolerance:q(100000)}]{
        assert!(r.switch(hidden.clone(),req(accuracy,reuse,u64::MAX)).is_err());assert_eq!(asnap(&r),before);
    }}
    assert!(r.change_bound_intent(BoundIntent::FrequentApprox).is_err());assert_eq!(asnap(&r),before);
    assert!(r.refresh_checkpoint().is_err());assert_eq!(asnap(&r),before);
    let invalids=[vec![],vec![m(0,2,&[])],vec![m(1,1,&[2]),m(1,2,&[1,0])]];
    for c in invalids{assert!(r.switch(c,req(Accuracy::Exact,usize::MAX,u64::MAX)).is_err());assert_eq!(asnap(&r),before);}
    assert!(r.switch(hidden.clone(),req(Accuracy::Bounded{tolerance:q(-1)},0,u64::MAX)).is_err());assert_eq!(asnap(&r),before);
    assert!(r.switch(vec![m(1,2,&[2,0]);2],req(Accuracy::Exact,0,0)).is_err());assert_eq!(asnap(&r),before);
    // A failed request may warm immutable cache entries, but clearing them does not change the active state.
    r.clear_cache();assert_eq!(asnap(&r),before);assert_eq!(r.cache_stats().entries,0);
    let c=vec![m(1,2,&[2,0]);2];let d=r.switch(c,req(Accuracy::Exact,0,u64::MAX)).unwrap();assert_eq!(d.epoch,1);assert!(d.switch.unwrap().exact_state);check_adaptive(&r,&[10],true);
}
#[test]
fn adaptive_payload_limit_and_checked_arithmetic_are_atomic(){
    let t=fixture(1,&[1,0,0,1],&[0,0]);let a=vec![m(1,2,&[0,1]);2];
    let (mut r,_)=AdaptiveRuntime::start(t.clone(),a.clone(),&[q(1i128<<110),q(1)],AdaptiveConfig::default(),1).unwrap();let before=asnap(&r);
    let overflow=vec![m(1,2,&[2,0]);2];assert!(r.switch(overflow,req(Accuracy::Exact,usize::MAX,u64::MAX)).is_err());assert_eq!(asnap(&r),before);
    // A nonzero C admits no active plan under a zero payload cap. Capacity is independently entry-scoped.
    let cap=AdaptiveConfig{max_owned_plan_payload_bytes:0,..AdaptiveConfig::default()};assert!(AdaptiveRuntime::start(t.clone(),a.clone(),&[q(1),q(1)],cap,1).is_err());
    let config=AdaptiveConfig{cache_capacity:65,..AdaptiveConfig::default()};assert!(AdaptiveRuntime::start(t.clone(),a,&[q(1),q(1)],config,1).is_err());
    let cap=AdaptiveConfig{max_owned_plan_payload_bytes:0,..AdaptiveConfig::default()};
    let (mut empty,_)=AdaptiveRuntime::start(t,vec![m(0,2,&[]);2],&[q(1),q(1)],cap,1).unwrap();let before=asnap(&empty);assert!(empty.switch(vec![m(1,2,&[1,1]);2],req(Accuracy::Exact,1,u64::MAX)).is_err());assert_eq!(asnap(&empty),before);
}
#[test]
fn adaptive_mode_intent_demotion_keeps_prior_error_and_exact_requires_recovery(){
    let t=fixture(2,&[1,0,0,1],&[0,0]);let a=vec![m(1,2,&[1,0]);3];
    let config=AdaptiveConfig{retention:Retention::None,bound_intent:BoundIntent::RareApprox,..AdaptiveConfig::default()};
    let (mut r,_)=AdaptiveRuntime::start(t,a,&[q(2),q(7)],config,1).unwrap();assert_eq!(r.bound_mode(),BoundMode::Eager);assert_eq!(r.rank(),1);
    let hidden=vec![m(1,2,&[0,1]);3];let d=r.switch(hidden.clone(),req(Accuracy::Bounded{tolerance:q(100)},usize::MAX,u64::MAX)).unwrap();assert!(!d.switch.unwrap().exact_state);check_adaptive(&r,&[7],false);
    let pre=snap(r.runtime());assert!(pre.9[0].parts().0>0);r.change_bound_intent(BoundIntent::ExactOnly).unwrap();let post=snap(r.runtime());
    assert_eq!(post,(pre.0,pre.1,pre.2+1,pre.3,pre.4,0,BoundMode::Disabled,pre.7,pre.8,pre.9));
    let before=asnap(&r);assert!(r.switch(hidden.clone(),req(Accuracy::Exact,usize::MAX,u64::MAX)).is_err());assert_eq!(asnap(&r),before);
    assert!(r.change_bound_intent(BoundIntent::FrequentApprox).is_err());assert_eq!(asnap(&r),before);
    r.advance(&[q(0)]).unwrap();check_adaptive(&r,&[7],false);assert!(r.observe().unwrap().abs_error[0].parts().0>0);
}
#[test]
fn adaptive_randomized_integer_oracle_and_intent_changes(){
    let mut rng=Rng(0x108b249a);let h=4;let mut scalar=0;let mut checks=0;let mut nonexact=0;let mut decisions=[0;3];let mut zero_epochs=0;
    for seed in 0..80{let dims:Vec<_>=(0..=h).map(|_|rng.n(7)).collect();let input:Vec<_>=(0..h).map(|_|rng.n(3)).collect();zero_epochs+=dims.iter().filter(|&&n|n==0).count();
        let a:Vec<_>=(0..h).map(|t|M::rand(dims[t+1],dims[t],&mut rng)).collect();let b:Vec<_>=(0..h).map(|t|M::rand(dims[t+1],input[t],&mut rng)).collect();
        let t=Timeline::new(Model::new(a.iter().map(M::matrix).collect(),b.iter().map(M::matrix).collect(),dims.iter().map(|&n|m(0,n,&[])).collect()).unwrap());
        let c0:Vec<_>=(0..=h).map(|k|M::rand(rng.n(4),dims[k],&mut rng)).collect();let mut x:Vec<_>=(0..dims[0]).map(|_|rng.signed()).collect();
        let config=AdaptiveConfig{retention:Retention::Replay,bound_intent:[BoundIntent::ExactOnly,BoundIntent::RareApprox,BoundIntent::FrequentApprox][seed%3],cache_capacity:seed%5,..AdaptiveConfig::default()};
        let (mut r,d)=AdaptiveRuntime::start(t,c0.iter().map(M::matrix).collect(),&x.iter().map(|&v|q(v)).collect::<Vec<_>>(),config,seed%8).unwrap();assert_eq!(d.switch,None);check_adaptive(&r,&c0[0].mv(&x),true);
        let rank_idx=|s|match s{Strategy::Coordinate=>0,Strategy::RowSpace=>1,Strategy::Full=>2};decisions[rank_idx(d.chosen)]+=1;
        for at in 0..=h{let intent=[BoundIntent::ExactOnly,BoundIntent::RareApprox,BoundIntent::FrequentApprox][rng.n(3)];r.change_bound_intent(intent).unwrap();
            let cs:Vec<_>=(at..=h).map(|k|M::rand(rng.n(5),dims[k],&mut rng)).collect();let c:Vec<_>=cs.iter().map(M::matrix).collect();
            let accuracy=if intent==BoundIntent::ExactOnly||rng.n(2)==0{Accuracy::Exact}else{Accuracy::Bounded{tolerance:q(1<<35)}};let exact=accuracy==Accuracy::Exact;
            let hints=[0usize,1,4,7,usize::MAX];let expected_reuse=hints[rng.n(hints.len())];
            let d=r.switch(c,req(accuracy,expected_reuse,u64::MAX)).unwrap_or_else(|e|panic!("seed {seed} epoch {at}: {e:?}"));
            assert_eq!(d.epoch,at);assert_eq!(d.expected_reuse,expected_reuse);assert_eq!(d.chosen,r.strategy());assert_eq!(d.bound_mode,r.bound_mode());assert_eq!(d.owned_plan_payload_bytes,r.active_owned_plan_payload_bytes());assert!(matches!(d.attempts.last().unwrap().outcome,AttemptOutcome::Selected));
            if exact{assert!(d.switch.unwrap().exact_state)};decisions[rank_idx(d.chosen)]+=1;
            let truth=cs[0].mv(&x);nonexact+=check_adaptive(&r,&truth,exact);checks+=1;scalar+=truth.len();assert!(r.cache_stats().entries<=config.cache_capacity);
            if at==2{r.refresh_checkpoint().unwrap()}
            if at<h{let u:Vec<_>=(0..input[at]).map(|_|rng.signed()).collect();x=a[at].mv(&x).iter().zip(b[at].mv(&u)).map(|(v,w)|v+w).collect();r.advance(&u.iter().map(|&v|q(v)).collect::<Vec<_>>()).unwrap();let truth=cs[1].mv(&x);nonexact+=check_adaptive(&r,&truth,exact);checks+=1;scalar+=truth.len();}
        }
    }
    assert!(decisions.iter().all(|&v|v>0)&&zero_epochs>0);eprintln!("adaptive independent oracle: {checks} observation-vector checks, {scalar} scalars, {nonexact} nonexact estimates within cap, strategy counts Coordinate/RowSpace/Full={decisions:?}, {zero_epochs} zero-dimension epochs");
}

fn half_matrix(r:usize,c:usize,a:&[i128])->Matrix{Matrix::new(r,c,a.iter().map(|&x|Rat::new(x,2).unwrap()).collect()).unwrap()}
fn check_fraction(values:&[Rat],caps:&[Rat],truth_num:&[i128],truth_den:i128,exact:bool)->usize{
    assert_eq!(values.len(),truth_num.len());assert_eq!(caps.len(),truth_num.len());let mut nonexact=0;
    for ((&v,&cap),&x) in values.iter().zip(caps).zip(truth_num){let(n,d)=v.parts();let(en,ed)=cap.parts();assert!(en>=0);let residual=(n*truth_den-x*d).abs();assert!(residual*ed<=en*d*truth_den,"truth {x}/{truth_den} estimate {v:?} cap {cap:?}");if exact{assert_eq!(cap,q(0));assert_eq!(residual,0)}if residual!=0{nonexact+=1;}}
    nonexact
}
#[test]
fn adaptive_no_replay_dyadic_oracle_proves_nontrivial_error_bound(){
    // Independent exact dyadic arithmetic: x_num / (8*2^t), A/B entries /2,
    // inputs /8 and observations /2. No Rat operations compute the reference.
    let mut rng=Rng(0xc8912cfe);let n=5;let h=3;let mut checked=0;let mut nonexact=0;let mut rejected_exact=0;let mut positive_caps=0;
    for case in 0..64{let a:Vec<_>=(0..h).map(|_|{let mut v=M{r:n,c:n,a:vec![0;n*n]};for i in 0..n{v.a[i*n+i]=if rng.n(2)==0{-2}else{2};}v}).collect();let b:Vec<_>=(0..h).map(|_|M::rand(n,2,&mut rng)).collect();
        let timeline=Timeline::new(Model::new(a.iter().map(|m|half_matrix(m.r,m.c,&m.a)).collect(),b.iter().map(|m|half_matrix(m.r,m.c,&m.a)).collect(),vec![m(0,n,&[]);h+1]).unwrap());
        let mut initial=vec![0;n];initial[0]=2;let start=vec![half_matrix(1,n,&initial);h+1];let mut x:Vec<_>=(0..n).map(|_|rng.signed()+5).collect();let mut den=8_i128;
        let x0=x.iter().map(|&v|Rat::new(v,den).unwrap()).collect::<Vec<_>>();let cfg=AdaptiveConfig{retention:Retention::None,bound_intent:BoundIntent::RareApprox,cache_capacity:case%5,..AdaptiveConfig::default()};
        let (mut r,d)=AdaptiveRuntime::start(timeline,start,&x0,cfg,case%8).unwrap();assert_eq!(d.chosen,Strategy::Coordinate);assert_eq!(r.rank(),1);assert!(!r.has_replay_source());
        for at in 0..=h{let cs:Vec<_>=(at..=h).map(|k|if k==0{let mut a=vec![0;n];a[1]=2;M{r:1,c:n,a}}else{M::rand(rng.n(4),n,&mut rng)}).collect();let request:Vec<_>=cs.iter().map(|m|half_matrix(m.r,m.c,&m.a)).collect();
            let exact_req=at%2==0;let before=asnap(&r);let expected_reuse=[0,1,4,usize::MAX][case%4];let outcome=if exact_req{r.switch(request.clone(),req(Accuracy::Exact,expected_reuse,u64::MAX))}else{r.switch(request.clone(),req(Accuracy::Bounded{tolerance:q(1<<20)},expected_reuse,u64::MAX))};
            let (d,exact)=match outcome{Ok(d)=>(d,exact_req),Err(_) if exact_req=>{assert_eq!(asnap(&r),before);rejected_exact+=1;(r.switch(request,req(Accuracy::Bounded{tolerance:q(1<<20)},expected_reuse,u64::MAX)).unwrap(),false)},Err(e)=>panic!("case {case}, t {at}, bounded rejected: {e:?}")};
            if exact{assert!(d.switch.unwrap().exact_state)}
            let o=r.observe().unwrap();let truth=cs[0].mv(&x);nonexact+=check_fraction(&o.values,&o.abs_error,&truth,2*den,exact);checked+=truth.len();positive_caps+=o.abs_error.iter().filter(|v|!v.is_zero()).count();
            if at<h{let u:Vec<_>=(0..2).map(|_|rng.signed()).collect();let ax=a[at].mv(&x);let bu=b[at].mv(&u);x=ax.iter().zip(&bu).map(|(v,w)|v+w*(den/8)).collect();den*=2;
                r.advance(&u.iter().map(|&v|Rat::new(v,8).unwrap()).collect::<Vec<_>>()).unwrap();let o=r.observe().unwrap();let truth=cs[1].mv(&x);nonexact+=check_fraction(&o.values,&o.abs_error,&truth,2*den,exact);checked+=truth.len();}
        }
    }
    assert!(rejected_exact>=64&&nonexact>0&&positive_caps>0);eprintln!("adaptive no-replay exact dyadic oracle: {checked} scalar comparisons, {nonexact} nonexact estimates within cap, {positive_caps} positive caps after switches, {rejected_exact} atomic exact-route refusals");
}
