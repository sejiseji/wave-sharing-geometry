use wsg_core::*;
fn modes()->[Strategy;6]{[Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]}
fn ev(source:usize,delay:usize,gain:f64)->Event{Event{source,delay,gain}}
#[test]fn rejects_graph_boundaries(){
    assert_eq!(Model::new(0,&[],0.).unwrap_err(),Error::InvalidGraph);
    assert_eq!(Model::new(usize::MAX,&[],0.).unwrap_err(),Error::SizeLimit);
    assert_eq!(Model::new(2,&[(0,0,0.125)],0.).unwrap_err(),Error::InvalidGraph);
    assert_eq!(Model::new(2,&[(0,1,0.125),(1,0,0.125)],0.).unwrap_err(),Error::DuplicateEdge);
    for w in [0.,-0.,-0.125,f64::NAN,f64::INFINITY]{assert_eq!(Model::new(2,&[(0,1,w)],0.).unwrap_err(),Error::InvalidWeight);}
    for b in [-0.125,f64::NAN,f64::INFINITY]{assert_eq!(Model::new(2,&[(0,1,0.125)],b).unwrap_err(),Error::InvalidBeta);}
    for w in [2.,f64::MAX]{assert_eq!(Model::new(2,&[(0,1,w)],0.).unwrap_err(),Error::Unstable);}
    assert_eq!(Model::new(2,&[(0,1,0.25)],f64::MAX).unwrap_err(),Error::Unstable);
    // Positive subnormal edge remains an edge for support, even if tiny gain underflows.
    let m=Model::new(2,&[(0,1,f64::from_bits(1))],0.).unwrap();
    assert_eq!(m.prepare(&[0],&[1],2,&[],Strategy::Zero,0,1).unwrap_err(),Error::ZeroNotCertified);
}
#[test]fn generator_validation_applies_all_modes(){
    let m=Model::new(3,&[(0,1,0.125),(1,2,0.125f64.next_up())],0.).unwrap();
    for mode in modes().into_iter().chain([Strategy::Zero]){
      for bad in [vec![0,1],vec![0,1,usize::MAX],vec![0,1,1],vec![2,1,0]] {
        assert_eq!(m.prepare(&[0],&[2],1,&[bad],mode,4096,2).unwrap_err(),Error::InvalidAutomorphism);
      }
    }
    // A valid generator of order 129 is rejected by the stated closure limit.
    let n=MAX_GROUP_SIZE+1;let m=Model::new(n,&[],0.).unwrap();
    let rot=(0..n).map(|i|(i+1)%n).collect::<Vec<_>>();
    assert_eq!(m.prepare(&[0],&[1],1,&[rot],Strategy::Direct,0,1).unwrap_err(),Error::GroupLimit);
    // Duplicate valid identity is harmless, not counted as a distinct symmetry.
    let id=(0..n).collect::<Vec<_>>();
    let p=m.prepare(&[0],&[1],1,&[id.clone(),id],Strategy::Auto,0,1).unwrap();
    assert_eq!(p.stats().automorphism_group_size,1);
}
#[test]fn contract_and_stale_identity_across_modes(){
    let m=Model::new(2,&[(0,1,0.125)],0.).unwrap();
    let other=Model::new(2,&[(1,0,0.125)],0.).unwrap();
    let mut variants=modes().to_vec();variants.push(Strategy::Zero);
    for mode in variants{
        let h=if mode==Strategy::Zero{1}else{4};
        let p=m.prepare(&[0],&[1],h,&[],mode,4096,10).unwrap();
        assert_eq!(p.query(&other,&[]).unwrap_err(),Error::StaleModel);
        assert_eq!(p.query(&m.clone(),&[]).unwrap(),vec![0.;h]);
        for bad in [ev(1,0,1.),ev(usize::MAX,0,1.),ev(0,usize::MAX,1.),ev(0,h,1.),ev(0,0,f64::NAN),ev(0,0,f64::NEG_INFINITY)]{
            assert_eq!(p.query(&m,&[bad]).unwrap_err(),Error::InvalidEvent);
        }
        assert!(p.query(&m,&[ev(0,0,1.)]).unwrap().iter().all(|x|x.is_finite()));
    }
}
#[test]fn checked_configuration_without_large_allocations(){
    let m=Model::new(1025,&[],0.).unwrap();
    let full=(0..1025).collect::<Vec<_>>();
    for mode in modes(){
        assert_eq!(m.prepare(&[0],&[0],usize::MAX,&[],mode,usize::MAX,1).unwrap_err(),Error::SizeLimit);
        assert_eq!(m.prepare(&[0],&full,MAX_HORIZON,&[],mode,usize::MAX,1).unwrap_err(),Error::SizeLimit);
        assert_eq!(m.prepare(&[0],&[0],0,&[],mode,usize::MAX,1).unwrap_err(),Error::InvalidContract);
        assert_eq!(m.prepare(&[0],&[0],1,&[],mode,usize::MAX,0).unwrap_err(),Error::InvalidContract);
    }
    let p=m.prepare(&[0],&full[..1024],MAX_HORIZON,&[],Strategy::Direct,0,1).unwrap();
    // output logical count exactly at the hard cap; no query to allocate that output
    assert_eq!(p.query_workspace_bytes(0).unwrap(), MAX_OUTPUT_SAMPLES*8+1025*8*5);
    assert_eq!(p.query_workspace_bytes(MAX_EVENTS+1).unwrap_err(),Error::SizeLimit);
    assert_eq!(m.prepare(&full,&full,1,&[],Strategy::Composed,usize::MAX,2).unwrap_err(),Error::SizeLimit);
    let p=m.prepare(&[0],&[1],1,&[],Strategy::Auto,usize::MAX,usize::MAX).unwrap();
    assert_eq!(p.stats().strategy,Strategy::Zero);
}
#[test]fn exact_budget_and_workspace(){
    let m=Model::new(4,&[(0,1,0.125),(1,2,0.125)],0.).unwrap();
    let (s,r,h)=([0,2],[1,0,3],6);
    for mode in [Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=m.prepare(&s,&r,h,&[],mode,usize::MAX,10).unwrap();
        let b=p.stats().logical_bytes;
        assert!(b>0&&p.stats().retained_capacity_bytes>b);
        assert_eq!(p.query_workspace_bytes(2).unwrap(),h*r.len()*8*2);
        assert_eq!(p.stats().cache_build_workspace_bytes_upper_bound,4*8*5);
        assert!(m.prepare(&s,&r,h,&[],mode,b,10).is_ok());
        assert!(m.prepare(&s,&r,h,&[],mode,b+1,10).is_ok());
        assert_eq!(m.prepare(&s,&r,h,&[],mode,b-1,10).unwrap_err(),Error::BudgetExceeded);
    }
    let p=m.prepare(&s,&r,h,&[],Strategy::Direct,0,1).unwrap();
    assert_eq!(p.stats().logical_bytes,0);
    assert!(p.stats().retained_capacity_bytes>0);
    assert_eq!(p.query_workspace_bytes(2).unwrap(),h*r.len()*8+4*8*5+2*std::mem::size_of::<usize>());
}
#[test]fn extreme_gain_contract_and_recovery(){
    let m=Model::new(2,&[(0,1,0.125)],0.).unwrap();
    let expected=[0.,0.125,0.46875];
    for mode in modes(){
        let p=m.prepare(&[0],&[1],3,&[],mode,4096,10).unwrap();
        let got=p.query(&m,&[ev(0,0,1.)]).unwrap();
        assert_eq!(got,expected);
        let extreme=p.query(&m,&[ev(0,0,f64::MAX)]);
        if let Ok(v)=&extreme { assert!(v.iter().all(|x|x.is_finite())); }
        println!("{:?} selected {:?} extreme result {:?}",mode,p.stats().strategy,extreme);
        assert_eq!(p.query(&m,&[ev(0,0,1.)]).unwrap(),expected);
        let on_source=m.prepare(&[0],&[0],2,&[],mode,4096,10).unwrap();
        assert_eq!(on_source.query(&m,&[ev(0,0,f64::MAX),ev(0,0,f64::MAX)]).unwrap_err(),Error::NonFiniteResponse);
    }
    let z=m.prepare(&[0],&[1],1,&[],Strategy::Zero,0,2).unwrap();
    assert_eq!(z.query(&m,&[ev(0,0,f64::MAX),ev(0,0,f64::MAX)]).unwrap(),vec![0.]);
}

#[test]fn combinatorial_work_limits_without_large_calculation(){
    // ~1 million graph bytes; no call may actually perform the oversized solve.
    let big=Model::new(MAX_VERTICES,&[],0.).unwrap();
    assert_eq!(big.prepare(&[0],&[0],MAX_HORIZON,&[],Strategy::Direct,0,1).unwrap_err(),Error::SizeLimit);
    assert_eq!(big.direct(&[0],&[0],MAX_HORIZON,&[]).unwrap_err(),Error::SizeLimit);
    assert_eq!(big.prepare(&[0],&[0],MAX_HORIZON,&[],Strategy::Dense,usize::MAX,10).unwrap_err(),Error::SizeLimit);
    assert_eq!(big.prepare(&[0],&[0],MAX_HORIZON,&[],Strategy::Auto,usize::MAX,1).unwrap_err(),Error::SizeLimit);
    // Certified zero needs no time stepping despite the direct limit.
    let z=big.prepare(&[0],&[1],MAX_HORIZON,&[],Strategy::Auto,0,1).unwrap();
    assert_eq!(z.stats().strategy,Strategy::Zero);
    let many=(0..1000).collect::<Vec<_>>();
    assert_eq!(big.prepare(&many,&[0],2,&[],Strategy::Support,usize::MAX,2).unwrap_err(),Error::SizeLimit);
    // 1024-vertex rotation by 16 has order 64. 708²×64 > 32M orbit visits.
    let sym=Model::new(1024,&[],0.).unwrap();
    let p=(0..1024).map(|i|(i+16)%1024).collect::<Vec<_>>();
    let pts=(0..708).collect::<Vec<_>>();
    assert_eq!(sym.prepare(&pts,&pts,1,&[p],Strategy::Quotient,usize::MAX,2).unwrap_err(),Error::SizeLimit);
    // Query terms exceed cap, but test itself touches only ~2.4MB of events.
    let m=Model::new(1,&[],0.).unwrap();
    let c=m.prepare(&[0],&[0],1000,&[],Strategy::Dense,usize::MAX,10).unwrap();
    let e=vec![ev(0,0,0.);100_001];
    assert_eq!(c.query(&m,&e).unwrap_err(),Error::SizeLimit);
    assert_eq!(c.query(&m,&[ev(0,999,1.)]).unwrap()[999],1.);
    // Delay reduces the bound exactly; same event count but only one remaining sample.
    let late=vec![ev(0,999,0.);100_001];
    assert_eq!(c.query(&m,&late).unwrap(),vec![0.;1000]);
}

#[test]fn suffix_row_scan_limit_and_auto_query_model(){
    let m=Model::new(1000,&[],0.).unwrap();
    let points=(0..400).collect::<Vec<_>>();
    // Solver units 880M, numeric sample stores only 440k,
    // but live-group row visits 176M: combined work exceeds cap.
    assert_eq!(m.prepare(&points,&points,1100,&[],Strategy::Support,usize::MAX,2).unwrap_err(),Error::SizeLimit);
    // Auto's declared workload assumes one zero-delay impulse/source.
    // 400*400*1000 = 160M query terms, even if actual suffixes are sparse;
    // at that input contract Auto must fall back to Direct.
    let p=m.prepare(&points,&points,1000,&[],Strategy::Auto,usize::MAX,usize::MAX).unwrap();
    assert_eq!(p.stats().strategy,Strategy::Direct);
}
