//! Restricted rent-or-buy cost accounting for ACWS-021.
//!
//! No observation, plan, state, checkpoint or transition capability is
//! produced here. A cost proposal cannot authorize a Hybrid runtime switch.
//! Both routes must separately be feasible throughout the modeled interval.
#[derive(Copy,Clone,Debug,PartialEq,Eq)]
pub enum Error {
    Overflow,
    NegativeSaving,
    BudgetExceeded,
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
pub struct CostLedger {
    fixed:u64,
    budget:u64,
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
    pub fn new(fixed:FixedCosts,budget:u64)->Result<Self,Error>{
        Ok(Self{fixed:fixed.total()?,budget,modeled_spent:0,rented_savings:0,events:0,switched:false})
    }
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
        }else if self.rented_savings>=self.fixed || delta>=self.fixed-self.rented_savings{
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
    fn offer(s:u64,diff:u64)->Offer{Offer{direct:s+diff,shared:s,ongoing_reservation:0}}
    #[test]
    fn known_horizon_and_exit_costs(){
        let fixed=FixedCosts{setup:4,exit_reserve:50,fixed_reservation:3};
        let o=Offer{direct:10,shared:1,ongoing_reservation:1};
        let e=known_horizon(2,fixed,o,u64::MAX).unwrap();
        assert_eq!((e.direct_total,e.shared_total,e.modeled_choice,e.modeled_cost),(20,61,Decision::Direct,20));
        assert_eq!(known_horizon(8,fixed,o,u64::MAX).unwrap().modeled_choice,Decision::FirstShared);
        assert_eq!(known_horizon(0,f(0),offer(0,0),0).unwrap().modeled_cost,0);
        assert_eq!(known_horizon(3,f(0),Offer{direct:1,shared:2,ongoing_reservation:0},3).unwrap().modeled_choice,Decision::Direct);
    }
    #[test]
    fn threshold_and_fee_decomposition(){
        let k=FixedCosts{setup:5,exit_reserve:2,fixed_reservation:1};
        let o=Offer{direct:6,shared:1,ongoing_reservation:2}; // K=8,s=3,Δ=3
        assert_eq!(constant_threshold(k,o).unwrap(),Some(3));
        let mut g=CostLedger::new(k,100).unwrap();
        for (v,expected) in [(Decision::Direct,6),(Decision::Direct,6),(Decision::FirstShared,11),(Decision::ContinueShared,3)]{
            let p=g.propose(o).unwrap();assert_eq!((p.decision,p.charge),(v,expected));
            g=p.hypothetical_next;
        }
        assert_eq!(g.modeled_spent(),26);assert_eq!(g.rented_savings(),6);
    }
    #[test]
    fn zeros_edges_and_checked_failure(){
        assert_eq!(constant_threshold(f(0),offer(0,0)).unwrap(),Some(1));
        assert_eq!(constant_threshold(f(3),offer(0,0)).unwrap(),None);
        let g=CostLedger::new(f(0),0).unwrap();assert_eq!(g.modeled_spent(),0);
        assert_eq!(g.propose(offer(0,0)).unwrap().decision,Decision::FirstShared);
        assert_eq!(g.propose(offer(1,0)),Err(Error::BudgetExceeded));assert_eq!(g.modeled_spent(),0);
        assert_eq!(g.propose(Offer{direct:0,shared:1,ongoing_reservation:0}),Err(Error::NegativeSaving));
        let huge=f(u64::MAX);
        assert_eq!(constant_threshold(huge,offer(0,1)).unwrap(),Some(u64::MAX));
        assert_eq!(CostLedger::new(FixedCosts{setup:u64::MAX,exit_reserve:1,fixed_reservation:0},u64::MAX),Err(Error::Overflow));
        assert_eq!(known_horizon(2,f(0),Offer{direct:u64::MAX,shared:0,ongoing_reservation:0},u64::MAX),Err(Error::Overflow));
        let h=CostLedger::new(huge,u64::MAX).unwrap();
        let almost=h.propose(Offer{direct:u64::MAX-1,shared:0,ongoing_reservation:0}).unwrap().hypothetical_next;
        // Huge current delta crosses threshold via remaining comparison, but
        // paying the fixed fee on top of past expenditure is unrepresentable.
        assert_eq!(almost.propose(Offer{direct:u64::MAX,shared:0,ongoing_reservation:0}),Err(Error::Overflow));
    }
    #[test]
    fn finite_constant_cases_against_explicit_offline_switch(){
        let mut count=0usize;
        for n in 0..=20{
            for k in 0..=20{
                for s in 0..=5{
                    for d in 0..=5{
                        let mut g=CostLedger::new(f(k),u64::MAX).unwrap();
                        let o=offer(s,d);
                        for _ in 0..n {g=g.propose(o).unwrap().hypothetical_next;}
                        let direct=n*(s+d);
                        // Offline enumerate one purchase at every possible event.
                        let opt=(0..n).map(|i|i*(s+d)+k+(n-i)*s).fold(direct,u64::min);
                        assert!(opt<=g.modeled_spent()&&g.modeled_spent()<=2*opt);
                        assert_eq!(known_horizon(n,f(k),o,u64::MAX).unwrap().modeled_cost,opt);
                        count+=1;
                    }
                }
            }
        }
        println!("{count} finite constant cases, offline explicit switch enumeration");
    }
}
