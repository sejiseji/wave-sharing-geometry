use wsg_core::{Model,Prepared,Strategy};
use wsg_temporal_factor::*;
fn key(id:u32,version:u64)->Key{Key{id,version}}
fn use_(s:usize,key:Key,onset:usize,gain:f64)->Use{Use{source:s,key,onset,gain}}
fn model()->Model{Model::new(6,&[(0,1,0.12),(1,2,0.14),(2,3,0.08),(3,4,0.14),(4,5,0.12)],0.025).unwrap()}
fn core(m:&Model)->Prepared{m.prepare(&[0,5,2],&[4,1,5,0],30,&[vec![5,4,3,2,1,0]],Strategy::Composed,1000000,20).unwrap()}
fn eq(a:&[f64],b:&[f64]){assert_eq!(a.len(),b.len());for (i,(&x,&y)) in a.iter().zip(b).enumerate(){assert!(x.is_finite()&&y.is_finite()&&(x-y).abs()<1e-10,"at {i}: {x} != {y}");}}
#[test]
fn delayed_negative_independent_gains(){
    let m=model();let p=core(&m);let a=key(0,1);let b=key(0,2);
    let cat=Catalog::new(vec![Template::new(a,&[0.,0.,1.,-0.5,0.25]).unwrap(),Template::new(b,&[1.,0.3,-0.8]).unwrap()]).unwrap();
    let pairs=[Pair{source:5,key:a},Pair{source:0,key:a},Pair{source:2,key:b}];
    let t=Temporal::new(&m,&p,&cat,&pairs,100000).unwrap();
    let uses=[use_(5,a,0,0.4),use_(5,a,0,-0.7),use_(0,a,9,2.),use_(2,b,1,-1.3),use_(0,a,29,1.)];
    eq(&p.query(&m,&expand(&p,&cat,&uses).unwrap()).unwrap(),&t.query(&uses).unwrap());
    assert_eq!(t.stats().omitted_prefix_samples,2*2*4);
    assert!(t.stats().retained_capacity_bytes>=t.stats().logical_bytes);
    assert_eq!(t.query_workspace_bytes(uses.len()).unwrap(),30*4*8+uses.len()*2*std::mem::size_of::<usize>());
    let more=[use_(5,a,3,-2.1),use_(2,b,0,0.),use_(0,a,29,-0.4)];
    eq(&p.query(&m,&expand(&p,&cat,&more).unwrap()).unwrap(),&t.query(&more).unwrap());
}
#[test]
fn versions_and_unprepared_contract(){
    let m=model();let p=core(&m);let a=key(1,1);let b=key(1,2);
    let cat=Catalog::new(vec![Template::new(a,&[1.]).unwrap(),Template::new(b,&[-2.]).unwrap()]).unwrap();
    let pairs=[Pair{source:0,key:a}];let t=Temporal::new(&m,&p,&cat,&pairs,100000).unwrap();
    assert_eq!(t.query(&[use_(0,b,0,1.)]).unwrap_err(),Error::UnpreparedPair);
    assert_eq!(t.query(&[use_(0,key(1,3),0,1.)]).unwrap_err(),Error::UnknownTemplate);
    assert_eq!(t.query(&[use_(5,a,0,1.)]).unwrap_err(),Error::UnpreparedPair);
    assert_eq!(t.query(&[use_(1,a,0,1.)]).unwrap_err(),Error::InvalidUse);
    assert_eq!(t.query(&[use_(0,a,30,1.)]).unwrap_err(),Error::InvalidUse);
    assert_eq!(t.query(&[use_(0,a,0,f64::NAN)]).unwrap_err(),Error::InvalidUse);
    assert!(t.query(&[]).unwrap().iter().all(|&x|x==0.));
    assert!(matches!(Temporal::new(&model(),&p,&cat,&pairs,100000),Err(Error::Core(wsg_core::Error::StaleModel))));
    let d=m.prepare(&[0],&[1],30,&[],Strategy::Direct,0,1).unwrap();
    assert!(matches!(Temporal::new(&m,&d,&cat,&pairs,100000),Err(Error::UnsupportedCore)));
    let dup=[pairs[0],pairs[0]];
    assert!(matches!(Temporal::new(&m,&p,&cat,&dup,100000),Err(Error::DuplicatePair)));
    let cat2=Catalog::new(vec![Template::new(a,&[2.]).unwrap()]).unwrap();
    let t2=Temporal::new(&m,&p,&cat2,&pairs,100000).unwrap();
    let x=t.query(&[use_(0,a,0,1.)]).unwrap();let y=t2.query(&[use_(0,a,0,1.)]).unwrap();
    assert!(x.iter().zip(&y).any(|(&x,&y)|x!=y));
    // Catalog values are immutable inside each prepared object's borrow;
    // separate catalog with same labels cannot be substituted into t.
}
#[test]
fn zero_and_clipped_prefix(){
    let m=model();let p=core(&m);let a=key(0,1);let b=key(1,1);
    let cat=Catalog::new(vec![Template::new(a,&[0.,-0.,0.]).unwrap(),Template::new(b,&[0.,0.,0.,1.]).unwrap()]).unwrap();
    let t=Temporal::new(&m,&p,&cat,&[Pair{source:0,key:a},Pair{source:0,key:b}],100000).unwrap();
    assert_eq!(t.stats().nonzero_builds,1);
    let u=[use_(0,a,0,f64::MAX),use_(0,b,28,-1.)];
    assert!(expand(&p,&cat,&u).unwrap().is_empty());
    assert!(t.query(&u).unwrap().iter().all(|&x|x==0.));
    let d=Model::new(4,&[(0,1,0.1),(2,3,0.1)],0.).unwrap();
    let z=d.prepare(&[0],&[3],30,&[],Strategy::Zero,0,1).unwrap();
    let t=Temporal::new(&d,&z,&cat,&[Pair{source:0,key:b}],100000).unwrap();
    assert_eq!(t.stats().payload_bytes,0);
    assert_eq!(t.stats().nonzero_builds,0);
    assert!(t.query(&[use_(0,b,0,1.)]).unwrap().iter().all(|&x|x==0.));
}
#[test]
fn budget_envelope_and_validation(){
    let m=model();let p=core(&m);let a=key(1,1);
    assert!(matches!(Template::new(a,&[]),Err(Error::InvalidTemplate)));
    assert!(matches!(Template::new(a,&[1.,f64::INFINITY]),Err(Error::InvalidTemplate)));
    assert!(matches!(Catalog::new(vec![Template::new(a,&[1.]).unwrap(),Template::new(a,&[2.]).unwrap()]),Err(Error::DuplicateTemplate)));
    let cat=Catalog::new(vec![Template::new(a,&[2.,-1.]).unwrap()]).unwrap();
    let pairs=[Pair{source:0,key:a}];
    let t=Temporal::new(&m,&p,&cat,&pairs,100000).unwrap();
    let b=t.stats().logical_bytes;
    assert!(matches!(Temporal::new(&m,&p,&cat,&pairs,b-1),Err(Error::BudgetExceeded)));
    assert_eq!(Temporal::new(&m,&p,&cat,&pairs,b).unwrap().stats().logical_bytes,b);
    assert_eq!(expand(&p,&cat,&[use_(0,a,0,f64::MAX)]).unwrap_err(),Error::NonFinite);
    assert_eq!(t.query(&[use_(0,a,0,f64::MAX)]).unwrap_err(),Error::NonFinite);
}
#[test]
fn observed_overflow_after_gain_sum(){
    let m=model();let p=core(&m);let a=key(2,1);
    let cat=Catalog::new(vec![Template::new(a,&[1.]).unwrap()]).unwrap();
    let t=Temporal::new(&m,&p,&cat,&[Pair{source:0,key:a}],100000).unwrap();
    let u=[use_(0,a,0,f64::MAX),use_(0,a,0,f64::MAX)];
    assert!(p.query(&m,&expand(&p,&cat,&u).unwrap()).is_err());
    assert_eq!(t.query(&u).unwrap_err(),Error::NonFinite);
}
struct Rng(u64);
impl Rng{fn p(&mut self,n:usize)->usize{self.0^=self.0<<13;self.0^=self.0>>7;self.0^=self.0<<17;(self.0%n as u64)as usize}}
#[test]
fn randomized_composed_vs_expanded(){
    let m=model();let p=core(&m);let mut rng=Rng(0xC0FFEE20261229);
    let keys=[key(0,1),key(0,2),key(1,1)];
    let mut comparisons=0;
    for _ in 0..40{
        let cat=Catalog::new(keys.iter().map(|&k|{
            let l=1+rng.p(16);let mut a=vec![0.;l];let lead=rng.p(l);
            for x in &mut a[lead..]{*x=(rng.p(101)as f64-50.)/50.;}
            Template::new(k,&a).unwrap()
        }).collect()).unwrap();
        let pairs:Vec<_>=p.sources().iter().flat_map(|&s|keys.iter().map(move|&k|Pair{source:s,key:k})).collect();
        let t=Temporal::new(&m,&p,&cat,&pairs,100000).unwrap();
        for _ in 0..5{
            let u:Vec<_>=(0..9).map(|_|use_(p.sources()[rng.p(3)],keys[rng.p(3)],rng.p(30),(rng.p(101)as f64-50.)/25.)).collect();
            eq(&p.query(&m,&expand(&p,&cat,&u).unwrap()).unwrap(),&t.query(&u).unwrap());comparisons+=1;
        }
    }
    println!("fixed seed 0xC0FFEE20261229: {comparisons} normal-scale comparison queries");
}

#[test]
fn zero_sparse_long_template_expansion_is_bounded(){
    let m=Model::new(2,&[],0.).unwrap();let h=wsg_core::MAX_HORIZON;
    let p=m.prepare(&[0],&[1],h,&[],Strategy::Zero,0,1).unwrap();
    let a=key(3,1);let b=key(3,2);
    let mut sparse=vec![0.;h];sparse[h-1]=1.;
    let cat=Catalog::new(vec![Template::new(a,&vec![0.;h]).unwrap(),Template::new(b,&sparse).unwrap()]).unwrap();
    let u=vec![use_(0,a,0,1.);MAX_USES];
    assert!(expand(&p,&cat,&u).unwrap().is_empty());
    let u=vec![use_(0,b,1,1.);MAX_USES];
    assert!(expand(&p,&cat,&u).unwrap().is_empty());
    let u=vec![use_(0,b,0,1.);MAX_USES];
    let e=expand(&p,&cat,&u).unwrap();assert_eq!(e.len(),MAX_USES);assert!(e.iter().all(|x|x.delay==h-1));
    let t=Temporal::new(&m,&p,&cat,&[Pair{source:0,key:a},Pair{source:0,key:b}],10000).unwrap();
    assert!(t.query(&u).unwrap().iter().all(|&x|x==0.));
}
