use wsg_core::{Model,Event,Strategy};
fn ring(n:usize,beta:f64)->Model{
    let edges=(0..n).map(|j|(j,(j+1)%n,0.25)).collect::<Vec<_>>();
    Model::new(n,&edges,beta).unwrap()
}
#[test]
fn frozen_core_matches_local_exact_cycle_coefficients(){
    let m=ring(8,0.125);
    let r=(0..8).collect::<Vec<_>>();
    let ev=[Event{source:0,delay:0,gain:1.}];
    let expected=[1.453125,0.28125,-0.0078125,0.,0.,0.,-0.0078125,0.28125];
    // Q = 2I - A/4 - (1/8)*(A/4)^2.
    // Diagonal A^2=6, immediate-neighbor A^2=-4, second neighbor A^2=1.
    let d=m.direct(&[0],&r,2,&ev).unwrap();
    assert_eq!(&d[8..],&expected);
    for mode in [Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let q=m.prepare(&[0],&r,2,&[],mode,4096,10).unwrap();
        assert_eq!(q.query(&m,&ev).unwrap(),d);
    }
    let z=m.prepare(&[0],&[4],2,&[],Strategy::Zero,0,1).unwrap();
    assert_eq!(z.query(&m,&ev).unwrap(),vec![0.,0.]);
}
#[test]
fn actual_q_cycle_mode_matches_formula(){
    for n in [64,128,256,512]{
        let rr=(0..n).collect::<Vec<_>>();
        for beta in [0.,0.125]{
            let model=ring(n,beta);
            let d=model.direct(&[0],&rr,2,&[Event{source:0,delay:0,gain:1.}]).unwrap();
            // Fourier transform of Q's first column gives its mode multiplier.
            for k in [1,9,15,25]{
                let theta=2.*std::f64::consts::PI*k as f64/n as f64;
                let observed:f64=d[n..].iter().enumerate().map(|(i,&x)|x*(theta*i as f64).cos()).sum();
                let lam=(theta/2.).sin().powi(2); // 4*w=1
                let expected=2.-lam-beta*lam*lam;
                assert!((observed-expected).abs()<1e-13,"n={n} k={k} beta={beta}: {observed} != {expected}");
            }
        }
    }
}
