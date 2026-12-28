use wsg_adaptive_api::*;
fn model()->FloatModel{FloatModel::new(Version(9),3,&[(0,1,0.125),(1,2,0.125)],0.).unwrap()}
fn spec()->ObservationSpec{ObservationSpec::new(&[0,1],&[2,0],5).unwrap()}
fn base<'a>(m:&'a FloatModel,c:&FloatContract,mode:FloatStrategy)->FloatPlan<'a>{
 FloatPlan::prepare(m,c,mode,LogicalBudget(usize::MAX),8,&[]).unwrap()
}
#[test]
fn float_empirical_never_certifies_and_rejects_stale(){
 let m=model();let other=model();let c=m.contract(spec()).unwrap();let stale=other.contract(spec()).unwrap();
 let p=base(&m,&c,FloatStrategy::Composed);
 assert!(FloatPlan::prepare(&other,&c,FloatStrategy::Direct,LogicalBudget(0),1,&[]).is_err());
 assert!(FloatPlan::prepare(&m,&c,FloatStrategy::Direct,LogicalBudget(0),0,&[]).is_err());
 assert!(FloatPlan::prepare(&m,&c,FloatStrategy::Composed,LogicalBudget(0),1,&[]).is_err());
 assert!(p.query(&stale,&[]).is_err());
 let reordered=m.contract(ObservationSpec::new(&[0,1],&[0,2],5).unwrap()).unwrap();
 assert!(p.query(&reordered,&[]).is_err());
 assert!(FloatEvent::new(0,0,f64::NAN).is_err());assert!(FloatEvent::new(0,0,f64::INFINITY).is_err());
 assert!(p.query(&c,&[FloatEvent::new(2,0,1.).unwrap()]).is_err());
 assert!(p.query(&c,&[FloatEvent::new(0,5,1.).unwrap()]).is_err());
 let e=[FloatEvent::new(0,0,2.).unwrap()];
 let x=p.query(&c,&e).unwrap();
 assert_eq!(x.evidence,FloatEvidence::FiniteOnly);
 assert_eq!(&x.values[..4],&[0.,2.,0.,3.75]);
 let y=p.query_compared(&c,&e,1e-12).unwrap();
 assert!(matches!(y.evidence,FloatEvidence::EmpiricalAgainstDirect{compared_values:10,..}));
 for tol in [f64::NAN,f64::INFINITY,-1.]{assert!(p.query_compared(&c,&e,tol).is_err());}
 assert!(p.query(&c,&[FloatEvent::new(0,0,f64::MAX).unwrap()]).is_err());
}
#[test]
fn temporal_catalog_identity_pair_budget_and_empirical(){
 let m=model();let c=m.contract(spec()).unwrap();
 let p=base(&m,&c,FloatStrategy::Composed);
 let key=TemplateKey{id:1,version:2};let wrongkey=TemplateKey{id:1,version:3};
 let cat=TemporalCatalog::new(Version(1),vec![TemplateInput{key,samples:vec![0.,1.,-0.5]}]).unwrap();
 let other=TemporalCatalog::new(Version(1),vec![TemplateInput{key,samples:vec![0.,1.,-0.5]}]).unwrap();
 assert_ne!(cat.stamp(),other.stamp());
 assert!(TemporalCatalog::new(Version(1),vec![TemplateInput{key,samples:vec![f64::NAN]}]).is_err());
 assert!(TemporalCatalog::new(Version(1),vec![TemplateInput{key,samples:vec![1.]},TemplateInput{key,samples:vec![2.]}]).is_err());
 assert!(p.temporal_contract(&cat,&[(2,key)]).is_err());
 assert!(p.temporal_contract(&cat,&[(0,wrongkey)]).is_err());
 assert!(p.temporal_contract(&cat,&[(0,key),(0,key)]).is_err());
 let tc=p.temporal_contract(&cat,&[(0,key)]).unwrap();
 let stale=p.temporal_contract(&other,&[(0,key)]).unwrap();
 assert!(TemporalPlan::prepare(&p,&other,&tc,LogicalBudget(usize::MAX)).is_err());
 assert!(TemporalPlan::prepare(&p,&cat,&tc,LogicalBudget(0)).is_err());
 let t=TemporalPlan::prepare(&p,&cat,&tc,LogicalBudget(usize::MAX)).unwrap();
 assert!(t.query(&stale,&[]).is_err());
 assert!(t.query(&tc,&[TemporalUse::new(1,key,0,1.).unwrap()]).is_err());
 assert!(t.query(&tc,&[TemporalUse::new(0,wrongkey,0,1.).unwrap()]).is_err());
 assert!(t.query(&tc,&[TemporalUse::new(0,key,5,1.).unwrap()]).is_err());
 assert!(TemporalUse::new(0,key,0,f64::NAN).is_err());
 let u=[TemporalUse::new(0,key,1,2.).unwrap()];
 let y=t.query(&tc,&u).unwrap();
 let direct=p.query(&c,&[FloatEvent::new(0,2,2.).unwrap(),FloatEvent::new(0,3,-1.).unwrap()]).unwrap();
 assert_eq!(y.values,direct.values);
 assert_eq!(y.evidence,FloatEvidence::FiniteOnly);
 assert!(matches!(t.query_compared(&tc,&u,0.).unwrap().evidence,FloatEvidence::EmpiricalAgainstDirect{compared_values:10,..}));
 let m2=model();let c2=m2.contract(spec()).unwrap();let p2=base(&m2,&c2,FloatStrategy::Composed);
 assert!(TemporalPlan::prepare(&p2,&cat,&tc,LogicalBudget(usize::MAX)).is_err());
 let direct_base=base(&m,&c,FloatStrategy::Direct);
 assert!(TemporalPlan::prepare(&direct_base,&cat,&tc,LogicalBudget(usize::MAX)).is_err());
}
#[test]
fn advisory_rejects_mismatched_domain_unknown_peak_and_duplicates(){
 let e=[
  CandidateEstimate{mode:Candidate::ExactBank,estimated_batch_ns:1,estimated_peak_bytes:None},
  CandidateEstimate{mode:Candidate::ExactDirect,estimated_batch_ns:3,estimated_peak_bytes:Some(8)},
  CandidateEstimate{mode:Candidate::ExactSupport,estimated_batch_ns:3,estimated_peak_bytes:Some(8)},
  CandidateEstimate{mode:Candidate::PublicCQWS,estimated_batch_ns:0,estimated_peak_bytes:Some(0)},
 ];
 let a=rank_advisory(NumericContract::ExactDyadic,&e,Some(8)).unwrap();
 assert_eq!(a.ranked,vec![Candidate::ExactDirect,Candidate::ExactSupport]);
 assert_eq!((a.excluded_domain,a.excluded_peak),(1,1));
 let b=rank_advisory(NumericContract::ExactDyadic,&e,None).unwrap();
 assert_eq!(b.ranked[0],Candidate::ExactBank);
 let z=rank_advisory(NumericContract::ExactDyadic,&e,Some(0)).unwrap();assert!(z.ranked.is_empty());
 assert!(rank_advisory(NumericContract::CertifiedFloat,&e,None).is_err());
 assert!(rank_advisory(NumericContract::ExactDyadic,&[e[0],e[0]],None).is_err());
}
