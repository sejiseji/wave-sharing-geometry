use wsg_adaptive_api::*;
const N:usize=6;
fn spec()->ObservationSpec{ObservationSpec::new(&[3,0],&[5,0,3],8).unwrap()}
fn model(v:u64,defect:bool)->ExactModel{
 let edges=if defect{vec![(0,2,3)]}else{vec![]};
 ExactModel::ring(Version(v),N,8,&edges,&[]).unwrap()
}
fn events()->Vec<DyadicEvent>{[(3,0,257),(0,0,-93),(0,2,41),(3,7,-17),(3,0,-257)].into_iter().map(|(s,d,g)|DyadicEvent::new(s,d,g).unwrap()).collect()}
fn oracle(defect:bool)->Vec<i128>{
 // Independent dense scaled recurrence. Gain denominator256, Q denominator32.
 let mut q=[[0i128;N];N];
 for i in 0..N {q[i][i]=48;q[i][(i+1)%N]=8;q[i][(i+N-1)%N]=8;}
 if defect{q[0][0]-=3;q[2][2]-=3;q[0][2]+=3;q[2][0]+=3;}
 let(mut old,mut cur)=([0;N],[0;N]);let mut out=vec![];
 for t in 0..8{
  let mut next=std::array::from_fn(|i|(0..N).map(|j|q[i][j]*cur[j]).sum::<i128>()-1024*old[i]);
  for (s,d,g) in [(3,0,257),(0,0,-93),(0,2,41),(3,7,-17),(3,0,-257)]{if d==t{next[s]+=g*32i128.pow(t as u32);}}
  for r in [5,0,3]{out.push(next[r]);}
  old=cur;cur=next;
 }out
}
#[test]
fn admission_matrix_and_numeric_not_interchangeable(){
 let kinds=[NumericContract::ExactDyadic,NumericContract::CertifiedDyadicInterval,NumericContract::FloatEmpirical,NumericContract::CertifiedFloat];
 let modes=[Candidate::ExactDirect,Candidate::ExactSupport,Candidate::ExactBank,Candidate::CertifiedDirect,Candidate::BRR,Candidate::DCWS,Candidate::DCWS_BRR,Candidate::CCR,Candidate::PublicCQWS,Candidate::TemporalFloat];
 for (i,k) in kinds.into_iter().enumerate(){for (j,m) in modes.into_iter().enumerate(){let expected=match i{0=>j<3,1=>(3..8).contains(&j),2=>j>=8,_=>false};assert_eq!(admit(k,m).is_ok(),expected);}}
}
#[test]
fn exact_value_contract_order_version_and_budget(){
 let a=model(7,true);let other=model(7,true);
 assert_ne!(a.stamp(),other.stamp());
 let c=a.contract(spec()).unwrap();
 let foreign=other.contract(spec()).unwrap();
 let order=a.contract(ObservationSpec::new(&[3,0],&[0,3,5],8).unwrap()).unwrap();
 let source_order=a.contract(ObservationSpec::new(&[0,3],&[5,0,3],8).unwrap()).unwrap();
 let shorter=a.contract(ObservationSpec::new(&[3,0],&[5,0,3],7).unwrap()).unwrap();
 assert!(ExactPlan::prepare(&other,&c,ExactMethod::Direct,LogicalBudget(0),None).is_err());
 let want=oracle(true);
 for method in [ExactMethod::Direct,ExactMethod::Support,ExactMethod::Cache,ExactMethod::AutoSafe]{
  let plan=ExactPlan::prepare(&a,&c,method,LogicalBudget(usize::MAX),None).unwrap();
  let o=plan.query(&c,&events()).unwrap();
  assert_eq!(o.values.len(),24);
  for (i,v) in o.values.iter().enumerate(){assert_eq!(v.numerator(),want[i]);assert_eq!(v.denominator_exponent(),8+5*(i/3) as u32);}
  for bad in [&foreign,&order,&source_order,&shorter]{assert!(plan.query(bad,&events()).is_err());}
  assert!(plan.query(&c,&[DyadicEvent::new(1,0,1).unwrap()]).is_err());
  assert!(plan.query(&c,&[DyadicEvent::new(3,8,1).unwrap()]).is_err());
  assert!(plan.query(&c,&vec![DyadicEvent::new(3,0,1).unwrap();65]).is_err());
 }
 assert!(ExactPlan::prepare(&a,&c,ExactMethod::Direct,LogicalBudget(0),Some(&[0,1,2,3,4,5])).is_err());
 assert!(ExactPlan::prepare(&a,&c,ExactMethod::Cache,LogicalBudget(usize::MAX),Some(&[0,0,2,3,4,5])).is_err());
 let direct=ExactPlan::prepare(&a,&c,ExactMethod::AutoSafe,LogicalBudget(0),None).unwrap();
 assert_eq!(direct.chosen_method(),ExactMethod::Direct);assert_eq!(direct.logical_bytes(),0);
 for method in [ExactMethod::Support,ExactMethod::Cache]{assert!(ExactPlan::prepare(&a,&c,method,LogicalBudget(0),None).is_err());}
}
#[test]
fn malformed_boundaries(){
 assert!(ObservationSpec::new(&[],&[0],1).is_err());
 assert!(ObservationSpec::new(&[0],&[0,0],1).is_err());
 assert!(ObservationSpec::new(&[0],&[0],0).is_err());
 assert!(ObservationSpec::new(&[0],&[0],257).is_err());
 let a=model(1,false);
 assert!(a.contract(ObservationSpec::new(&[N],&[0],1).unwrap()).is_err());
 assert!(a.contract(ObservationSpec::new(&[0],&[0],17).unwrap()).is_err());
 assert!(DyadicBudget::new_q8(-1).is_err());
 assert!(DyadicBudget::new_q8((1<<24)+1).is_err());
 assert!(DyadicEvent::new(0,0,32769).is_err());
}
#[test]
fn certified_intervals_against_independent_exact(){
 let a=model(1,true);let b=model(1,false);let other=model(1,false);
 let want=oracle(true);
 for budget in [0,1,100,1<<24]{
  let c=a.certified_contract(&b,spec(),DyadicBudget::new_q8(budget).unwrap()).unwrap();
  let wrong=a.certified_contract(&other,spec(),DyadicBudget::new_q8(budget).unwrap()).unwrap();
  let wrong_budget=a.certified_contract(&b,spec(),DyadicBudget::new_q8(if budget==0{1}else{0}).unwrap()).unwrap();
  for method in [CertifiedMethod::Direct,CertifiedMethod::BRR,CertifiedMethod::DCWS,CertifiedMethod::DCWS_BRR,CertifiedMethod::CCR,CertifiedMethod::AutoSafe]{
   let plan=CertifiedPlan::prepare(&a,&b,&c,method,LogicalBudget(usize::MAX)).unwrap();
   assert!(plan.query(&wrong,&events()).is_err());assert!(plan.query(&wrong_budget,&events()).is_err());
   let o=plan.query(&c,&events()).unwrap();
   if budget==0 && !matches!(method,CertifiedMethod::Direct|CertifiedMethod::AutoSafe){assert!(o.fallback_values>0);}
   assert_eq!(o.intervals.len(),24);
   for (i,v) in o.intervals.iter().enumerate(){
    let x=v.center();let rad=v.radius_num();let bd=budget*32i128.pow((i/3) as u32);
    assert!(0<=rad&&rad<=bd);
    assert_eq!(x.denominator_exponent(),8+5*(i/3) as u32);
    assert!((x.numerator()-want[i]).abs()<=rad);
    assert_eq!(v.lower().unwrap().numerator(),x.numerator()-rad);
    assert_eq!(v.upper().unwrap().numerator(),x.numerator()+rad);
    assert_eq!(v.is_exact(),rad==0);
   }
  }
  assert!(CertifiedPlan::prepare(&a,&other,&c,CertifiedMethod::Direct,LogicalBudget(0)).is_err());
  assert!(CertifiedPlan::prepare(&a,&b,&c,CertifiedMethod::BRR,LogicalBudget(0)).is_err());
  assert_eq!(CertifiedPlan::prepare(&a,&b,&c,CertifiedMethod::AutoSafe,LogicalBudget(0)).unwrap().chosen_method(),CertifiedMethod::Direct);
 }
}
