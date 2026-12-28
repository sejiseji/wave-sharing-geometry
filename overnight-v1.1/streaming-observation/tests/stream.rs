use wsg_core::Event;
use wsg_streaming_observation::*;
fn event(source:usize,delay:usize,gain:f64)->Event{Event{source,delay,gain}}
fn path(n:usize,b:f64)->Scenario{Scenario::new(n,&(0..n-1).map(|i|(i,i+1,0.12)).collect::<Vec<_>>(),b).unwrap()}
fn eq(a:&[f64],b:&[f64]){assert_eq!(a.len(),b.len());for (i,(&x,&y)) in a.iter().zip(b).enumerate(){assert!(x.is_finite()&&y.is_finite()&&(x-y).abs()<1e-9,"{i}: {x} != {y}");}}
#[test]
fn independent_tick_order_and_last_event(){
    for beta in [0.,0.025]{
        let g=path(6,beta);let s=[5,0];let r=[4,0,1,5];let h=20;
        let mirror=(0..6).rev().collect();
        let bank=ResponseBank::prepare(&g,&s,&r,h,&[mirror],100000,100000).unwrap();
        let mut direct=Direct::new(&g,&s,&r,h).unwrap();let mut stream=bank.session().unwrap();
        let mut de=vec![];let mut se=vec![];let mut all=vec![];
        for t in 0..h{
            let ev=match t{0=>vec![event(0,t,1.),event(0,t,-0.25),event(5,t,2.)],
                4=>vec![event(5,t,-1.)],19=>vec![event(0,t,3.)],_=>vec![]};
            all.extend_from_slice(&ev);
            let a=direct.tick(&g,t,&ev).unwrap();let b=stream.tick(&g,t,&ev).unwrap();
            assert_eq!(a.len(),r.len());assert_eq!(b.len(),r.len());eq(&a,&b);
            if t==0{assert_eq!(b,vec![0.,0.75,0.,2.]);}
            de.extend(a);se.extend(b);
        }
        let oracle=g.model().direct(&s,&r,h,&all).unwrap();
        eq(&de,&oracle);eq(&se,&oracle);assert!(bank.stats().omitted_samples>0);
        assert_eq!(direct.tick(&g,h,&[]).unwrap_err(),Error::Exhausted);
        assert_eq!(stream.tick(&g,h,&[]).unwrap_err(),Error::Exhausted);
        // Another independent session starts from zero, not the prior state.
        let mut fresh=bank.session().unwrap();assert_eq!(fresh.tick(&g,0,&[]).unwrap(),vec![0.;4]);
    }
}
#[test]
fn past_future_stale_and_atomic_input_reject(){
    let g=path(4,0.);let other=path(4,0.);let s=[0];let r=[0,3];let h=10;
    let b=ResponseBank::prepare(&g,&s,&r,h,&[],100000,100000).unwrap();
    let mut q=b.session().unwrap();let mut d=Direct::new(&g,&s,&r,h).unwrap();
    assert_eq!(q.tick(&other,0,&[]).unwrap_err(),Error::StaleScenario);
    assert_eq!(d.tick(&other,0,&[]).unwrap_err(),Error::StaleScenario);
    assert_eq!(q.tick(&g,1,&[]).unwrap_err(),Error::WrongTick);assert_eq!(d.tick(&g,1,&[]).unwrap_err(),Error::WrongTick);
    let bad=vec![event(0,0,10.),event(0,1,1.)];
    assert_eq!(q.tick(&g,0,&bad).unwrap_err(),Error::WrongEventTime);
    assert_eq!(d.tick(&g,0,&bad).unwrap_err(),Error::WrongEventTime);
    let bad=vec![event(0,0,10.),event(1,0,1.)];
    assert_eq!(q.tick(&g,0,&bad).unwrap_err(),Error::InvalidEvent);
    assert_eq!(d.tick(&g,0,&bad).unwrap_err(),Error::InvalidEvent);
    let bad=vec![event(0,0,10.),event(0,0,f64::NAN)];
    assert_eq!(q.tick(&g,0,&bad).unwrap_err(),Error::InvalidEvent);
    assert_eq!(d.tick(&g,0,&bad).unwrap_err(),Error::InvalidEvent);
    assert_eq!(q.next_tick(),0);assert_eq!(d.next_tick(),0);
    assert_eq!(q.tick(&g,0,&[]).unwrap(),vec![0.,0.]);assert_eq!(d.tick(&g,0,&[]).unwrap(),vec![0.,0.]);
    assert_eq!(q.tick(&g,0,&[]).unwrap_err(),Error::WrongTick);assert_eq!(d.tick(&g,0,&[]).unwrap_err(),Error::WrongTick);
    assert_eq!(q.tick(&g,1,&[event(0,0,1.)]).unwrap_err(),Error::WrongEventTime);
    assert_eq!(d.tick(&g,1,&[event(0,0,1.)]).unwrap_err(),Error::WrongEventTime);
    assert_eq!(q.next_tick(),1);assert_eq!(d.next_tick(),1);
}
#[test]
fn support_bound_and_budget(){
    let g=path(8,0.);let b=ResponseBank::prepare(&g,&[0],&[7],5,&[],100000,100000).unwrap();
    assert_eq!(b.stats().response_samples,0);assert_eq!(b.stats().unit_observation_queries,0);
    assert_eq!(b.stats().omitted_samples,5);
    let mut q=b.session().unwrap();
    assert_eq!(q.tick(&g,0,&[event(0,0,1.)]).unwrap(),vec![0.]);
    let b=ResponseBank::prepare(&g,&[0],&[7],8,&[],100000,100000).unwrap();
    assert_eq!(b.stats().response_samples,1);assert_eq!(b.stats().omitted_samples,7);
    assert_eq!(b.stats().unit_observation_queries,1);
    let bytes=b.stats().logical_bytes;
    assert!(matches!(ResponseBank::prepare(&g,&[0],&[7],8,&[],bytes-1,100000),Err(Error::BudgetExceeded)));
    assert_eq!(ResponseBank::prepare(&g,&[0],&[7],8,&[],bytes,100000).unwrap().stats().logical_bytes,bytes);
    assert!(matches!(ResponseBank::prepare(&g,&[0],&[7],8,&[],100000,0),Err(Error::Core(wsg_core::Error::BudgetExceeded))));
    let mut q=b.session().unwrap();let mut d=Direct::new(&g,&[0],&[7],8).unwrap();
    for t in 0..8{
        let e=if t==0{vec![event(0,t,1.)]}else{vec![]};
        let x=q.tick(&g,t,&e).unwrap();eq(&x,&d.tick(&g,t,&e).unwrap());
        if t<7{assert_eq!(x[0],0.)}else{assert_ne!(x[0],0.)}
    }
    let g=Scenario::new(4,&[(0,1,0.1),(2,3,0.1)],0.05).unwrap();
    let b=ResponseBank::prepare(&g,&[0],&[3],24,&[],100000,100000).unwrap();
    assert_eq!(b.stats().response_samples,0);assert_eq!(b.stats().unit_observation_queries,0);
    let mut q=b.session().unwrap();
    for t in 0..24{
        let e=if t==0{vec![event(0,t,f64::MAX)]}else{vec![]};
        assert_eq!(q.tick(&g,t,&e).unwrap(),vec![0.]);
    }
}
#[test]
fn finite_session_does_not_wrap_or_continue(){
    let g=path(3,0.);let s=[0];let r=[1];
    let b=ResponseBank::prepare(&g,&s,&r,2,&[],100000,100000).unwrap();let mut q=b.session().unwrap();
    assert_eq!(q.tick(&g,0,&[]).unwrap(),vec![0.]);assert_eq!(q.tick(&g,1,&[event(0,1,1.)]).unwrap(),vec![0.]);
    assert_eq!(q.tick(&g,2,&[]).unwrap_err(),Error::Exhausted);
    let b=ResponseBank::prepare(&g,&s,&r,4,&[],100000,100000).unwrap();let mut q=b.session().unwrap();
    assert_eq!(q.tick(&g,0,&[]).unwrap(),vec![0.]);assert_eq!(q.tick(&g,1,&[event(0,1,1.)]).unwrap(),vec![0.]);
    assert_ne!(q.tick(&g,2,&[]).unwrap(),vec![0.]);assert_ne!(q.tick(&g,3,&[]).unwrap(),vec![0.]);
}
#[test]
fn finite_overflow_poisoned_and_work_cap(){
    let g=path(3,0.);let s=[0];let r=[0];let h=3;
    let b=ResponseBank::prepare(&g,&s,&r,h,&[],100000,100000).unwrap();let mut q=b.session().unwrap();let mut d=Direct::new(&g,&s,&r,h).unwrap();
    let e=[event(0,0,f64::MAX),event(0,0,f64::MAX)];
    assert_eq!(q.tick(&g,0,&e).unwrap_err(),Error::NonFinite);assert_eq!(d.tick(&g,0,&e).unwrap_err(),Error::NonFinite);
    assert_eq!(q.tick(&g,0,&[]).unwrap_err(),Error::Poisoned);assert_eq!(d.tick(&g,0,&[]).unwrap_err(),Error::Poisoned);
    // Many all-zero/disconnected rows still have row-visit cost, cap before loop.
    let g=Scenario::new(2048,&[],0.).unwrap();let r:Vec<_>=(1..1025).collect();
    let b=ResponseBank::prepare(&g,&s,&r,2,&[],100000,100000).unwrap();let mut q=b.session().unwrap();
    let e=vec![event(0,0,0.);10000];
    assert_eq!(q.tick(&g,0,&e).unwrap_err(),Error::SizeLimit);
    assert_eq!(q.next_tick(),0);assert!(q.tick(&g,0,&[]).unwrap().iter().all(|&x|x==0.));
}
struct Rng(u64);
impl Rng{fn p(&mut self,n:usize)->usize{self.0^=self.0<<13;self.0^=self.0>>7;self.0^=self.0<<17;(self.0%n as u64)as usize}}
#[test]
fn random_fixed_seed_streaming(){
    let mut rng=Rng(0x20161229_20261229);let mut max:f64=0.;let mut comparisons=0;
    for c in 0..40{
        let n=6+rng.p(8);let h=1+rng.p(35);let beta=if c%3==0{0.}else{0.04};
        let mut edges=vec![];for a in 0..n{for b in a+1..n{if rng.p(5)==0{edges.push((a,b,(1+rng.p(4))as f64*0.02));}}}
        let g=Scenario::new(n,&edges,beta).unwrap();
        let s=[n-1,0,2];let r=[n-1,n/2,0,1];
        let bank=ResponseBank::prepare(&g,&s,&r,h,&[],100000,100000).unwrap();
        let mut q=bank.session().unwrap();let mut d=Direct::new(&g,&s,&r,h).unwrap();
        let mut ds=vec![];let mut qs=vec![];let mut all=vec![];
        for t in 0..h{
            let e:Vec<_>=(0..rng.p(5)).map(|_|event(s[rng.p(3)],t,(rng.p(101)as f64-50.)*0.03)).collect();
            all.extend_from_slice(&e);
            let a=q.tick(&g,t,&e).unwrap();let b=d.tick(&g,t,&e).unwrap();
            for (&x,&y) in a.iter().zip(&b){max=max.max((x-y).abs());comparisons+=1;}
            eq(&a,&b);qs.extend(a);ds.extend(b);
        }
        let oracle=g.model().direct(&s,&r,h,&all).unwrap();eq(&ds,&oracle);eq(&qs,&oracle);
    }
    println!("seed=0x2016122920261229 40 graphs, observations={comparisons}, max={max:e}");
}
