use wsg_core::{Model,Strategy,Event};
use wsg_temporal_factor as tf;
use tf::{Catalog,Template,Temporal,Key,Pair,Use,Error};
fn key(id:u32,v:u64)->Key{Key{id,version:v}}
fn pair(s:usize,k:Key)->Pair{Pair{source:s,key:k}}
fn us(s:usize,k:Key,d:usize,g:f64)->Use{Use{source:s,key:k,onset:d,gain:g}}
fn equal(a:&[f64],b:&[f64]){
    assert_eq!(a.len(),b.len());
    for (i,(&a,&b)) in a.iter().zip(b).enumerate(){assert!(a.is_finite()&&b.is_finite()&&(a-b).abs()<=1e-13+1e-13*b.abs(),"index {i}: {a} != {b}");}
}
#[test]fn isolated_exact_horizon_prefix_contract(){
    let m=Model::new(3,&[],0.).unwrap();let h=8;
    let a=key(u32::MAX,u64::MAX);let b=key(42,1);let c=key(42,2);
    let aa=[0.,-0.,0.,0.5,-0.25,0.,0.,0.125];let bb=[0.,-0.,0.,0.];let cc=[0.,0.,0.,-0.5,0.25,0.,0.,0.125];
    let cat=Catalog::new(vec![Template::new(c,&cc).unwrap(),Template::new(a,&aa).unwrap(),Template::new(b,&bb).unwrap()]).unwrap();
    let pairs=[pair(1,b),pair(2,a),pair(0,a),pair(0,c)];
    let samples=[us(0,a,0,2.),us(0,a,4,-1.),us(0,a,5,3.),us(2,a,0,-2.),us(0,c,0,0.5),us(0,c,7,-5.),us(1,b,0,f64::MAX)];
    let r=[2,0,1];
    // Independent exact isolated response K(s,r,t) = [s=r]*(t+1).
    let mut expected=vec![0.;h*r.len()];
    let coeff=|k:Key|->&[f64]{if k==a{&aa}else if k==b{&bb}else{&cc}};
    for u in samples{for (i,&v) in coeff(u.key).iter().enumerate(){
        let d=u.onset+i;if d>=h||v==0.{continue}
        for t in d..h{for (j,&rr) in r.iter().enumerate(){
            if u.source==rr{expected[t*r.len()+j]+=u.gain*v*((t-d+1)as f64);}
        }}
    }}
    for mode in [Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=m.prepare(&[0,1,2],&r,h,&[],mode,8192,10).unwrap();
        let q=Temporal::new(&m,&p,&cat,&pairs,8192).unwrap();
        equal(&q.query(&samples).unwrap(),&expected);
        assert_eq!(q.stats().nonzero_builds,3);
        assert_eq!(q.stats().omitted_prefix_samples,(3*3+h)*r.len());
        assert_eq!(q.stats().payload_bytes,3*(h-3)*r.len()*8);
        // start+prefix exactly equal to H must be clipped, not read past storage.
        assert_eq!(q.query(&[us(0,a,h-3,1.)]).unwrap(),vec![0.;h*r.len()]);
        let last=q.query(&[us(0,a,h-4,1.)]).unwrap();
        assert_eq!(last[h*r.len()-2],0.5);
        assert_eq!(last.iter().filter(|&&x|x!=0.).count(),1);
        for d in [h,usize::MAX]{assert_eq!(q.query(&[us(0,a,d,0.)]).unwrap_err(),Error::InvalidUse);}
        assert_eq!(q.query(&[us(1,a,0,0.)]).unwrap_err(),Error::UnpreparedPair);
        let budget=q.stats().logical_bytes;
        assert!(matches!(Temporal::new(&m,&p,&cat,&pairs,budget-1),Err(Error::BudgetExceeded)));
        assert_eq!(Temporal::new(&m,&p,&cat,&pairs,budget).unwrap().stats().logical_bytes,budget);
        assert_eq!(Temporal::new(&m,&p,&cat,&pairs,budget+1).unwrap().stats().logical_bytes,budget);
    }
}
#[test]fn h1_and_full_catalog_horizon_contract(){
    let m=Model::new(1,&[],0.).unwrap();
    let p=m.prepare(&[0],&[0],1,&[],Strategy::Dense,4096,2).unwrap();
    let a=key(1,0);let b=key(1,1);
    let c=Catalog::new(vec![Template::new(a,&[0.25]).unwrap()]).unwrap();
    let q=Temporal::new(&m,&p,&c,&[pair(0,a)],4096).unwrap();
    assert_eq!(q.query(&[us(0,a,0,-2.),us(0,a,0,1.)]).unwrap(),vec![-0.25]);
    assert_eq!(q.query(&[]).unwrap(),vec![0.]);
    let c2=Catalog::new(vec![Template::new(a,&[0.25]).unwrap(),Template::new(b,&[1.,0.]).unwrap()]).unwrap();
    assert!(matches!(Temporal::new(&m,&p,&c2,&[pair(0,a)],4096),Err(Error::InvalidTemplate)));
    assert_eq!(tf::expand(&p,&c2,&[]).unwrap_err(),Error::InvalidTemplate);
}
#[test]fn spatial_temporal_support_and_independent_dyadic_reference(){
    let m=Model::new(3,&[(0,1,0.125)],0.).unwrap();let h=10;
    let p=m.prepare(&[1,0],&[1,2,0],h,&[],Strategy::Composed,8192,10).unwrap();
    let a=key(1,1);let b=key(1,2);let ta=[0.,0.,0.5,-0.25,0.125];let tb=[0.,0.,-0.5,0.25,0.125];
    let c=Catalog::new(vec![Template::new(a,&ta).unwrap(),Template::new(b,&tb).unwrap()]).unwrap();
    let q=Temporal::new(&m,&p,&c,&[pair(0,a),pair(1,a),pair(0,b)],8192).unwrap();
    // Receivers include disconnected point 2; mathematical pair-specific support
    // could drop more than a=2. Implementation deliberately stores a full slab.
    assert_eq!(q.stats().omitted_prefix_samples,3*2*3);
    let arrival=q.query(&[us(0,a,1,1.)]).unwrap();
    for t in 0..4{assert_eq!(arrival[t*3],0.);}
    assert_eq!(arrival[4*3],0.0625);
    assert!(arrival.chunks_exact(3).all(|a|a[1]==0.));
    let uses=[us(0,a,1,1.),us(1,a,0,-0.5),us(0,b,3,2.),us(0,a,8,-2.)];
    // Independent direct finite recurrence on a two-vertex dyadic model
    // and one disconnected vertex. No use of wsg_core::query or expand.
    let mut drv=[[0.;3];10];
    for u in uses{
        let t=if u.key==a{&ta}else{&tb};
        for (i,&x) in t.iter().enumerate(){if u.onset+i<h{drv[u.onset+i][u.source]+=x*u.gain;}}
    }
    let mut old=[0.;3];let mut cur=[0.;3];let mut want=Vec::new();
    for f in drv{
        let v=[1.875*cur[0]+0.125*cur[1]-old[0]+f[0],0.125*cur[0]+1.875*cur[1]-old[1]+f[1],2.*cur[2]-old[2]+f[2]];
        want.extend([v[1],v[2],v[0]]);old=cur;cur=v;
    }
    equal(&q.query(&uses).unwrap(),&want);
}
#[test]fn cache_identity_and_version_separation(){
    let m=Model::new(1,&[],0.).unwrap();
    let p=m.prepare(&[0],&[0],4,&[],Strategy::Composed,4096,4).unwrap();
    let a=key(1,1);let b=key(1,2);
    let ca=Catalog::new(vec![Template::new(a,&[0.,1.,0.]).unwrap(),Template::new(b,&[0.,1.,0.]).unwrap()]).unwrap();
    let cb=Catalog::new(vec![Template::new(a,&[0.,1.,1.]).unwrap()]).unwrap();
    let qa=Temporal::new(&m,&p,&ca,&[pair(0,a),pair(0,b)],4096).unwrap();
    let qb=Temporal::new(&m,&p,&cb,&[pair(0,a)],4096).unwrap();
    assert_eq!(qa.stats().bundles,2);
    assert_eq!(qb.stats().bundles,1);
    assert_eq!(qa.query(&[us(0,a,0,1.)]).unwrap(),vec![0.,1.,2.,3.]);
    assert_eq!(qb.query(&[us(0,a,0,1.)]).unwrap(),vec![0.,1.,3.,5.]);
    assert_eq!(qb.query(&[us(0,b,0,1.)]).unwrap_err(),Error::UnknownTemplate);
    assert_eq!(qa.query(&[us(0,a,0,1.),us(0,b,0,-1.)]).unwrap(),vec![0.;4]);
    assert!(matches!(Temporal::new(&m,&p,&ca,&[pair(0,a),pair(0,a)],4096),Err(Error::DuplicatePair)));
    let same_content_new_model=Model::new(1,&[],0.).unwrap();
    assert!(matches!(Temporal::new(&same_content_new_model,&p,&ca,&[pair(0,a)],4096),Err(Error::Core(wsg_core::Error::StaleModel))));
    assert!(Temporal::new(&m.clone(),&p,&ca,&[pair(0,a)],4096).is_ok());
}
#[test]fn finite_extremes_can_reverse_acceptance_both_ways(){
    let m=Model::new(1,&[],0.).unwrap();let h=3;
    let p=m.prepare(&[0],&[0],h,&[],Strategy::Dense,4096,2).unwrap();
    let a=key(1,1);
    let cat=Catalog::new(vec![Template::new(a,&[1.,-2.,1.]).unwrap()]).unwrap();
    let t=Temporal::new(&m,&p,&cat,&[pair(0,a)],4096).unwrap();
    let u=[us(0,a,0,f64::MAX/2.)];
    // Cancellation within the unit template beforehand avoids overflow,
    // but expanded per-pulse arithmetic produces non-finite intermediate terms.
    let normal=p.query(&m,&tf::expand(&p,&cat,&u).unwrap());
    let shared=t.query(&u);
    println!("extreme aggregated template: ordinary={normal:?}, temporal={shared:?}");
    assert!(normal.is_err());
    assert_eq!(shared.unwrap(),vec![f64::MAX/2.,0.,0.]);
    // Reverse direction: large unit-template response cannot be prepared,
    // even though a scaled ordinary event is safe.
    let cat2=Catalog::new(vec![Template::new(a,&[f64::MAX]).unwrap()]).unwrap();
    let scaled=[us(0,a,0,0.25)];
    let normal=p.query(&m,&tf::expand(&p,&cat2,&scaled).unwrap()).unwrap();
    assert!(normal.iter().all(|x|x.is_finite()));
    assert!(matches!(Temporal::new(&m,&p,&cat2,&[pair(0,a)],4096),Err(Error::Core(wsg_core::Error::NonFiniteResponse))));
    println!("scaled extreme ordinary accepted: {normal:?}; unit-template preparation rejected");
    // A magnitude envelope covers even an unreachable (clipped) coefficient.
    let cat3=Catalog::new(vec![Template::new(a,&[0.,0.,2.]).unwrap()]).unwrap();
    let t3=Temporal::new(&m,&p,&cat3,&[pair(0,a)],4096).unwrap();
    let u=[us(0,a,2,f64::MAX)];
    assert_eq!(tf::expand(&p,&cat3,&u).unwrap_err(),Error::NonFinite);
    assert_eq!(t3.query(&u).unwrap_err(),Error::NonFinite);
    // Successful recovery after error.
    assert!(t3.query(&[us(0,a,2,1.)]).unwrap().iter().all(|&v|v==0.));
}
#[test]fn actual_prepared_storage_and_lookup_workspace(){
    let m=Model::new(2,&[],0.).unwrap();let p=m.prepare(&[0],&[0,1],5,&[],Strategy::Dense,4096,2).unwrap();
    let a=key(1,1);let b=key(1,2);let cat=Catalog::new(vec![Template::new(a,&[0.,0.,1.]).unwrap(),Template::new(b,&[0.;5]).unwrap()]).unwrap();
    let t=Temporal::new(&m,&p,&cat,&[pair(0,a),pair(0,b)],4096).unwrap();
    // a=2 retained both receivers for 3 times; b all zero retains no payload.
    assert_eq!(t.stats().payload_bytes,3*2*8);
    let meta=std::mem::size_of::<Pair>()+std::mem::size_of::<usize>();
    assert_eq!(t.stats().logical_bytes,48+2*meta);
    assert!(t.stats().retained_capacity_bytes>=t.stats().logical_bytes);
    assert_eq!(t.stats().output_bytes,5*2*8);
    assert_eq!(t.query_workspace_bytes(3).unwrap(),80+3*2*std::mem::size_of::<usize>());
    assert_eq!(t.query_workspace_bytes(tf::MAX_USES+1).unwrap_err(),Error::SizeLimit);
    assert!(t.stats().build_query_array_bytes_upper_bound>=p.query_workspace_bytes(1).unwrap()+std::mem::size_of::<Event>());
}

#[test]fn resource_caps_and_sparse_max_horizon(){
    let h=wsg_core::MAX_HORIZON;
    // Many declared sources, deliberately reverse caller order. No simulation
    // needed for the certified disconnected observer; query path checks lookup.
    let m=Model::new(4096,&[],0.).unwrap();
    let src=(0..4095).rev().collect::<Vec<_>>();
    let z=m.prepare(&src,&[4095],h,&[],Strategy::Zero,0,1).unwrap();
    let a=key(3,1);let b=key(3,2);
    let mut sparse=vec![0.;h];sparse[h-1]=0.125;
    let cat=Catalog::new(vec![Template::new(a,&vec![0.;h]).unwrap(),Template::new(b,&sparse).unwrap()]).unwrap();
    let mut uses=(0..tf::MAX_USES).map(|i|us(4094,b,i%2,1.)).collect::<Vec<_>>();
    let e=tf::expand(&z,&cat,&uses).unwrap();assert_eq!(e.len(),tf::MAX_USES/2);
    assert!(e.iter().all(|e|e.source==4094&&e.delay==h-1&&e.gain==0.125));
    let q=Temporal::new(&m,&z,&cat,&[pair(4094,a),pair(4094,b)],4096).unwrap();
    assert_eq!(q.stats().payload_bytes,0);
    assert!(q.stats().retained_capacity_bytes>=src.len()*std::mem::size_of::<usize>());
    assert!(q.query(&uses).unwrap().iter().all(|&v|v==0.));
    uses.push(us(4094,a,0,1.));
    assert_eq!(q.query(&uses).unwrap_err(),Error::SizeLimit);
    assert_eq!(tf::expand(&z,&cat,&uses).unwrap_err(),Error::SizeLimit);
    // Prevent massive template build or event materialization via checked caps.
    let m=Model::new(1,&[],0.).unwrap();
    let p=m.prepare(&[0],&[0],h,&[],Strategy::Dense,1<<20,2).unwrap();
    let dense=Catalog::new(vec![Template::new(a,&vec![1.;h]).unwrap()]).unwrap();
    assert!(matches!(Temporal::new(&m,&p,&dense,&[pair(0,a)],usize::MAX),Err(Error::SizeLimit)));
    let too_many=wsg_core::MAX_EVENTS/h+1;
    assert_eq!(tf::expand(&p,&dense,&vec![us(0,a,0,1.);too_many]).unwrap_err(),Error::SizeLimit);
    let c=Catalog::new(vec![Template::new(a,&[1.]).unwrap()]).unwrap();
    let q=Temporal::new(&m,&p,&c,&[pair(0,a)],1<<20).unwrap();
    let too_many=(tf::MAX_QUERY_TERMS/(h as u128)+1) as usize;
    assert_eq!(q.query(&vec![us(0,a,0,1.);too_many]).unwrap_err(),Error::SizeLimit);
    let late=q.query(&vec![us(0,a,h-1,1.);too_many]).unwrap();
    assert_eq!(late[h-1],too_many as f64);
    assert!(late[..h-1].iter().all(|&v|v==0.));
}
