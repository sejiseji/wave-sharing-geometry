//! Conditional finite-family upper envelope in checked nonnegative integer error
//! units. NOT a physical safety certificate, forecast, or authority to reset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SafetyError {
    ZeroDenominator,
    Shape,
    EmptyFamily { at: usize },
    InvalidEpoch { at: usize },
    HorizonInsufficient { at: usize, needed: usize, available: usize },
    ArithmeticOverflow { at: usize },
    ToleranceExceeded { at: usize, bound: u128, tolerance: u128 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gain {
    num: u128,
    den: u128,
}
impl Gain {
    pub fn new(num: u128, den: u128) -> Result<Self, SafetyError> {
        if den == 0 {return Err(SafetyError::ZeroDenominator)}
        // Reduce before multiplication. A remaining checked overflow is a
        // conservative refusal, even if arbitrary precision could succeed.
        let mut a=num;
        let mut b=den;
        while b!=0 {let r=a%b;a=b;b=r;}
        Ok(Self{num:num/a,den:den/a})
    }
    pub fn parts(self)->(u128,u128){(self.num,self.den)}

    fn ceil_product(self,error:u128)->Option<u128>{
        // Cancel the denominator against error to avoid needless overflow.
        let mut a=error;
        let mut b=self.den;
        while b!=0 {let r=a%b;a=b;b=r;}
        let den=self.den/a;
        let n=self.num.checked_mul(error/a)?;
        let q=n/den;
        if n%den==0 {Some(q)}else{q.checked_add(1)}
    }
}

/// Paired upper gain and additive increment in integer error units. The
/// schedule constructor validates shape and arithmetic domain but cannot
/// certify that a real implementation or physical model belongs to the family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Transition {
    gain: Gain,
    increment: u128,
}
impl Transition {
    pub fn new(gain:Gain,increment:u128)->Self{Self{gain,increment}}
    pub fn gain(self)->Gain{self.gain}
    pub fn increment(self)->u128{self.increment}
    fn bound(self,error:u128)->Option<u128>{
        self.gain.ceil_product(error)?.checked_add(self.increment)
    }
}

/// Immutable validated schedule. Each family at index t enumerates admissible
/// transitions t -> t+1. Tolerances include both ends of the horizon.
#[derive(Debug)]
pub struct SafetySchedule {
    tolerances:Vec<u128>,
    families:Vec<Vec<Transition>>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guard {
    pub at:usize,
    /// Integer upper bounds for current epoch and each guarded future epoch.
    pub bounds:Vec<u128>,
}
impl Guard {
    pub fn steps(&self)->usize{self.bounds.len().saturating_sub(1)}
}
/// A planning decision only: nothing here resets an error or authenticates a
/// checkpoint/replay. StartRecovery authorizes no action beyond requesting the
/// independently authenticated recovery procedure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    Continue{guard:Guard},
    StartRecovery{guard:Guard,reason:SafetyError},
    FailClosed{reason:SafetyError},
}
impl SafetySchedule {
    pub fn new(tolerances:Vec<u128>,families:Vec<Vec<Transition>>)->Result<Self,SafetyError>{
        if tolerances.is_empty() || families.len()!=tolerances.len()-1{
            return Err(SafetyError::Shape)
        }
        for (at,f) in families.iter().enumerate(){
            if f.is_empty(){return Err(SafetyError::EmptyFamily{at})}
        }
        Ok(Self{tolerances,families})
    }
    pub fn horizon(&self)->usize{self.families.len()}
    pub fn tolerance(&self,at:usize)->Option<u128>{self.tolerances.get(at).copied()}
    pub fn admissible_family(&self,at:usize)->Option<&[Transition]>{
        self.families.get(at).map(Vec::as_slice)
    }
    fn check(&self,at:usize,bound:u128)->Result<(),SafetyError>{
        let tolerance=self.tolerance(at).ok_or(SafetyError::InvalidEpoch{at})?;
        if bound>tolerance{
            return Err(SafetyError::ToleranceExceeded{at,bound,tolerance})
        }
        Ok(())
    }
    /// One upper envelope step. Each gain/increment pair is evaluated jointly
    /// before taking its maximum; a checked overflow in any admissible branch
    /// refuses the certificate. Assumes arbitrary admissible switching.
    pub fn next_bound(&self,at:usize,error:u128)->Result<u128,SafetyError>{
        let f=self.families.get(at).ok_or(SafetyError::InvalidEpoch{at})?;
        let mut max=0;
        for tr in f {
            let v=tr.bound(error).ok_or(SafetyError::ArithmeticOverflow{at})?;
            max=max.max(v);
        }
        Ok(max)
    }
    /// Decide from a certified current bound and an externally specified
    /// recovery lead L. Safety is required now and at every guarded epoch,
    /// including the recovery-completion epoch (the pre-recovery bound).
    ///
    /// Continue only if the next epoch still has a certified L-step recovery
    /// window, i.e. the present L+1-step window is certified. Otherwise request
    /// recovery immediately if the L-step window is certified. Inadequate
    /// horizon or unsafe/unknown bound within L fails closed.
    pub fn decide(&self,at:usize,error:u128,lead:usize)->Decision{
        let fail=|reason|Decision::FailClosed{reason};
        if let Err(e)=self.check(at,error){return fail(e)}
        let available=self.horizon()-at;
        if lead>available{
            return fail(SafetyError::HorizonInsufficient{at,needed:lead,available})
        }
        let mut guard=Guard{at,bounds:vec![error]};
        let mut e=error;
        for step in 0..lead{
            let t=at+step;
            e=match self.next_bound(t,e){Ok(v)=>v,Err(e)=>return fail(e)};
            if let Err(reason)=self.check(t+1,e){return fail(reason)}
            guard.bounds.push(e);
        }
        // One extra step decides whether postponement is certified. No overflow
        // in the extra step can invalidate the already checked L-window.
        if lead==available{
            // A Vec cannot hold usize::MAX+1 entries, hence available<usize::MAX.
            return Decision::StartRecovery{guard,reason:SafetyError::HorizonInsufficient{
                at,needed:lead+1,available}}
        }
        let t=at+lead;
        let next=match self.next_bound(t,e){
            Ok(v)=>v,
            Err(reason)=>return Decision::StartRecovery{guard,reason}
        };
        if let Err(reason)=self.check(t+1,next){
            return Decision::StartRecovery{guard,reason}
        }
        guard.bounds.push(next);
        Decision::Continue{guard}
    }
}
