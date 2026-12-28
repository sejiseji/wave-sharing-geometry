use wsg_sparse_pair_selection::*;
use wsg_core::Event;
fn pair(source:usize,receiver:usize)->Pair{Pair{source,receiver}}
fn ev(source:usize,delay:usize,gain:f64)->Event{Event{source,delay,gain}}
fn path(n:usize,b:f64)->Graph{Graph::new(n,&(0..n-1).map(|i|(i,i+1,0.12)).collect::<Vec<_>>(),b).unwrap()}
fn eq(a:f64,b:f64){assert!(a.is_finite()&&b.is_finite()&&(a-b).abs()<1e-9,"{a} != {b}");}
fn direct_pairs(g:&Graph,b:&Bank<'_>,e:&[Event]){
    let got=b.query(g,e).unwrap();let p=b.pairs();let h=b.horizon();
    for (i,a) in p.iter().enumerate(){
        let es=e.iter().filter(|e|e.source==a.source).copied().collect::<Vec<_>>();
        let v=g.model().direct(&[a.source],&[a.receiver],h,&es).unwrap();
        let u=g.model().direct(&[a.source],&[a.receiver],h,&[ev(a.source,0,1.)]).unwrap();
        for t in 0..h{eq(v[t],got[t*p.len()+i]);eq(u[t],b.unit_value(i,t).unwrap());}
    }
}
#[test]
fn sparse_two_star_and_dense_negative(){
    let g=path(8,0.);let p=[pair(0,4),pair(0,5),pair(0,6),pair(0,7),pair(1,4),pair(2,4),pair(3,4)];
    let a=Bank::prepare(&g,&p,12,Policy::Conventional,100000).unwrap();
    let b=Bank::prepare(&g,&p,12,Policy::Auto,100000).unwrap();
    assert_eq!(a.stats().solves,4);assert_eq!(b.stats().solves,2);assert_eq!(b.stats().matching.len(),2);
    assert_eq!(b.stats().anchors,vec![0,4]);assert!(b.stats().endpoint_optimal);
    assert_eq!(a.stats().logical_bytes,b.stats().logical_bytes);
    let e=[ev(0,0,1.),ev(1,3,-0.8),ev(0,1,-0.5),ev(3,0,2.)];
    direct_pairs(&g,&b,&e);direct_pairs(&g,&a,&e);
    let full=(0..4).flat_map(|s|(4..8).map(move|r|pair(s,r))).collect::<Vec<_>>();
    let b=Bank::prepare(&g,&full,12,Policy::Auto,100000).unwrap();
    assert_eq!(b.stats().solves,4);assert_eq!(b.stats().matching.len(),4);
    let distinct=(0..4).map(|s|pair(s,s+4)).collect::<Vec<_>>();
    let b=Bank::prepare(&g,&distinct,12,Policy::Auto,100000).unwrap();
    assert_eq!(b.stats().solves,4);assert_eq!(b.stats().matching.len(),4);
}
#[test]
fn overlap_fallback_self_loop_and_reverse_requests(){
    let g=path(6,0.025);
    let p=[pair(0,1),pair(1,2),pair(2,0),pair(2,2),pair(1,0),pair(4,0)];
    assert!(matches!(Bank::prepare(&g,&p,10,Policy::ExactBipartite,100000),Err(Error::RoleOverlap)));
    let b=Bank::prepare(&g,&p,10,Policy::Auto,100000).unwrap();
    assert!(!b.stats().endpoint_optimal);assert!(b.stats().matching.is_empty());
    assert!(p.iter().all(|a|b.stats().anchors.contains(&a.source)||b.stats().anchors.contains(&a.receiver)));
    assert!(b.stats().anchors.contains(&2),"self loop requires its endpoint");
    assert!(b.stats().response_rows<p.len(),"reverse requests share one reciprocal row");
    let e=[ev(0,0,1.),ev(1,1,2.),ev(2,2,-1.),ev(4,3,0.8)];
    direct_pairs(&g,&b,&e);
    for t in 0..10{eq(b.unit_value(0,t).unwrap(),b.unit_value(4,t).unwrap());}
    let q=[pair(0,1),pair(1,0)];
    let b=Bank::prepare(&g,&q,8,Policy::Auto,100000).unwrap();
    assert_eq!(b.stats().response_rows,1);assert_eq!(b.stats().solves,1);
    // Independent orientations read only their declared source.
    let got=b.query(&g,&[ev(0,0,1.)]).unwrap();
    assert!(got.iter().skip(1).step_by(2).all(|&x|x==0.));
    assert!(got.iter().step_by(2).any(|&x|x!=0.));
}
#[test]
fn finite_support_h_bound(){
    for beta in [0.,0.025]{
        let g=path(7,beta);let p=[pair(0,6)];
        let a=if beta==0.{6}else{3};
        let b=Bank::prepare(&g,&p,a,Policy::Auto,100000).unwrap();
        assert_eq!((b.stats().active_pairs,b.stats().solves,b.stats().stored_samples),(0,0,0));
        assert!(b.query(&g,&[ev(0,0,1.)]).unwrap().iter().all(|&x|x==0.));
        let b=Bank::prepare(&g,&p,a+1,Policy::Auto,100000).unwrap();
        assert_eq!((b.stats().active_pairs,b.stats().solves,b.stats().stored_samples),(1,1,1));
        assert_eq!(b.stats().omitted_requested_samples,a);
        assert_ne!(b.unit_value(0,a).unwrap(),0.);
        direct_pairs(&g,&b,&[ev(0,0,1.)]);
    }
    let g=Graph::new(4,&[(0,1,0.1),(2,3,0.1)],0.).unwrap();
    let p=[pair(0,3),pair(2,1)];let b=Bank::prepare(&g,&p,100,Policy::Auto,100000).unwrap();
    assert_eq!(b.stats().solves,0);assert_eq!(b.stats().active_pairs,0);assert!(b.stats().endpoint_optimal);
    assert!(b.query(&g,&[ev(0,0,f64::MAX)]).unwrap().iter().all(|&x|x==0.));
}
#[test]
fn contract_budget_and_extreme(){
    let g=path(4,0.);let p=[pair(0,1),pair(2,3)];
    let b=Bank::prepare(&g,&p,10,Policy::Auto,100000).unwrap();
    let exact=b.stats().logical_bytes;
    assert!(matches!(Bank::prepare(&g,&p,10,Policy::Auto,exact-1),Err(Error::BudgetExceeded)));
    assert_eq!(Bank::prepare(&g,&p,10,Policy::Auto,exact).unwrap().stats().logical_bytes,exact);
    assert!(matches!(Bank::prepare(&g,&[p[0],p[0]],10,Policy::Auto,100000),Err(Error::DuplicatePair)));
    assert!(matches!(Bank::prepare(&g,&[pair(4,1)],10,Policy::Auto,100000),Err(Error::InvalidContract)));
    assert!(matches!(Bank::prepare(&g,&p,0,Policy::Auto,100000),Err(Error::InvalidContract)));
    assert!(matches!(Bank::prepare(&g,&[],10,Policy::Auto,100000),Err(Error::InvalidContract)));
    assert_eq!(b.query(&path(4,0.),&[]).unwrap_err(),Error::StaleGraph);
    for x in [ev(1,0,1.),ev(0,10,1.),ev(0,0,f64::NAN),ev(0,0,f64::INFINITY)]{assert_eq!(b.query(&g,&[x]).unwrap_err(),Error::InvalidEvent);}
    assert_eq!(b.unit_value(2,0).unwrap_err(),Error::InvalidContract);assert_eq!(b.unit_value(0,10).unwrap_err(),Error::InvalidContract);
    let b=Bank::prepare(&g,&[pair(0,0)],3,Policy::Auto,100000).unwrap();
    assert_eq!(b.query(&g,&[ev(0,0,f64::MAX),ev(0,0,f64::MAX)]).unwrap_err(),Error::NonFinite);
}
#[test]
fn inexpensive_resource_rejections(){
    let g=Graph::new(65_536,&[],0.).unwrap();
    let p=(0..1000).map(|i|pair(i,10_000)).collect::<Vec<_>>();
    assert!(matches!(Bank::prepare(&g,&p,1,Policy::Auto,usize::MAX),Err(Error::SizeLimit)));
    let g=Graph::new(1000,&[],0.).unwrap();
    let p=(0..400).map(|i|pair(i,i)).collect::<Vec<_>>();
    assert!(matches!(Bank::prepare(&g,&p,1500,Policy::Sources,usize::MAX),Err(Error::SizeLimit)));
    let g=Graph::new(512,&[],0.).unwrap();let p=(1..512).map(|i|pair(0,i)).collect::<Vec<_>>();
    let b=Bank::prepare(&g,&p,1,Policy::Auto,usize::MAX).unwrap();
    assert!(matches!(b.query(&g,&vec![ev(0,0,0.);100000]),Err(Error::SizeLimit)));
}
struct Rng(u64);
impl Rng{fn p(&mut self,n:usize)->usize{self.0^=self.0<<13;self.0^=self.0>>7;self.0^=self.0<<17;(self.0%n as u64)as usize}}
fn brute(p:&[Pair],n:usize)->usize{
    (0usize..(1usize<<n)).filter(|&mask|p.iter().all(|x|mask>>x.source&1!=0||mask>>x.receiver&1!=0))
       .map(|mask|mask.count_ones()as usize).min().unwrap()
}
#[test]
fn bipartite_matching_cover_vs_exhaustive(){
    let mut rng=Rng(0x20261229_CAFE0080);let mut comparisons=0;
    for _ in 0..100{
        let nl=1+rng.p(4);let nr=1+rng.p(4);let n=nl+nr;let h=n+3;let beta=if rng.p(2)==0{0.}else{0.025};
        let g=path(n,beta);let mut p=Vec::new();
        for a in 0..nl{for b in nl..n{if rng.p(3)!=0{p.push(pair(a,b));}}}
        if p.is_empty(){p.push(pair(0,nl));}
        let b=Bank::prepare(&g,&p,h,Policy::ExactBipartite,100000).unwrap();
        let want=brute(&p,n);assert_eq!(b.stats().solves,want);
        assert!(b.stats().endpoint_optimal);assert_eq!(b.stats().anchors.len(),want);assert_eq!(b.stats().matching.len(),want);
        let mut used=vec![false;n];
        for x in &b.stats().matching{assert!(p.contains(x));assert!(!used[x.source]&&!used[x.receiver]);used[x.source]=true;used[x.receiver]=true;}
        assert!(p.iter().all(|x|b.stats().anchors.contains(&x.source)||b.stats().anchors.contains(&x.receiver)));
        let mut s=p.iter().map(|x|x.source).collect::<Vec<_>>();s.sort_unstable();s.dedup();
        let e=s.iter().enumerate().map(|(i,&s)|ev(s,i%h,(rng.p(9)as f64-4.)/2.)).collect::<Vec<_>>();
        direct_pairs(&g,&b,&e);comparisons+=2*p.len()*h;
    }
    println!("seed=0x20261229cafe0080 100 bipartite demands, exhaustive endpoint subsets, unit+query observations={comparisons}");
}
