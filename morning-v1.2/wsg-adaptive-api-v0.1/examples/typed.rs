use wsg_adaptive_api::*;
fn main()->Result<()>{
 let a=ExactModel::ring(Version(1),128,2,&[(0,37,1)],&[])?;
 let b=ExactModel::ring(Version(2),128,2,&[],&[])?;
 let spec=ObservationSpec::new(&[10,27],&[16,18,20,21],16)?;
 let e=[DyadicEvent::new(10,0,256)?,DyadicEvent::new(27,3,-128)?];
 let c=a.contract(spec.clone())?;
 let exact=ExactPlan::prepare(&a,&c,ExactMethod::AutoSafe,LogicalBudget(1_000_000),None)?.query(&c,&e)?;
 let cc=a.certified_contract(&b,spec.clone(),DyadicBudget::new_q8(0)?)?;
 let p=CertifiedPlan::prepare(&a,&b,&cc,CertifiedMethod::CCR,LogicalBudget(1_000_000))?;
 let y=p.query(&cc,&e)?;
 assert!(y.intervals.iter().zip(&exact.values).all(|(x,z)|x.is_exact()&&x.center()==*z));
 println!("dyadic {} certified exact intervals, {} fallbacks",y.intervals.len(),y.fallback_values);
 let edges=(0..32).map(|i|(i,(i+1)%32,0.0625)).collect::<Vec<_>>();
 let f=FloatModel::new(Version(4),32,&edges,0.)?;
 let fc=f.contract(ObservationSpec::new(&[0,9],&[2,7],16)?)?;
 let p=FloatPlan::prepare(&f,&fc,FloatStrategy::Composed,LogicalBudget(1_000_000),8,&[])?;
 let y=p.query_compared(&fc,&[FloatEvent::new(0,0,1.)?],1e-12)?;
 println!("float evidence (not certified): {:?}",y.evidence);
 let k=TemplateKey{id:1,version:1};let cat=TemporalCatalog::new(Version(5),vec![TemplateInput{key:k,samples:vec![1.,0.5,-0.25]}])?;
 let tc=p.temporal_contract(&cat,&[(0,k)])?;
 let t=TemporalPlan::prepare(&p,&cat,&tc,LogicalBudget(1_000_000))?;
 let y=t.query_compared(&tc,&[TemporalUse::new(0,k,3,0.5)?],1e-12)?;
 println!("temporal empirical evidence: {:?}",y.evidence);
 Ok(())
}
