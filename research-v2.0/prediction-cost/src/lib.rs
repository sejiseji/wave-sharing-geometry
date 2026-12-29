//! Prediction-augmented cost-only accounting for PMWS-022.
//!
//! No observation, plan, state, checkpoint or transition capability is
//! produced here. A cost proposal cannot authorize a Hybrid runtime switch.
//! Both routes must separately be feasible throughout the modeled interval.
#[derive(Copy,Clone,Debug,PartialEq,Eq)]
pub enum Error {
    Overflow,
    NegativeSaving,
    BudgetExceeded,
    InvalidTrust,
}
#[derive(Copy,Clone,Debug,PartialEq,Eq)]
pub struct FixedCosts {
    pub setup:u64,
    /// Mandatory exact return fee, precharged on first shared event.
    /// If actual usage is uncertain, the theorem applies only to accounting
    /// which charges this same full amount to both shared policies.
    pub exit_reserve:u64,
    pub fixed_reservation:u64,
}
impl FixedCosts {
    pub fn total(self)->Result<u64,Error>{
        add(add(self.setup,self.exit_reserve)?,self.fixed_reservation)
    }
}
#[derive(Copy,Clone,Debug,PartialEq,Eq)]
pub struct Offer {
    pub direct:u64,
    pub shared:u64,
    /// Mandatory ongoing retention/history/resource cost under shared mode.
    pub ongoing_reservation:u64,
}
impl Offer {
    pub fn effective_shared(self)->Result<u64,Error>{add(self.shared,self.ongoing_reservation)}
    pub fn saving(self)->Result<u64,Error>{
        self.direct.checked_sub(self.effective_shared()?).ok_or(Error::NegativeSaving)
    }
}
fn add(a:u64,b:u64)->Result<u64,Error>{a.checked_add(b).ok_or(Error::Overflow)}
fn mul(a:u64,b:u64)->Result<u64,Error>{a.checked_mul(b).ok_or(Error::Overflow)}

#[derive(Copy,Clone,Debug,PartialEq,Eq)]
pub enum Decision { Direct, FirstShared, ContinueShared }

#[derive(Copy,Clone,Debug,PartialEq,Eq)]
pub struct KnownHorizon {
    pub direct_total:u64,
    pub shared_total:u64,
    pub modeled_choice:Decision,
    pub modeled_cost:u64,
}
/// Exact known finite horizon, same constant effective rate at every event.
/// On a cost tie choose Direct (both are equally optimal). No actual runtime
/// transition is admitted. Negative savings are allowed here, since all-direct
/// is optimal; they are rejected by the online threshold scope below.
pub fn known_horizon(n:u64,fixed:FixedCosts,offer:Offer,budget:u64)->Result<KnownHorizon,Error>{
    let direct_total=mul(n,offer.direct)?;
    let shared_total=add(fixed.total()?,mul(n,offer.effective_shared()?)?)?;
    let (modeled_choice,modeled_cost)=if shared_total<direct_total{
        (Decision::FirstShared,shared_total)
    }else{(Decision::Direct,direct_total)};
    if modeled_cost>budget{return Err(Error::BudgetExceeded)}
    Ok(KnownHorizon{direct_total,shared_total,modeled_choice,modeled_cost})
}
/// Index of first purchase event for constant nonnegative savings.
/// Zero setup buys before the first event even with zero differential;
/// if no events ever occur, there is no purchase/no charge.
/// Positive setup + zero differential never buys.
/// No multiplication or overflowing (K+Δ-1).
pub fn constant_threshold(fixed:FixedCosts,offer:Offer)->Result<Option<u64>,Error>{
    let k=fixed.total()?;let s=offer.saving()?;
    if k==0{return Ok(Some(1))}
    if s==0{return Ok(None)}
    Ok(Some(add((k-1)/s,1)?))
}
#[derive(Copy,Clone,Debug,PartialEq,Eq)]
pub enum Prediction { Buy, Rent }

/// Immutable cost model; prediction and trust cannot be revised mid-interval.
#[derive(Copy,Clone,Debug,PartialEq,Eq)]
pub struct CostLedger {
    fixed:u64,
    budget:u64,
    threshold:u64,
    modeled_spent:u64,
    rented_savings:u64,
    events:u64,
    switched:bool,
}
#[derive(Copy,Clone,Debug,PartialEq,Eq)]
pub struct Proposal {
    pub decision:Decision,
    /// Incremental ACCOUNTING charge, including all fixed fees if first shared.
    pub charge:u64,
    pub remaining_budget:u64,
    /// A hypothetical cost ledger, NOT a Hybrid transition or admission token.
    pub hypothetical_next:CostLedger,
}
impl CostLedger{
    pub fn new(fixed:FixedCosts,budget:u64,prediction:Prediction,trust_m:u64)->Result<Self,Error>{
        if trust_m == 0 { return Err(Error::InvalidTrust); }
        let k=fixed.total()?;
        let threshold=match prediction {
            Prediction::Buy => if k == 0 {0} else {(k-1)/trust_m+1},
            Prediction::Rent => mul(k,trust_m)?,
        };
        Ok(Self{fixed:k,budget,threshold,modeled_spent:0,rented_savings:0,events:0,switched:false})
    }
    pub fn threshold(&self)->u64{self.threshold}
    pub fn mode_shared(&self)->bool{self.switched}
    pub fn modeled_spent(&self)->u64{self.modeled_spent}
    pub fn events(&self)->u64{self.events}
    pub fn rented_savings(&self)->u64{self.rented_savings}
    /// Pure proposal: an event is announced and its rates are known BEFORE
    /// choosing mode. No actual state changes, and errors create no proposal.
    /// The competitive guarantee does not extend across budget refusals
    /// or changing fees. A caller must validate actual route availability.
    pub fn propose(&self,offer:Offer)->Result<Proposal,Error>{
        let shared=offer.effective_shared()?;
        let delta=offer.direct.checked_sub(shared).ok_or(Error::NegativeSaving)?;
        let mut next=*self;
        let (decision,charge)=if self.switched{
            (Decision::ContinueShared,shared)
        }else if self.rented_savings>=self.threshold || delta>=self.threshold-self.rented_savings{
            // Compare remainder rather than sunk+delta, even at u64::MAX.
            next.switched=true;
            (Decision::FirstShared,add(self.fixed,shared)?)
        }else{
            next.rented_savings=add(self.rented_savings,delta)?;
            (Decision::Direct,offer.direct)
        };
        next.events=add(next.events,1)?;
        next.modeled_spent=add(next.modeled_spent,charge)?;
        if next.modeled_spent>self.budget{return Err(Error::BudgetExceeded)}
        Ok(Proposal{decision,charge,remaining_budget:self.budget-next.modeled_spent,hypothetical_next:next})
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    fn f(k:u64)->FixedCosts{FixedCosts{setup:k,exit_reserve:0,fixed_reservation:0}}
    fn o(s:u64,d:u64)->Offer{Offer{direct:s+d,shared:s,ongoing_reservation:0}}
    #[test]
    fn explicit_forecast_and_overshoot(){
        let fixed=FixedCosts{setup:4,exit_reserve:3,fixed_reservation:2};
        let mut early=CostLedger::new(fixed,1000,Prediction::Buy,2).unwrap();
        let mut late=CostLedger::new(fixed,1000,Prediction::Rent,2).unwrap();
        assert_eq!((early.threshold(),late.threshold()),(5,18));
        early=early.propose(o(1,4)).unwrap().hypothetical_next;
        late=late.propose(o(1,4)).unwrap().hypothetical_next;
        let p=early.propose(o(1,100)).unwrap();
        assert_eq!((p.decision,p.charge,p.hypothetical_next.rented_savings()),(Decision::FirstShared,10,4));
        assert_eq!(early.events(),1); // pure proposal
        let p=late.propose(o(1,100)).unwrap();
        assert_eq!((p.decision,p.charge,p.hypothetical_next.rented_savings()),(Decision::FirstShared,10,4));
        assert_eq!(p.hypothetical_next.propose(o(1,0)).unwrap().decision,Decision::ContinueShared);
    }
    #[test]
    fn malformed_and_overflow_guard(){
        assert_eq!(CostLedger::new(f(1),0,Prediction::Buy,0),Err(Error::InvalidTrust));
        assert_eq!(CostLedger::new(f(u64::MAX),u64::MAX,Prediction::Rent,2),Err(Error::Overflow));
        let g=CostLedger::new(f(u64::MAX),u64::MAX,Prediction::Buy,u64::MAX).unwrap();
        assert_eq!(g.threshold(),1);
        assert_eq!(g.propose(o(1,1)),Err(Error::Overflow));
        assert_eq!(g.propose(o(0,0)).unwrap().decision,Decision::Direct);
        let g=CostLedger::new(f(1),0,Prediction::Buy,2).unwrap();
        assert_eq!(g.propose(o(0,1)),Err(Error::BudgetExceeded));
        assert_eq!(g.events(),0);
        assert_eq!(g.propose(Offer{direct:0,shared:1,ongoing_reservation:0}),Err(Error::NegativeSaving));
        assert_eq!(g.propose(Offer{direct:0,shared:u64::MAX,ongoing_reservation:1}),Err(Error::Overflow));
        for pred in [Prediction::Buy,Prediction::Rent] {
            let g=CostLedger::new(f(0),0,pred,u64::MAX).unwrap();
            assert_eq!(g.modeled_spent(),0);
            assert_eq!(g.propose(o(0,0)).unwrap().decision,Decision::FirstShared);
        }
    }
    #[test]
    fn enumerate_variable_costs_and_forecasts(){
        let mut count=0;
        for n in 0..=4{
            for code in 0..6u64.pow(n){
                let mut q=code;
                let mut rates=vec![];
                for _ in 0..n{let i=q%6;q/=6;rates.push((i/3,i%3));}
                let ds:u64=rates.iter().map(|(s,d)|s+d).sum();
                let base:u64=rates.iter().map(|(s,_)|s).sum();
                let saving=ds-base;
                for k in 0..=12{
                    // independently enumerate every feasible purchase position
                    let opt=(0..rates.len()).map(|i|k+base+rates[..i].iter().map(|(_,d)|d).sum::<u64>()).fold(ds,u64::min);
                    for m in 1..=5 {
                        for pred in [Prediction::Buy,Prediction::Rent]{
                            let mut g=CostLedger::new(f(k),u64::MAX,pred,m).unwrap();
                            for &(s,d) in &rates {g=g.propose(o(s,d)).unwrap().hypothetical_next;}
                            let a=g.modeled_spent();
                            assert!(a>=opt && a<=(m+1)*opt);
                            let correct= (saving>=k)==(pred==Prediction::Buy);
                            if correct {assert!(m*a<=(m+1)*opt)}
                            count+=1;
                        }
                    }
                }
            }
        }
        println!("{count} variable-offer decisions against explicit offline positions");
    }
}
