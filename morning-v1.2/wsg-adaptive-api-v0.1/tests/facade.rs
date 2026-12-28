use wsg_adaptive_api::*;
fn em(v:u64)->ExactModel{ExactModel::ring(Version(v),32,2,&[(0,9,1)],&[]).unwrap()}
fn spec()->ObservationSpec{ObservationSpec::new(&[0,2,9],&[9,0,15],12).unwrap()}
fn de()->Vec<DyadicEvent>{vec![DyadicEvent::new(0,0,256).unwrap(),DyadicEvent::new(9,3,-128).unwrap(),DyadicEvent::new(2,7,1024).unwrap()]}
#[test]fn exact_methods_order_and_support_zero(){
 let a=em(1);let c=a.contract(spec()).unwrap();let e=de();
 let p=ExactPlan::prepare(&a,&c,ExactMethod::Direct,LogicalBudget(0),None).unwrap();
 let truth=p.query(&c,&e).unwrap();assert_eq!(truth.values.len(),36);
 assert_eq!(truth.values[0].numerator(),0);assert_eq!(truth.values[1].numerator(),256);
 assert_eq!(truth.values[3].denominator_exponent(),13);
 for m in [ExactMethod::Support,ExactMethod::Cache,ExactMethod::AutoSafe]{
  let p=ExactPlan::prepare(&a,&c,m,LogicalBudget(1_000_000),None).unwrap();assert_eq!(p.query(&c,&e).unwrap().values,truth.values);
 }
 let p=ExactPlan::prepare(&a,&c,ExactMethod::AutoSafe,LogicalBudget(0),None).unwrap();assert_eq!(p.chosen_method(),ExactMethod::Direct);
 let c=a.contract(ObservationSpec::new(&[0],&[20],4).unwrap()).unwrap();
 let p=ExactPlan::prepare(&a,&c,ExactMethod::AutoSafe,LogicalBudget(1000),None).unwrap();let v=p.query(&c,&[e[0]]).unwrap();
 assert!(v.structural_zero_no_solve);assert_eq!(v.direct_solves,0);assert!(v.values.iter().all(|x|x.numerator()==0));
}
#[test]fn interval_covers_independent_true_values(){
 let a=em(1);let b=ExactModel::ring(Version(2),32,2,&[],&[]).unwrap();let s=spec();
 let xc=a.contract(s.clone()).unwrap();let d=ExactPlan::prepare(&a,&xc,ExactMethod::Direct,LogicalBudget(0),None).unwrap();
 let e=de();let v=d.query(&xc,&e).unwrap();
 let mut nonzero_radius=0;let mut fallback=0;
 for budget in [0,16,128,1024]{
  let c=a.certified_contract(&b,s.clone(),DyadicBudget::new_q8(budget).unwrap()).unwrap();
  for m in [CertifiedMethod::Direct,CertifiedMethod::BRR,CertifiedMethod::DCWS,CertifiedMethod::DCWS_BRR,CertifiedMethod::CCR,CertifiedMethod::AutoSafe]{
   let p=CertifiedPlan::prepare(&a,&b,&c,m,LogicalBudget(1_000_000)).unwrap();let y=p.query(&c,&e).unwrap();
   fallback+=y.fallback_values;assert_eq!(y.intervals.len(),v.values.len());
   for (i,(z,x)) in y.intervals.iter().zip(&v.values).enumerate(){
    assert_eq!(z.center().denominator_exponent(),x.denominator_exponent());
    assert!(z.lower().unwrap().numerator()<=x.numerator()&&x.numerator()<=z.upper().unwrap().numerator());
    let t=i/c.spec().receivers().len();assert!(z.radius_num()<=budget*(1i128<<(5*t)));
    if z.is_exact(){assert_eq!(z.center(),*x);}else{nonzero_radius+=1;}
   }
  }
 }
 assert!(nonzero_radius>0&&fallback>0);
}
#[test]fn stale_and_input_rejection(){
 let a=em(1);let a2=em(1);assert_ne!(a.stamp(),a2.stamp());assert_eq!(a.stamp().version(),a2.stamp().version());
 let c=a.contract(spec()).unwrap();let p=ExactPlan::prepare(&a,&c,ExactMethod::Cache,LogicalBudget(1_000_000),None).unwrap();
 assert!(matches!(ExactPlan::prepare(&a2,&c,ExactMethod::Direct,LogicalBudget(0),None),Err(Error::ContractMismatch)));
 assert!(matches!(p.query(&a2.contract(spec()).unwrap(),&de()),Err(Error::ContractMismatch)));
 let changed=a.contract(ObservationSpec::new(&[0,2,9],&[0,9,15],12).unwrap()).unwrap();
 assert!(matches!(p.query(&changed,&de()),Err(Error::ContractMismatch)));
 assert!(p.query(&c,&[DyadicEvent::new(3,0,1).unwrap()]).is_err());
 assert!(p.query(&c,&[DyadicEvent::new(0,12,1).unwrap()]).is_err());
 assert!(DyadicEvent::new(0,0,32769).is_err());
 assert!(ObservationSpec::new(&[0,0],&[1],8).is_err());assert!(a.contract(ObservationSpec::new(&[0],&[99],8).unwrap()).is_err());
 assert!(a.contract(ObservationSpec::new(&[0],&[1],17).unwrap()).is_err());
 assert!(matches!(ExactPlan::prepare(&a,&c,ExactMethod::Cache,LogicalBudget(1),None),Err(Error::BudgetExceeded)));
 let b=ExactModel::ring(Version(2),32,2,&[],&[]).unwrap();let b2=ExactModel::ring(Version(2),32,2,&[],&[]).unwrap();
 let cc=a.certified_contract(&b,spec(),DyadicBudget::new_q8(16).unwrap()).unwrap();
 let cp=CertifiedPlan::prepare(&a,&b,&cc,CertifiedMethod::CCR,LogicalBudget(1_000_000)).unwrap();
 assert!(matches!(cp.query(&a.certified_contract(&b2,spec(),DyadicBudget::new_q8(16).unwrap()).unwrap(),&de()),Err(Error::ContractMismatch)));
 assert!(matches!(cp.query(&a.certified_contract(&b,spec(),DyadicBudget::new_q8(17).unwrap()).unwrap(),&de()),Err(Error::ContractMismatch)));
 assert!(matches!(CertifiedPlan::prepare(&a,&b,&cc,CertifiedMethod::CCR,LogicalBudget(1)),Err(Error::BudgetExceeded)));
 assert!(DyadicBudget::new_q8(-1).is_err());
}
#[test]fn ranking_never_crosses_domains(){
 let e=[
 CandidateEstimate{mode:Candidate::PublicCQWS,estimated_batch_ns:1,estimated_peak_bytes:Some(1)},
 CandidateEstimate{mode:Candidate::ExactBank,estimated_batch_ns:2,estimated_peak_bytes:None},
 CandidateEstimate{mode:Candidate::ExactDirect,estimated_batch_ns:10,estimated_peak_bytes:Some(100)},
 CandidateEstimate{mode:Candidate::ExactSupport,estimated_batch_ns:10,estimated_peak_bytes:Some(90)},
 CandidateEstimate{mode:Candidate::CCR,estimated_batch_ns:0,estimated_peak_bytes:Some(1)},
 ];
 let a=rank_advisory(NumericContract::ExactDyadic,&e,Some(100)).unwrap();
 assert_eq!(a.ranked,[Candidate::ExactDirect,Candidate::ExactSupport]);assert_eq!(a.excluded_domain,2);assert_eq!(a.excluded_peak,1);
 assert!(rank_advisory(NumericContract::CertifiedFloat,&e,None).is_err());
 assert!(admit(NumericContract::ExactDyadic,Candidate::CCR).is_err());
 assert!(admit(NumericContract::CertifiedDyadicInterval,Candidate::PublicCQWS).is_err());
 assert!(admit(NumericContract::FloatEmpirical,Candidate::TemporalFloat).is_ok());
 assert!(rank_advisory(NumericContract::ExactDyadic,&[e[2],e[2]],None).is_err());
}
fn fm(v:u64)->FloatModel{
 let edges=(0..32).map(|i|(i,(i+1)%32,0.0625)).collect::<Vec<_>>();
 FloatModel::new(Version(v),32,&edges,0.).unwrap()
}
#[test]fn float_is_empirical_not_certified(){
 let f=fm(1);let f2=fm(1);let c=f.contract(spec()).unwrap();
 let p=FloatPlan::prepare(&f,&c,FloatStrategy::Composed,LogicalBudget(1_000_000),8,&[]).unwrap();
 let e=[FloatEvent::new(0,0,1.).unwrap(),FloatEvent::new(9,3,-0.5).unwrap()];
 assert_eq!(p.query(&c,&e).unwrap().evidence,FloatEvidence::FiniteOnly);
 let y=p.query_compared(&c,&e,1e-12).unwrap();
 assert!(matches!(y.evidence,FloatEvidence::EmpiricalAgainstDirect{compared_values:36,..}));
 assert!(matches!(p.query(&f2.contract(spec()).unwrap(),&e),Err(Error::ContractMismatch)));
 assert!(FloatEvent::new(0,0,f64::NAN).is_err());assert!(p.query_compared(&c,&e,f64::NAN).is_err());
 assert!(p.query(&c,&[FloatEvent::new(1,0,1.).unwrap()]).is_err());
 let huge=[FloatEvent::new(0,0,f64::MAX).unwrap();3];assert!(p.query(&c,&huge).is_err());
}
#[test]fn temporal_contract_and_empirical(){
 let f=fm(1);let c=f.contract(spec()).unwrap();let p=FloatPlan::prepare(&f,&c,FloatStrategy::Composed,LogicalBudget(1_000_000),8,&[]).unwrap();
 let k=TemplateKey{id:10,version:1};let k2=TemplateKey{id:10,version:2};
 let create=||TemporalCatalog::new(Version(3),vec![TemplateInput{key:k,samples:vec![1.,-0.5,0.25]},TemplateInput{key:k2,samples:vec![1.,0.]}]).unwrap();
 let cat=create();let cat2=create();
 let tc=p.temporal_contract(&cat,&[(0,k),(9,k2)]).unwrap();
 let q=TemporalPlan::prepare(&p,&cat,&tc,LogicalBudget(1_000_000)).unwrap();
 let e=[TemporalUse::new(0,k,0,0.5).unwrap(),TemporalUse::new(9,k2,6,-1.).unwrap()];
 let a=q.query_compared(&tc,&e,1e-10).unwrap();
 assert!(matches!(a.evidence,FloatEvidence::EmpiricalAgainstDirect{compared_values:36,..}));
 assert!(q.total_core_and_temporal_logical_bytes().unwrap()>=q.stats().logical_bytes);
 let tc2=p.temporal_contract(&cat2,&[(0,k),(9,k2)]).unwrap();
 assert!(matches!(q.query(&tc2,&e),Err(Error::ContractMismatch)));
 assert!(matches!(TemporalPlan::prepare(&p,&cat2,&tc,LogicalBudget(1_000_000)),Err(Error::ContractMismatch)));
 assert!(q.query(&tc,&[TemporalUse::new(0,k2,0,1.).unwrap()]).is_err());
 let d=FloatPlan::prepare(&f,&c,FloatStrategy::Direct,LogicalBudget(0),1,&[]).unwrap();
 let dc=d.temporal_contract(&cat,&[(0,k)]).unwrap();assert!(TemporalPlan::prepare(&d,&cat,&dc,LogicalBudget(1_000_000)).is_err());
}
