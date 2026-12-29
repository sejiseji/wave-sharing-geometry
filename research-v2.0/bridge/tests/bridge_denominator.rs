use wsg_exact_bounded_bridge::{Bridge,Mode,Refusal};
use wsg_dynamic_observation::{Matrix,Rat,Strategy,Error};
use wsg_dynamic_observation::runtime::BoundMode;
use wsg_dynamic_observation::hybrid::HybridError;

#[test]
fn hidden_denominator_growth_refuses_native_restoration_atomically(){
    // All supplied coefficients are individually representable. The exact
    // hidden physical component at t=1 is 1/2^63, outside the Rat denominator
    // domain; the observed coordinate remains precisely 1.
    let a=Matrix::new(2,2,vec![Rat::ONE,Rat::ZERO,Rat::ZERO,Rat::new(1,2).unwrap()]).unwrap();
    let b=Matrix::zeros(2,0).unwrap();
    let c=Matrix::new(1,2,vec![Rat::ONE,Rat::ZERO]).unwrap();
    let x=[Rat::ONE,Rat::new(1,1i128<<62).unwrap()];
    let mut run=Bridge::start(vec![a],vec![b],vec![c.clone(),c.clone()],&x,4).unwrap();
    let contract=run.compile(0,vec![c.clone(),c.clone()],Strategy::Coordinate).unwrap();
    let before_enter=run.receipt().unwrap();
    let entered=run.enter_bounded(&contract,BoundMode::Disabled).unwrap();
    assert_eq!((entered.mode,entered.epoch,entered.rank,entered.total_source_slots),
        (Mode::Bounded,0,1,4));
    assert_eq!(entered.generation,before_enter.generation+1);
    run.advance(&[]).unwrap();
    let before=run.receipt().unwrap();
    let observed=run.observe(&c).unwrap();
    assert_eq!((before.mode,before.epoch,before.history_steps,before.private_source_slots,
        before.active_source_slots,before.total_source_slots),(Mode::Bounded,1,1,2,2,4));
    assert_eq!(observed.values,vec![Rat::ONE]);
    assert_eq!(observed.abs_error,vec![Rat::ZERO]);
    for _ in 0..2{
        assert_eq!(run.enter_direct(),
            Err(Refusal::Hybrid(HybridError::Computation(Error::DenominatorLimit))));
        assert_eq!(run.receipt().unwrap(),before);
        assert_eq!(run.observe(&c).unwrap(),observed);
    }
}
