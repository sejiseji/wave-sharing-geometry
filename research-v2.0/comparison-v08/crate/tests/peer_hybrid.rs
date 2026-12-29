use std::sync::Arc;
use wsg_dynamic_observation::{Rat,Matrix,Model,Timeline,Strategy};
use wsg_dynamic_observation::hybrid::{HybridRuntime,HybridRetention};
fn q(x:i128)->Rat{Rat::new(x,1).unwrap()}
fn m(r:usize,c:usize,a:&[i128])->Matrix{Matrix::new(r,c,a.iter().map(|&x|q(x)).collect()).unwrap()}
fn ident(n:usize)->Matrix{m(n,n,&(0..n*n).map(|k|if k/n==k%n{1}else{0}).collect::<Vec<_>>())}
fn fixture(h:usize,a:&[i128],b:&[i128])->Arc<Timeline>{Timeline::new(Model::new(vec![m(2,2,a);h],vec![m(2,1,b);h],vec![m(0,2,&[]);h+1]).unwrap())}
fn obs(t:&Arc<Timeline>,at:usize,c:Matrix,s:Strategy)->Arc<wsg_dynamic_observation::ObservationPlan>{t.compile_at(at,vec![c;t.horizon()-at+1],s).unwrap()}
fn snapshot(h:&HybridRuntime,c:&Matrix)->(usize,usize,u64,usize,usize,bool,Vec<Rat>){(h.time(),h.rank(),h.generation(),h.retained_checkpoint_slots(),h.retained_input_slots(),h.has_replay_source(),h.observe(c).unwrap())}
#[test]
fn arbitrary_observation_reduced_replay_then_direct_at_nonzero_epoch(){
    let t=fixture(4,&[1,0,0,2],&[1,-3]);let c=m(1,2,&[1,0]);let id=ident(2);
    let mut h=HybridRuntime::start(t.clone(),&[q(3),q(7)]).unwrap();
    assert_eq!(h.observe(&id).unwrap(),vec![q(3),q(7)]);h.advance(&[q(2)]).unwrap();
    h.enter_reduced(obs(&t,1,c.clone(),Strategy::Coordinate),HybridRetention::Replay).unwrap();
    assert_eq!(h.rank(),1);assert_eq!(h.retained_checkpoint_slots(),2);assert_eq!(h.retained_input_slots(),0);
    h.advance(&[q(-2)]).unwrap();assert_eq!(h.observe(&c).unwrap(),vec![q(3)]);
    assert!(h.observe(&id).is_err());assert_eq!(h.retained_input_slots(),1);
    h.enter_direct().unwrap();assert_eq!(h.observe(&id).unwrap(),vec![q(3),q(22)]);
    assert_eq!(h.retained_checkpoint_slots(),0);assert_eq!(h.retained_input_slots(),0);
    h.advance(&[q(5)]).unwrap();assert_eq!(h.observe(&id).unwrap(),vec![q(8),q(29)]);
}
#[test]
fn no_source_rank_deficient_cannot_regain_lost_state(){
    let t=fixture(3,&[1,0,0,1],&[1,2]);let c=m(1,2,&[1,0]);let alt=m(1,2,&[0,1]);let mut h=HybridRuntime::start(t.clone(),&[q(5),q(9)]).unwrap();h.enter_reduced(obs(&t,0,c.clone(),Strategy::RowSpace),HybridRetention::None).unwrap();h.advance(&[q(3)]).unwrap();
    let old=snapshot(&h,&c);assert!(!h.has_replay_source());assert!(h.enter_direct().is_err());assert_eq!(snapshot(&h,&c),old);
    assert!(h.enter_reduced(obs(&t,1,alt,Strategy::Coordinate),HybridRetention::None).is_err());assert_eq!(snapshot(&h,&c),old);
    assert!(h.enter_reduced(obs(&t,1,c.clone(),Strategy::Full),HybridRetention::Replay).is_err());assert_eq!(snapshot(&h,&c),old);
    assert!(h.enter_reduced(obs(&t,1,c.clone(),Strategy::Coordinate),HybridRetention::Replay).is_err());assert_eq!(snapshot(&h,&c),old);
}
#[test]
fn full_rank_recovery_without_replay_and_foreign_and_future_rejection(){
    let t=fixture(3,&[2,1,1,3],&[1,2]);let id=ident(2);let c=m(2,2,&[2,3,1,-1]);let mut h=HybridRuntime::start(t.clone(),&[q(1),q(2)]).unwrap();
    assert!(h.enter_reduced(obs(&t,1,c.clone(),Strategy::RowSpace),HybridRetention::None).is_err());
    let foreign=fixture(3,&[2,1,1,3],&[1,2]);assert!(h.enter_reduced(obs(&foreign,0,c.clone(),Strategy::RowSpace),HybridRetention::None).is_err());
    h.enter_reduced(obs(&t,0,c.clone(),Strategy::RowSpace),HybridRetention::None).unwrap();assert_eq!(h.rank(),2);h.advance(&[q(3)]).unwrap();
    assert_eq!(h.observe(&c).unwrap(),vec![q(53),q(-6)]);h.enter_direct().unwrap();assert_eq!(h.observe(&id).unwrap(),vec![q(7),q(13)]);
}
#[derive(Clone)]struct M{r:usize,c:usize,a:Vec<i128>}
impl M {fn rand(r:usize,c:usize,g:&mut R)->Self{Self{r,c,a:(0..r*c).map(|_|g.signed()).collect()}}fn mat(&self)->Matrix{m(self.r,self.c,&self.a)}fn mv(&self,x:&[i128])->Vec<i128>{assert_eq!(self.c,x.len());(0..self.r).map(|i|(0..self.c).map(|j|self.a[i*self.c+j]*x[j]).sum()).collect()}}
struct R(u64);impl R{fn n(&mut self,n:usize)->usize{self.0=self.0.wrapping_mul(6364136223846793005).wrapping_add(1);((self.0>>32)as usize)%n}fn signed(&mut self)->i128{self.n(5)as i128-2}}
#[test]
fn randomized_multimode_integer_truth(){let mut g=R(0x31b0ddead);let mut count=0;let mut zero=0;let mut direct=0;let mut reduced=0;let h=7;
for case in 0..100{let d:Vec<_>=(0..=h).map(|_|g.n(7)).collect();let k:Vec<_>=(0..h).map(|_|g.n(4)).collect();zero+=d.iter().filter(|&&n|n==0).count();let a:Vec<_>=(0..h).map(|t|M::rand(d[t+1],d[t],&mut g)).collect();let b:Vec<_>=(0..h).map(|t|M::rand(d[t+1],k[t],&mut g)).collect();let t=Timeline::new(Model::new(a.iter().map(M::mat).collect(),b.iter().map(M::mat).collect(),d.iter().map(|&n|m(0,n,&[])).collect()).unwrap());let cs:Vec<_>=(0..=h).map(|j|M::rand(g.n(5),d[j],&mut g)).collect();let mut x:Vec<_>=(0..d[0]).map(|_|g.signed()).collect();let mut r=HybridRuntime::start(t.clone(),&x.iter().map(|&x|q(x)).collect::<Vec<_>>()).unwrap();
for j in 0..=h{if (j+case)%3==0{r.enter_direct().unwrap();assert_eq!(r.observe(&ident(d[j])).unwrap(),x.iter().map(|&x|q(x)).collect::<Vec<_>>());direct+=1;}else{let s=[Strategy::RowSpace,Strategy::Coordinate,Strategy::Full][(j+case/2)%3];let plan=t.compile_at(j,cs[j..].iter().map(M::mat).collect(),s).unwrap();r.enter_reduced(plan,HybridRetention::Replay).unwrap();reduced+=1;}let current=r.observe(&cs[j].mat()).unwrap();assert_eq!(current,cs[j].mv(&x).into_iter().map(q).collect::<Vec<_>>());count+=current.len();if j<h{let u:Vec<_>=(0..k[j]).map(|_|g.signed()).collect();r.advance(&u.iter().map(|&x|q(x)).collect::<Vec<_>>()).unwrap();let ax=a[j].mv(&x);let bu=b[j].mv(&u);x=ax.into_iter().zip(bu).map(|(a,b)|a+b).collect();}}}
eprintln!("100 systems, {count} scalar oracles, {zero} zero state epochs, {direct} direct and {reduced} reduced route selections");}
#[test]
fn invalid_shape_and_hidden_overflow_are_atomic(){
    let t=fixture(2,&[1,0,0,2],&[0,0]);let id=ident(2);let c=m(1,2,&[1,0]);
    assert!(HybridRuntime::start(t.clone(),&[q(1)]).is_err());
    let mut r=HybridRuntime::start(t.clone(),&[q(3),q(1i128<<110)]).unwrap();let old=snapshot(&r,&id);
    assert!(r.advance(&[]).is_err());assert_eq!(snapshot(&r,&id),old);assert!(r.observe(&m(1,1,&[1])).is_err());
    assert!(r.advance(&[q(0)]).is_err());assert_eq!(snapshot(&r,&id),old);
    r.enter_reduced(obs(&t,0,c.clone(),Strategy::Coordinate),HybridRetention::Replay).unwrap();r.advance(&[q(0)]).unwrap();let old=snapshot(&r,&c);
    assert!(r.enter_direct().is_err());assert_eq!(snapshot(&r,&c),old);
    assert!(r.enter_reduced(obs(&t,1,id.clone(),Strategy::Full),HybridRetention::Replay).is_err());assert_eq!(snapshot(&r,&c),old);
    assert!(r.advance(&[]).is_err());assert_eq!(snapshot(&r,&c),old);
    r.advance(&[q(0)]).unwrap();let old=snapshot(&r,&c);assert!(r.advance(&[q(0)]).is_err());assert_eq!(snapshot(&r,&c),old);
}
#[test]
fn direct_mode_noop_generation_and_zero_dim_recovery(){
    let t=Timeline::new(Model::new(vec![m(0,2,&[]),m(3,0,&[])],vec![m(0,0,&[]),m(3,1,&[1,-1,3])],vec![m(0,2,&[]),m(0,0,&[]),m(0,3,&[])]).unwrap());
    let mut r=HybridRuntime::start(t.clone(),&[q(2),q(9)]).unwrap();let gen=r.generation();r.enter_direct().unwrap();assert_eq!(r.generation(),gen);r.advance(&[]).unwrap();
    let c=m(0,0,&[]);let plan=t.compile_at(1,vec![c.clone(),m(0,3,&[])],Strategy::RowSpace).unwrap();r.enter_reduced(plan,HybridRetention::None).unwrap();assert_eq!(r.rank(),0);r.enter_direct().unwrap();assert_eq!(r.observe(&c).unwrap(),Vec::<Rat>::new());r.advance(&[q(2)]).unwrap();assert_eq!(r.observe(&ident(3)).unwrap(),vec![q(2),q(-2),q(6)]);
}
