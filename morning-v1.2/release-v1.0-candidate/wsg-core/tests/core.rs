use wsg_core::*;
fn ev(s:usize,d:usize,g:f64)->Event{Event{source:s,delay:d,gain:g}}
fn path(n:usize,w:f64)->Vec<(usize,usize,f64)>{(0..n-1).map(|i|(i,i+1,w)).collect()}
fn cycle(n:usize,w:f64)->Vec<(usize,usize,f64)>{(0..n).map(|i|(i,(i+1)%n,w)).collect()}
fn error(a:&[f64],b:&[f64])->f64{
    assert_eq!(a.len(),b.len());
    a.iter().zip(b).map(|(&x,&y)|{assert!(x.is_finite()&&y.is_finite());(x-y).abs()}).fold(0.,f64::max)
}
const METHODS:[Strategy;6]=[Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto];

#[test]
fn invalid_graph_and_stability(){
    assert_eq!(Model::new(0,&[],0.).unwrap_err(),Error::InvalidGraph);
    assert_eq!(Model::new(MAX_VERTICES+1,&[],0.).unwrap_err(),Error::SizeLimit);
    assert_eq!(Model::new(2,&[(0,0,0.1)],0.).unwrap_err(),Error::InvalidGraph);
    assert_eq!(Model::new(2,&[(0,2,0.1)],0.).unwrap_err(),Error::InvalidGraph);
    assert_eq!(Model::new(2,&[(0,1,0.1),(1,0,0.1)],0.).unwrap_err(),Error::DuplicateEdge);
    for w in [-0.,0.,-1.,f64::NAN,f64::INFINITY]{
        assert_eq!(Model::new(2,&[(0,1,w)],0.).unwrap_err(),Error::InvalidWeight);
    }
    for b in [-1.,f64::NAN,f64::INFINITY]{
        assert_eq!(Model::new(2,&[(0,1,0.1)],b).unwrap_err(),Error::InvalidBeta);
    }
    assert_eq!(Model::new(2,&[(0,1,2.)],0.).unwrap_err(),Error::Unstable);
    assert_eq!(Model::new(2,&[(0,1,1.)],0.5).unwrap_err(),Error::Unstable);
    assert_eq!(Model::new(2,&[(0,1,f64::MAX)],0.).unwrap_err(),Error::Unstable);
    let m=Model::new(4,&path(4,0.1),0.03).unwrap();
    assert!(m.cfl_bound()<4.&&m.cfl_bound()>0.);
    assert_eq!((m.vertex_count(),m.edge_count(),m.beta()),(4,3,0.03));
    // All-isolated graph has L=0 even at extreme finite beta.
    assert_eq!(Model::new(2,&[],f64::MAX).unwrap().cfl_bound(),0.);
}
#[test]
fn time_major_contract(){
    let m=Model::new(4,&path(4,0.1),0.).unwrap();
    let s=[2,0];let r=[0,2,1];let e=[ev(0,0,3.),ev(2,0,-1.),ev(0,0,0.5)];
    for st in METHODS{
        let p=m.prepare(&s,&r,1,&[],st,100000,30).unwrap();
        assert_eq!(p.query(&m,&e).unwrap(),vec![3.5,-1.,0.]);
        assert_eq!((p.sources(),p.receivers(),p.horizon()),(&s[..],&r[..],1));
    }
    assert_eq!(m.prepare(&s,&r,1,&[],Strategy::Zero,0,1).unwrap_err(),Error::ZeroNotCertified);
}
#[test]
fn group_closure_orbits_and_unequal_sets(){
    let n=8;let m=Model::new(n,&cycle(n,0.1),0.04).unwrap();
    let rot:Vec<_>=(0..n).map(|i|(i+1)%n).collect();
    let rev:Vec<_>=(0..n).map(|i|(n-i)%n).collect();
    let g=[rot,rev];let s=[0,3,1];let r=[2,4,0,7];let h=22;
    let e=[ev(1,0,-0.7),ev(0,3,0.4),ev(3,7,0.8),ev(0,3,0.2)];
    let d=m.direct(&s,&r,h,&e).unwrap();
    let mut pairs=[0;4];
    for (k,st) in [Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed].into_iter().enumerate(){
        let p=m.prepare(&s,&r,h,&g,st,1000000,10).unwrap();
        assert_eq!(p.stats().automorphism_group_size,16);
        assert!(error(&p.query(&m,&e).unwrap(),&d)<1e-10);
        pairs[k]=p.stats().representative_pairs;
    }
    assert_eq!(pairs[0],12);assert_eq!(pairs[1],12);assert!(pairs[2]<pairs[0]);assert_eq!(pairs[2],pairs[3]);
}
#[test]
fn invalid_automorphism_and_weighted_mirror(){
    let m=Model::new(5,&[(0,1,0.1),(1,2,0.15),(2,3,0.15),(3,4,0.1)],0.).unwrap();
    let valid=vec![4,3,2,1,0];let invalid=[vec![1,0,2,3,4],vec![0,0,2,3,4],vec![0,1,2,3,5],vec![0,1]];
    for p in invalid{assert_eq!(m.prepare(&[0],&[4],6,&[p],Strategy::Direct,0,1).unwrap_err(),Error::InvalidAutomorphism);}
    let p=m.prepare(&[0,4],&[0,4],8,&[valid],Strategy::Composed,100000,50).unwrap();
    assert_eq!(p.stats().automorphism_group_size,2);
    assert!(p.stats().representative_pairs<4);
    // Topology-only automorphism but edge weight differs.
    let w=Model::new(4,&[(0,1,0.1),(1,2,0.2),(2,3,0.3)],0.).unwrap();
    assert_eq!(w.prepare(&[0],&[3],8,&[vec![3,2,1,0]],Strategy::Composed,100000,10).unwrap_err(),Error::InvalidAutomorphism);
    // Reciprocal weighted graph still allows quotient without mirror.
    let p=w.prepare(&[0,3],&[0,3],8,&[],Strategy::Composed,100000,20).unwrap();
    assert_eq!(p.stats().representative_pairs,3);
}
#[test]
fn support_and_zero_boundary(){
    let edges=path(7,0.1);let e=[ev(0,0,1.)];
    for beta in [0.,0.05]{
        let m=Model::new(7,&edges,beta).unwrap();
        let a:usize=if beta==0.{6}else{3};
        let p=m.prepare(&[0],&[6],a,&[],Strategy::Zero,0,1).unwrap();
        assert!(p.query(&m,&e).unwrap().iter().all(|&x|x==0.));
        assert_eq!(m.prepare(&[0],&[6],a+1,&[],Strategy::Zero,0,1).unwrap_err(),Error::ZeroNotCertified);
        let d=m.direct(&[0],&[6],a+1,&e).unwrap();
        assert!(d[..a].iter().all(|&x|x==0.));assert_ne!(d[a],0.);
        for st in [Strategy::Support,Strategy::Composed]{
            let p=m.prepare(&[0],&[6],a+1,&[],st,10000,10).unwrap();
            assert_eq!(p.stats().omitted_samples,a);
            assert!(error(&p.query(&m,&e).unwrap(),&d)<1e-12);
        }
    }
    let disconnected=Model::new(6,&[(0,1,0.1),(1,2,0.1),(3,4,0.1)],0.05).unwrap();
    let p=disconnected.prepare(&[0,1],&[3,5],100,&[],Strategy::Auto,0,1).unwrap();
    assert_eq!(p.stats().strategy,Strategy::Zero);assert_eq!(p.stats().solves,0);
    assert!(p.query(&disconnected,&[ev(0,0,f64::MAX)]).unwrap().iter().all(|&x|x==0.));
    let q=disconnected.prepare(&[0,1],&[3,5],100,&[],Strategy::Composed,10000,10).unwrap();
    assert_eq!(q.stats().solves,0);assert_eq!(q.stats().cache_build_workspace_bytes_upper_bound,0);
    assert_eq!(disconnected.prepare(&[0,1],&[3,1],100,&[],Strategy::Zero,0,1).unwrap_err(),Error::ZeroNotCertified);
}
#[test]
fn budget_boundary_and_retained_stats(){
    let m=Model::new(10,&path(10,0.1),0.).unwrap();
    let s=[0,9,1,8];let r=[5,4];let h=20;
    let g=[(0..10).rev().collect()];
    let p=m.prepare(&s,&r,h,&g,Strategy::Composed,usize::MAX,20).unwrap();
    let z=p.stats().logical_bytes;assert!(z>0);assert!(p.stats().retained_capacity_bytes>=z);
    assert_eq!(m.prepare(&s,&r,h,&g,Strategy::Composed,z-1,20).unwrap_err(),Error::BudgetExceeded);
    assert_eq!(m.prepare(&s,&r,h,&g,Strategy::Composed,z,20).unwrap().stats().logical_bytes,z);
    assert_eq!(m.prepare(&s,&r,h,&g,Strategy::Auto,0,20).unwrap().stats().strategy,Strategy::Direct);
    assert_eq!(m.prepare(&s,&r,h,&g,Strategy::Auto,usize::MAX,1).unwrap().stats().strategy,Strategy::Direct);
    let all:Vec<_>=(0..10).collect();
    assert_eq!(m.prepare(&s,&all,h,&g,Strategy::Auto,usize::MAX,20).unwrap().stats().strategy,Strategy::Direct);
    assert_eq!(p.query_workspace_bytes(0).unwrap(),h*r.len()*8*2);
    assert!(p.stats().working_bytes_upper_bound>=p.query_workspace_bytes(0).unwrap());
}
#[test]
fn stale_and_input_rejections(){
    let edges=path(5,0.1);let m=Model::new(5,&edges,0.).unwrap();
    let s=[0,1];let r=[4,3];let p=m.prepare(&s,&r,8,&[],Strategy::Composed,100000,10).unwrap();
    assert!(p.query(&m.clone(),&[ev(0,0,1.)]).is_ok());
    assert_eq!(p.query(&Model::new(5,&edges,0.).unwrap(),&[ev(0,0,1.)]).unwrap_err(),Error::StaleModel);
    for e in [ev(2,0,1.),ev(0,8,1.),ev(0,0,f64::NAN),ev(0,0,-f64::INFINITY)]{
        assert_eq!(p.query(&m,&[e]).unwrap_err(),Error::InvalidEvent);
    }
    assert!(p.query(&m,&[]).unwrap().iter().all(|&x|x==0.));
    for (s,r,h,q) in [
        (vec![],vec![4],8,2),(vec![0],vec![],8,2),(vec![0,0],vec![4],8,2),
        (vec![0],vec![4,4],8,2),(vec![5],vec![4],8,2),(vec![0],vec![5],8,2),
        (vec![0],vec![4],0,2),(vec![0],vec![4],8,0)]{
        assert!(m.prepare(&s,&r,h,&[],Strategy::Direct,0,q).is_err());
    }
}
#[test]
fn finite_gain_overflow_and_strategy_limit(){
    let m=Model::new(3,&path(3,0.1),0.).unwrap();let s=[0];let r=[0];let h=3;
    let e=[ev(0,0,f64::MAX),ev(0,0,f64::MAX)];
    for st in [Strategy::Direct,Strategy::Dense,Strategy::Composed]{
        let p=m.prepare(&s,&r,h,&[],st,10000,10).unwrap();
        assert_eq!(p.query(&m,&e).unwrap_err(),Error::NonFiniteResponse);
    }
    // Finite extreme gain can overflow intermediates in Direct while
    // cached response only needs finite products at a particular receiver.
    let r=[1];let e=[ev(0,0,f64::MAX)];
    let c=m.prepare(&s,&r,h,&[],Strategy::Composed,10000,10).unwrap();
    let d=m.prepare(&s,&r,h,&[],Strategy::Direct,10000,10).unwrap();
    assert!(c.query(&m,&e).unwrap().iter().all(|x|x.is_finite()));
    assert_eq!(d.query(&m,&e).unwrap_err(),Error::NonFiniteResponse);
}
#[test]
fn combinatorial_limits_without_large_execution(){
    let big=Model::new(MAX_VERTICES,&[],0.).unwrap();
    assert_eq!(big.prepare(&[0],&[0],MAX_HORIZON,&[],Strategy::Direct,0,1).unwrap_err(),Error::SizeLimit);
    let many:Vec<_>=(0..1000).collect();
    assert_eq!(big.prepare(&many,&[0],1,&[],Strategy::Support,usize::MAX,10).unwrap_err(),Error::SizeLimit);
    let wide:Vec<_>=(0..1025).collect();
    assert_eq!(big.prepare(&[0],&wide,MAX_HORIZON,&[],Strategy::Direct,0,1).unwrap_err(),Error::SizeLimit);
    // Live source groups must charge all row visits even when most
    // samples have been omitted by their supports.
    let q=Model::new(1000,&[],0.).unwrap();let a:Vec<_>=(0..400).collect();
    assert_eq!(q.prepare(&a,&a,1100,&[],Strategy::Support,usize::MAX,10).unwrap_err(),Error::SizeLimit);
    // Auto's one-per-source t=0 workload estimate must itself be legal.
    assert_eq!(q.prepare(&a,&a,1100,&[],Strategy::Auto,usize::MAX,10).unwrap().stats().strategy,Strategy::Direct);
    let q=Model::new(1001,&[],0.).unwrap();let r:Vec<_>=(0..200).collect();
    let p=q.prepare(&[0],&r,10,&[],Strategy::Dense,usize::MAX,10).unwrap();
    let many=vec![ev(0,0,1.);60000];
    assert_eq!(p.query(&q,&many).unwrap_err(),Error::SizeLimit);
    // Exact group limit boundary with small ring; no wave solves.
    for n in [MAX_GROUP_SIZE,MAX_GROUP_SIZE+1]{
        let g=Model::new(n,&cycle(n,0.1),0.).unwrap();
        let generator:Vec<_>=(0..n).map(|i|(i+1)%n).collect();
        let p=g.prepare(&[0],&[1],1,&[generator],Strategy::Direct,0,1);
        if n==MAX_GROUP_SIZE{assert_eq!(p.unwrap().stats().automorphism_group_size,n)}else{assert_eq!(p.unwrap_err(),Error::GroupLimit)}
    }
    // 8 disjoint rings, order 128; cartesian 600x600 orbit visits exceed cap.
    let n=1024;let mut e=Vec::new();
    for k in 0..8{for i in 0..128{e.push((k*128+i,k*128+(i+1)%128,0.1));}}
    let m=Model::new(n,&e,0.).unwrap();
    let rot:Vec<_>=(0..n).map(|i|i/128*128+(i+1)%128).collect();
    let a:Vec<_>=(0..600).collect();let b:Vec<_>=(400..1000).collect();
    assert_eq!(m.prepare(&a,&b,2,&[rot],Strategy::Quotient,usize::MAX,10).unwrap_err(),Error::SizeLimit);
}
struct Rng(u64);
impl Rng{fn pick(&mut self,n:usize)->usize{self.0^=self.0<<13;self.0^=self.0>>7;self.0^=self.0<<17;(self.0%n as u64)as usize}}
// Independent small dense-matrix reference with explicit L multiplication.
// This intentionally differs in addition order from the sparse edge kernel.
fn dense_oracle(n:usize,edges:&[(usize,usize,f64)],b:f64,r:&[usize],h:usize,e:&[Event])->Vec<f64>{
    let mut l=vec![vec![0.;n];n];
    for &(i,j,w) in edges{l[i][j]+=w;l[j][i]+=w;l[i][i]-=w;l[j][j]-=w;}
    let matvec=|a:&[f64]|l.iter().map(|row|row.iter().zip(a).map(|(&x,&y)|x*y).sum::<f64>()).collect::<Vec<_>>();
    let mut old=vec![0.;n];let mut u=old.clone();let mut out=Vec::new();
    for t in 0..h{
        let a=matvec(&u);let bb=matvec(&a);
        let mut next:Vec<_>=(0..n).map(|i|2.*u[i]-old[i]+a[i]-b*bb[i]).collect();
        for ev in e.iter().filter(|e|e.delay==t){next[ev.source]+=ev.gain;}
        for &j in r{out.push(next[j]);}
        old=u;u=next;
    }out
}
#[test]
fn seeded_independent_dense_matrix_reference(){
    let seed=0x517AC0DE20261229;let mut g=Rng(seed);let mut max: f64=0.;
    let mut comparisons=0;
    for c in 0..40{
        let n=5+g.pick(10);let h=1+g.pick(25);let b=if c%3==0{0.}else{0.03};
        let mut edges=Vec::new();
        for i in 0..n{for j in i+1..n{if g.pick(5)==0{edges.push((i,j,(1+g.pick(4))as f64*0.02));}}}
        let m=Model::new(n,&edges,b).unwrap();
        let s=[n-1,0,n/2];let r=[n/2,n-2,0,n-1];
        let e:Vec<_>=(0..6).map(|_|ev(s[g.pick(3)],g.pick(h),(g.pick(401)as f64-200.)/100.)).collect();
        let oracle=dense_oracle(n,&edges,b,&r,h,&e);
        for st in METHODS{
            let p=m.prepare(&s,&r,h,&[],st,usize::MAX,10).unwrap();
            let out=p.query(&m,&e).unwrap();
            max=max.max(error(&oracle,&out));assert!(error(&oracle,&out)<1e-10,"case {c}, strategy {st:?}");
            comparisons+=1;
        }
    }
    println!("seed={seed:#x} cases=40 strategy comparisons={comparisons}, max abs error={max:e}");
}
