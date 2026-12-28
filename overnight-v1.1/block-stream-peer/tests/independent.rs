use wsg_core::Event;
use wsg_streaming_observation::{Scenario,ResponseBank,Direct,Error};
fn e(s:usize,t:usize,g:f64)->Event{Event{source:s,delay:t,gain:g}}
#[test]
fn independent_dyadic_oracle_and_strict_event_causality(){
    let g=Scenario::new(2,&[(0,1,0.125)],0.).unwrap();let s=[1,0];let r=[1,0];
    let bank=ResponseBank::prepare(&g,&s,&r,4,&[],10000,10000).unwrap();
    let mut q=bank.session().unwrap();let mut d=Direct::new(&g,&s,&r,4).unwrap();
    // Hand recurrence Q=[[15/8,1/8],[1/8,15/8]], u[-1]=0,
    // impulse +1 at vertex0 t0, -1/2 at vertex1 t2, output order [1,0].
    let exact=[[0.,1.],[1./8.,15./8.],[-2./64.,162./64.],[68./512.,1468./512.]];
    for t in 0..4{let events=if t==0{vec![e(0,0,1.)]}else if t==2{vec![e(1,2,-0.5)]}else{vec![]};
        assert_eq!(q.tick(&g,t,&events).unwrap(),exact[t]);assert_eq!(d.tick(&g,t,&events).unwrap(),exact[t]);}
}
#[test]
fn finite_gain_cancellation_accepted_by_direct_rejected_early_by_stream(){
    let g=Scenario::new(1,&[],0.).unwrap();let s=[0];let r=[0];
    let bank=ResponseBank::prepare(&g,&s,&r,3,&[],10000,10000).unwrap();let mut q=bank.session().unwrap();let mut d=Direct::new(&g,&s,&r,3).unwrap();
    let events=[e(0,0,f64::MAX),e(0,0,-f64::MAX)];
    // Zero mode impulse response [1,2,3]. First future gain in stream
    // overflows before cancellation; Direct first sums gains at current tick.
    assert_eq!(q.tick(&g,0,&events).unwrap_err(),Error::NonFinite);
    assert_eq!(q.tick(&g,0,&[]).unwrap_err(),Error::Poisoned);
    assert_eq!(d.tick(&g,0,&events).unwrap(),vec![0.]);assert_eq!(d.tick(&g,1,&[]).unwrap(),vec![0.]);assert_eq!(d.tick(&g,2,&[]).unwrap(),vec![0.]);
}
#[test]
fn finite_session_reset_does_not_extend_tail(){
    let g=Scenario::new(1,&[],0.).unwrap();let bank=ResponseBank::prepare(&g,&[0],&[0],2,&[],10000,10000).unwrap();
    let mut q=bank.session().unwrap();assert_eq!(q.tick(&g,0,&[]).unwrap(),vec![0.]);assert_eq!(q.tick(&g,1,&[e(0,1,1.)]).unwrap(),vec![1.]);
    assert_eq!(q.tick(&g,2,&[]).unwrap_err(),Error::Exhausted);
    let mut fresh=bank.session().unwrap();assert_eq!(fresh.tick(&g,0,&[]).unwrap(),vec![0.]);
    let bank=ResponseBank::prepare(&g,&[0],&[0],3,&[],10000,10000).unwrap();let mut longer=bank.session().unwrap();
    assert_eq!(longer.tick(&g,0,&[]).unwrap(),vec![0.]);assert_eq!(longer.tick(&g,1,&[e(0,1,1.)]).unwrap(),vec![1.]);assert_eq!(longer.tick(&g,2,&[]).unwrap(),vec![2.]);
}
#[test]
fn same_number_of_small_events_burst_cap_vs_distribution(){
    let g=Scenario::new(1,&[],0.).unwrap();let bank=ResponseBank::prepare(&g,&[0],&[0],1000,&[],100000,100000).unwrap();let mut q=bank.session().unwrap();
    let events=vec![e(0,0,1e-9);10_000];
    // 2*10000 visits + 1000*10000 coefficients exceeds 10M/tick.
    assert_eq!(q.tick(&g,0,&events).unwrap_err(),Error::SizeLimit);assert_eq!(q.next_tick(),0);assert_eq!(q.accumulated_terms(),0);
    // Splitting across time changes physics, so compare acceptance not output equality.
    let a=q.tick(&g,0,&events[..5000]).unwrap();let b=q.tick(&g,1,&vec![e(0,1,1e-9);5000]).unwrap();
    assert!((a[0]-5e-6).abs()<1e-14);assert!((b[0]-15e-6).abs()<1e-14);
}
