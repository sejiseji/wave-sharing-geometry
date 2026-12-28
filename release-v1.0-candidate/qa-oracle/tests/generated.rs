// GENERATED from Python Fraction oracle fixtures; do not edit by hand.
use wsg_core::{Model,Event,Strategy};
fn assert_near(got:&[f64],want:&[f64]){
    assert_eq!(got.len(),want.len());
    for (i,(&a,&b)) in got.iter().zip(want).enumerate(){
        assert!(a.is_finite()&&b.is_finite()&&(a-b).abs()<=1e-12+1e-12*a.abs().max(b.abs()),"coefficient {i}: {a} != {b}");
    }
}
#[test]fn case_00(){
    let model=Model::new(5,&[(0,3,0.03),(0,4,0.01),(1,3,0.03),(1,4,0.03),(2,3,0.02),(3,4,0.03)],0.0).unwrap();
    let sources=[0,1,2,3];let receivers=[0,1,2,3,4];let h=9;
    let gens=vec![vec![0,1,2,3,4]];
    let events=[Event{source:3,delay:4,gain:0.2},Event{source:0,delay:1,gain:-0.2},Event{source:3,delay:6,gain:0.25},Event{source:0,delay:8,gain:0.0},Event{source:1,delay:4,gain:-0.6},Event{source:3,delay:5,gain:0.25},Event{source:2,delay:2,gain:0.0},Event{source:1,delay:4,gain:3.0},Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.2}];
    let want=[0.13333333333333333,0.0,0.0,0.0,0.0,0.06133333333333333,0.0,0.0,0.004,0.0013333333333333333,-0.012986666666666667,0.00016,8e-05,0.00944,0.0033066666666666665,-0.08647093333333333,0.0006928,0.0003472,0.0135576,0.005206666666666667,-0.156037568,2.40174696,0.000878608,0.213773664,0.006305002666666667,-0.21288644,4.6652986624,0.00566791712,0.70805262896,0.08386723152,-0.239139603216,6.6726900408704,0.0245049204768,1.5106475466944,0.3146304285077333,-0.20736145161745068,8.33447835614464,0.073064776357952,2.350006758686816,0.7664782270947094,-0.08912385692265173,9.589692519623647,0.1671634718856813,3.199134376699498,1.4831334887138248];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,20);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,20);assert_eq!(p.stats().omitted_samples,23);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,14);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,14);assert_eq!(p.stats().omitted_samples,14);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:0,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[1.0,0.0,0.0,0.0,0.0,1.96,0.0,0.0,0.03,0.01,2.8426,0.0012,0.0006,0.1158,0.0398,3.615368,0.006996,0.003504,0.275382,0.09875,4.25277024,0.0235962,0.01184556,0.51637548,0.19541252,4.73750706,0.060134268,0.0302777184,0.8349579372,0.3371230164,5.06116356588,0.128226708528,0.064803481176,1.216343506008,0.529462738408,5.22415846168912,0.2409997338768,0.12236004444864,1.63679294916312,0.77568881082232,5.235047695613792,0.4116872279925552,0.2102052658155696,2.066867778990917,1.0761920315871665]);
        let zeros: &[usize] = &[1,2,3,4,6,7]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:1,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,1.0,0.0,0.0,0.0,0.0,1.94,0.0,0.03,0.03,0.0012,2.7654,0.0006,0.1158,0.117,0.006996,3.43186,0.003504,0.275382,0.282258,0.0235962,3.9091376,0.01184556,0.51637548,0.53904516,0.060134268,4.1835295632,0.0302777184,0.8349579372,0.8911005132,0.128226708528,4.25869150612,0.064803481176,1.216343506008,1.331934798168,0.2409997338768,4.15478030779808,0.12236004444864,1.63679294916312,1.84506696471336,0.4116872279925552,3.9060380884245696,0.2102052658155696,2.066867778990917,2.4052016387763886]);
        let zeros: &[usize] = &[0,2,3,4,5,7]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:2,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,1.0,0.0,0.0,0.0,0.0,1.98,0.02,0.0,0.0006,0.0006,2.9208,0.0774,0.0006,0.003504,0.003504,3.804732,0.184756,0.003504,0.01184556,0.01184556,4.61626448,0.34819884,0.01184556,0.0302777184,0.0302777184,5.3424356472,0.5667311976,0.0302777184,0.064803481176,0.064803481176,5.973092725408,0.832496831064,0.064803481176,0.12236004444864,0.12236004444864,6.50093788572912,1.13198198092496,0.12236004444864,0.2102052658155696,0.2102052658155696,6.921403927954157,1.4479802745991344,0.2102052658155696]);
        let zeros: &[usize] = &[0,1,3,4,5,6,9]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,1.0,0.0,0.03,0.03,0.02,1.89,0.03,0.1158,0.1158,0.0774,2.5752,0.1158,0.275382,0.275382,0.184756,2.989098,0.275382,0.51637548,0.51637548,0.34819884,3.10267472,0.51637548,0.8349579372,0.8349579372,0.5667311976,2.9283949908,0.8349579372,1.216343506008,1.216343506008,0.832496831064,2.518472650912,1.216343506008,1.63679294916312,1.63679294916312,1.13198198092496,1.95763917158568,1.63679294916312,2.066867778990917,2.066867778990917,1.4479802745991344,1.3514163884281152,2.066867778990917]);
        let zeros: &[usize] = &[0,1,2,4]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_01(){
    let model=Model::new(8,&[(0,1,0.04),(0,3,0.04),(0,4,0.02),(0,5,0.04),(0,7,0.04),(1,2,0.04),(1,4,0.04),(1,5,0.02),(1,6,0.04),(2,3,0.04),(2,5,0.04),(2,6,0.02),(2,7,0.04),(3,4,0.04),(3,6,0.04),(3,7,0.02),(4,5,0.04),(4,7,0.04),(5,6,0.04),(6,7,0.04)],0.0).unwrap();
    let sources=[0,1,3];let receivers=[0,1,4,6];let h=2;
    let gens=vec![vec![1,2,3,4,5,6,7,0],vec![0,7,6,5,4,3,2,1]];
    let events=[Event{source:0,delay:0,gain:0.5},Event{source:3,delay:1,gain:-1.5},Event{source:3,delay:0,gain:0.25},Event{source:1,delay:0,gain:-0.2},Event{source:1,delay:0,gain:-0.6666666666666666},Event{source:3,delay:1,gain:0.75},Event{source:1,delay:0,gain:1.5},Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.2}];
    let want=[0.6333333333333333,0.6333333333333333,0.0,0.0,1.188,1.178,0.048,0.035333333333333335];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,12);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,12);assert_eq!(p.stats().omitted_samples,12);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,5);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,5);assert_eq!(p.stats().omitted_samples,5);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:0,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[1.0,0.0,0.0,0.0,1.82,0.04,0.02,0.0]);
        let zeros: &[usize] = &[1,2,3,7]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:1,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,1.0,0.0,0.0,0.04,1.82,0.04,0.04]);
        let zeros: &[usize] = &[0,2,3]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.04,0.0,0.04,0.04]);
        let zeros: &[usize] = &[0,1,2,3,5]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_02(){
    let model=Model::new(7,&[(0,1,0.03),(0,2,0.02),(0,3,0.02),(0,4,0.03),(1,2,0.03),(1,3,0.02),(1,4,0.02),(2,3,0.03),(2,4,0.02),(3,4,0.03)],0.0).unwrap();
    let sources=[3,5,6];let receivers=[1];let h=8;
    let gens=vec![vec![1,2,3,4,0,5,6],vec![0,4,3,2,1,5,6],vec![0,1,2,3,4,6,5]];
    let events=[Event{source:3,delay:3,gain:0.0},Event{source:5,delay:6,gain:-0.75},Event{source:3,delay:0,gain:0.3333333333333333},Event{source:3,delay:0,gain:-0.2}];
    let want=[0.0,0.0026666666666666666,0.010413333333333333,0.025168666666666666,0.04818776,0.07992298566666667,0.11996743930333334,0.16707810327633332];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,3);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,3);assert_eq!(p.stats().omitted_samples,17);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,2);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,2);assert_eq!(p.stats().omitted_samples,9);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.02,0.0781,0.188765,0.3614082,0.5994223925,0.899755794775,1.2530857745725]);
        let zeros: &[usize] = &[0]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:5,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0]);
        let zeros: &[usize] = &[0,1,2,3,4,5,6,7]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:6,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0]);
        let zeros: &[usize] = &[0,1,2,3,4,5,6,7]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_03(){
    let model=Model::new(6,&[(0,2,0.03),(0,3,0.02),(0,5,0.02),(1,2,0.04),(1,5,0.01),(2,3,0.03),(2,4,0.04),(3,4,0.02),(4,5,0.02)],0.0).unwrap();
    let sources=[5];let receivers=[1,2,3];let h=2;
    let gens=vec![vec![0,1,2,3,4,5]];
    let events=[Event{source:5,delay:1,gain:-1.0},Event{source:5,delay:0,gain:0.75},Event{source:5,delay:0,gain:0.3333333333333333},Event{source:5,delay:0,gain:-0.2}];
    let want=[0.0,0.0,0.0,0.008833333333333334,0.0,0.0];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,3);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,3);assert_eq!(p.stats().omitted_samples,5);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,3);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,3);assert_eq!(p.stats().omitted_samples,5);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:5,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.01,0.0,0.0]);
        let zeros: &[usize] = &[0,1,2,4,5]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_04(){
    let model=Model::new(6,&[],0.5).unwrap();
    let sources=[3,5];let receivers=[0,1,2,3,4];let h=8;
    let gens=vec![vec![1,2,3,4,5,0],vec![0,5,4,3,2,1]];
    let events=[Event{source:3,delay:5,gain:0.3333333333333333},Event{source:3,delay:3,gain:0.0},Event{source:5,delay:4,gain:-0.6666666666666666},Event{source:3,delay:2,gain:0.4},Event{source:5,delay:5,gain:1.0},Event{source:5,delay:0,gain:-1.5},Event{source:3,delay:7,gain:0.5},Event{source:3,delay:0,gain:0.3333333333333333},Event{source:3,delay:0,gain:-0.2}];
    let want=[0.0,0.0,0.0,0.13333333333333333,0.0,0.0,0.0,0.0,0.26666666666666666,0.0,0.0,0.0,0.0,0.8,0.0,0.0,0.0,0.0,1.3333333333333333,0.0,0.0,0.0,0.0,1.8666666666666667,0.0,0.0,0.0,0.0,2.7333333333333334,0.0,0.0,0.0,0.0,3.6,0.0,0.0,0.0,0.0,4.966666666666667,0.0];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,10);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,10);assert_eq!(p.stats().omitted_samples,72);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,4);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,4);assert_eq!(p.stats().omitted_samples,24);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0,2.0,0.0,0.0,0.0,0.0,3.0,0.0,0.0,0.0,0.0,4.0,0.0,0.0,0.0,0.0,5.0,0.0,0.0,0.0,0.0,6.0,0.0,0.0,0.0,0.0,7.0,0.0,0.0,0.0,0.0,8.0,0.0]);
        let zeros: &[usize] = &[0,1,2,4,5,6,7,9,10,11,12,14,15,16,17,19,20,21,22,24,25,26,27,29,30,31,32,34,35,36,37,39]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:5,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0]);
        let zeros: &[usize] = &[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_05(){
    let model=Model::new(6,&[(0,2,0.01),(1,3,0.01),(4,5,0.03)],0.5).unwrap();
    let sources=[0,3,5];let receivers=[1,3,5];let h=3;
    let gens=vec![vec![1,2,3,0,4,5],vec![0,3,2,1,4,5],vec![0,1,2,3,5,4]];
    let events=[Event{source:3,delay:1,gain:-0.5},Event{source:5,delay:2,gain:0.0},Event{source:0,delay:0,gain:-1.0},Event{source:3,delay:2,gain:-3.0},Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.2}];
    let want=[0.0,0.0,0.0,0.0,-0.5,0.0,-0.00505,-3.99495,0.0];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,9);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,9);assert_eq!(p.stats().omitted_samples,19);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,5);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,5);assert_eq!(p.stats().omitted_samples,7);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:0,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0]);
        let zeros: &[usize] = &[0,1,2,3,4,5,6,7,8]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,1.0,0.0,0.0101,1.9899,0.0,0.04019598,2.95980402,0.0]);
        let zeros: &[usize] = &[0,2,5,8]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:5,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,1.0,0.0,0.0,1.9691,0.0,0.0,2.87830962]);
        let zeros: &[usize] = &[0,1,3,4,6,7]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_06(){
    let model=Model::new(6,&[(0,1,0.01),(0,3,0.01),(0,4,0.04),(1,3,0.02),(1,4,0.01),(2,3,0.03),(2,4,0.01),(3,5,0.01),(4,5,0.03)],0.5).unwrap();
    let sources=[0,1,5];let receivers=[0,5];let h=2;
    let gens=vec![vec![0,1,2,3,4,5]];
    let events=[Event{source:5,delay:0,gain:-0.5},Event{source:5,delay:0,gain:-0.5},Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.2}];
    let want=[0.13333333333333333,-1.0,0.25895666666666667,-1.9587866666666667];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,6);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,6);assert_eq!(p.stats().omitted_samples,4);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,5);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,5);assert_eq!(p.stats().omitted_samples,3);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:0,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[1.0,0.0,1.9373,-0.00065]);
        let zeros: &[usize] = &[1]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:1,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0102,-0.00025]);
        let zeros: &[usize] = &[0,1]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:5,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,1.0,-0.00065,1.9587]);
        let zeros: &[usize] = &[0]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_07(){
    let model=Model::new(4,&[(0,1,0.04),(0,3,0.04),(1,2,0.04),(2,3,0.04)],0.25).unwrap();
    let sources=[0,1,2,3];let receivers=[0,3];let h=10;
    let gens=vec![vec![1,2,3,0],vec![0,3,2,1]];
    let events=[Event{source:2,delay:6,gain:-0.3333333333333333},Event{source:0,delay:8,gain:-1.0},Event{source:1,delay:1,gain:0.5},Event{source:3,delay:0,gain:0.0},Event{source:0,delay:6,gain:-3.0},Event{source:3,delay:7,gain:-1.0},Event{source:2,delay:7,gain:-0.3333333333333333},Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.2}];
    let want=[0.13333333333333333,0.0,0.25568,0.005546666666666667,0.37822020266666667,0.020863701333333335,0.5112169586688,0.05027893609813333,0.6619568794300142,0.0990929410908706,0.8332871169567967,0.17401496396353555,-1.9769876246807783,0.2829861161974588,-4.528270464376156,-0.704324110418576,-7.656647097592836,-1.8276408262100594,-10.170852671850822,-3.13665070637792];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,8);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,8);assert_eq!(p.stats().omitted_samples,6);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,3);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,3);assert_eq!(p.stats().omitted_samples,2);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:0,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[1.0,0.0,1.9176,0.0416,2.68065152,0.15947776,3.236085590016,0.375618420736,3.556107517965107,0.6956561762615296,3.6409427161952395,1.1079367440571406,3.5178300246798857,1.5854566376416435,3.2365091260226646,2.090356546722577,2.8619513178440683,2.5802211264288735,2.465461033650565,3.0151369106974055]);
        let zeros: &[usize] = &[1]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:1,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0416,-0.0008,0.15947776,0.00039296,0.375618420736,0.012677568512,0.6956561762615296,0.0525801295118336,1.1079367440571406,0.1431837956904793,1.5854566376416435,0.31125670003682737,2.090356546722577,0.5827777805321818,2.5802211264288735,0.9776064292981846,3.0151369106974055,1.504265144954624]);
        let zeros: &[usize] = &[0,1]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:2,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,-0.0008,0.0416,0.00039296,0.15947776,0.012677568512,0.375618420736,0.0525801295118336,0.6956561762615296,0.1431837956904793,1.1079367440571406,0.31125670003682737,1.5854566376416435,0.5827777805321818,2.090356546722577,0.9776064292981846,2.5802211264288735,1.504265144954624,3.0151369106974055]);
        let zeros: &[usize] = &[0,1]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,1.0,0.0416,1.9176,0.15947776,2.68065152,0.375618420736,3.236085590016,0.6956561762615296,3.556107517965107,1.1079367440571406,3.6409427161952395,1.5854566376416435,3.5178300246798857,2.090356546722577,3.2365091260226646,2.5802211264288735,2.8619513178440683,3.0151369106974055,2.465461033650565]);
        let zeros: &[usize] = &[0]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_08(){
    let model=Model::new(6,&[(0,2,0.04),(1,3,0.04),(4,5,0.03)],0.25).unwrap();
    let sources=[3,4];let receivers=[0,1,2,3,4,5];let h=4;
    let gens=vec![vec![1,2,3,0,4,5],vec![0,3,2,1,4,5],vec![0,1,2,3,5,4]];
    let events=[Event{source:3,delay:3,gain:0.25},Event{source:4,delay:0,gain:-0.2},Event{source:3,delay:0,gain:-1.0},Event{source:3,delay:1,gain:-3.0},Event{source:3,delay:2,gain:-1.0},Event{source:3,delay:1,gain:-1.0},Event{source:4,delay:0,gain:-3.0},Event{source:3,delay:0,gain:0.3333333333333333},Event{source:3,delay:0,gain:-0.2}];
    let want=[0.0,0.0,0.0,-0.8666666666666667,-3.2,0.0,0.0,-0.03536,0.0,-5.697973333333334,-6.30256,-0.09744,0.0,-0.301754624,0.0,-11.298245376,-9.216174096,-0.383825904,0.0,-1.0168060706816,0.0,-16.199860595985065,-11.8608431895536,-0.9391568104464];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,12);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,12);assert_eq!(p.stats().omitted_samples,34);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,6);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,6);assert_eq!(p.stats().omitted_samples,10);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0408,0.0,1.9592,0.0,0.0,0.0,0.15987072,0.0,2.84012928,0.0,0.0,0.0,0.388295989248,0.0,3.611704010752,0.0,0.0]);
        let zeros: &[usize] = &[0,1,2,4,5,6,8,10,11,12,14,16,17,18,20,22,23]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:4,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0,0.0,1.96955,0.03045,0.0,0.0,0.0,0.0,2.880054405,0.119945595,0.0,0.0,0.0,0.0,3.7065134967355,0.2934865032645]);
        let zeros: &[usize] = &[0,1,2,3,5,6,7,8,9,12,13,14,15,18,19,20,21]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_09(){
    let model=Model::new(7,&[(0,1,0.04),(0,3,0.02),(0,6,0.01),(2,3,0.02),(2,4,0.03),(2,5,0.02),(2,6,0.02),(4,5,0.03),(4,6,0.03)],0.0).unwrap();
    let sources=[0,1,2,3,4,5,6];let receivers=[4];let h=2;
    let gens=vec![vec![0,1,2,3,4,5,6]];
    let events=[Event{source:0,delay:1,gain:-0.25},Event{source:0,delay:1,gain:-1.0},Event{source:6,delay:0,gain:0.75},Event{source:4,delay:0,gain:-0.5},Event{source:6,delay:1,gain:0.25},Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.2}];
    let want=[-0.5,-0.9325];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,7);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,7);assert_eq!(p.stats().omitted_samples,9);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,7);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,7);assert_eq!(p.stats().omitted_samples,9);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:0,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0]);
        let zeros: &[usize] = &[0,1]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:1,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0]);
        let zeros: &[usize] = &[0,1]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:2,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.03]);
        let zeros: &[usize] = &[0]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0]);
        let zeros: &[usize] = &[0,1]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:4,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[1.0,1.91]);
        let zeros: &[usize] = &[]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:5,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.03]);
        let zeros: &[usize] = &[0]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:6,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.03]);
        let zeros: &[usize] = &[0]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_10(){
    let model=Model::new(5,&[(0,1,0.04),(0,4,0.04),(1,2,0.04),(2,3,0.04),(3,4,0.04)],0.5).unwrap();
    let sources=[0,1,2,3,4];let receivers=[1];let h=6;
    let gens=vec![vec![1,2,3,4,0],vec![0,4,3,2,1]];
    let events=[Event{source:2,delay:2,gain:0.0},Event{source:1,delay:2,gain:0.0},Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.2}];
    let want=[0.0,0.00576,0.022053973333333334,0.051842097493333336,0.09573464216917334,0.1518350733025007];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,5);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,5);assert_eq!(p.stats().omitted_samples,4);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,3);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,3);assert_eq!(p.stats().omitted_samples,2);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:0,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0432,0.1654048,0.3888157312,0.7180098162688,1.1387630497687553]);
        let zeros: &[usize] = &[0]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:1,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[1.0,1.9152,2.6717248,3.2159803392,3.5211093142528,3.589649970740019]);
        let zeros: &[usize] = &[]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:2,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0432,0.1654048,0.3888157312,0.7180098162688,1.1387630497687553]);
        let zeros: &[usize] = &[0]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,-0.0008,-0.0012672,0.0031940992,0.0214355266048,0.0664119648612352]);
        let zeros: &[usize] = &[0]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:4,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,-0.0008,-0.0012672,0.0031940992,0.0214355266048,0.0664119648612352]);
        let zeros: &[usize] = &[0]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_11(){
    let model=Model::new(5,&[(3,4,0.02)],0.0).unwrap();
    let sources=[0];let receivers=[3];let h=3;
    let gens=vec![vec![1,2,0,3,4],vec![0,2,1,3,4],vec![0,1,2,4,3]];
    let events=[Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.25},Event{source:0,delay:1,gain:0.3333333333333333},Event{source:0,delay:0,gain:2.0},Event{source:0,delay:0,gain:-0.25},Event{source:0,delay:1,gain:-1.0},Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.2}];
    let want=[0.0,0.0,0.0];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,1);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,1);assert_eq!(p.stats().omitted_samples,3);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,1);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,1);assert_eq!(p.stats().omitted_samples,3);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),true);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:0,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0]);
        let zeros: &[usize] = &[0,1,2]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_12(){
    let model=Model::new(8,&[(0,2,0.02),(0,6,0.02),(0,7,0.01),(1,2,0.04),(1,3,0.02),(1,4,0.02),(1,5,0.01),(2,3,0.04),(2,4,0.02),(2,6,0.04),(3,4,0.03),(3,5,0.02),(3,6,0.01),(3,7,0.02),(4,5,0.04),(4,6,0.02),(4,7,0.03),(5,7,0.02),(6,7,0.04)],0.5).unwrap();
    let sources=[0,1,2,3,4,5,6,7];let receivers=[0,1,3,4,6,7];let h=1;
    let gens=vec![vec![0,1,2,3,4,5,6,7]];
    let events=[Event{source:4,delay:0,gain:-0.3333333333333333},Event{source:4,delay:0,gain:-0.6},Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.2}];
    let want=[0.13333333333333333,0.0,0.0,-0.9333333333333333,0.0,0.0];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,48);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,48);assert_eq!(p.stats().omitted_samples,42);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,33);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,33);assert_eq!(p.stats().omitted_samples,27);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:0,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[1.0,0.0,0.0,0.0,0.0,0.0]);
        let zeros: &[usize] = &[1,2,3,4,5]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:1,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,1.0,0.0,0.0,0.0,0.0]);
        let zeros: &[usize] = &[0,2,3,4,5]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:2,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,0.0]);
        let zeros: &[usize] = &[0,1,2,3,4,5]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,1.0,0.0,0.0,0.0]);
        let zeros: &[usize] = &[0,1,3,4,5]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:4,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,1.0,0.0,0.0]);
        let zeros: &[usize] = &[0,1,2,4,5]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:5,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,0.0]);
        let zeros: &[usize] = &[0,1,2,3,4,5]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:6,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,1.0,0.0]);
        let zeros: &[usize] = &[0,1,2,3,5]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:7,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,1.0]);
        let zeros: &[usize] = &[0,1,2,3,4]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_13(){
    let model=Model::new(7,&[(0,1,0.04),(0,2,0.02),(0,5,0.02),(0,6,0.04),(1,2,0.04),(1,3,0.02),(1,6,0.02),(2,3,0.04),(2,4,0.02),(3,4,0.04),(3,5,0.02),(4,5,0.04),(4,6,0.02),(5,6,0.04)],0.25).unwrap();
    let sources=[0,1,2,3,4];let receivers=[2,3];let h=3;
    let gens=vec![vec![1,2,3,4,5,6,0],vec![0,6,5,4,3,2,1]];
    let events=[Event{source:3,delay:2,gain:0.3333333333333333},Event{source:0,delay:0,gain:0.5},Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.2}];
    let want=[0.0,0.0,0.013173333333333334,-0.00031666666666666665,0.050487965333333336,0.3334995453333333];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,10);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,10);assert_eq!(p.stats().omitted_samples,8);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,4);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,4);assert_eq!(p.stats().omitted_samples,3);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:0,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0208,-0.0005,0.07971784,0.00026244]);
        let zeros: &[usize] = &[0,1]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:1,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.042,0.0208,0.15926025,0.07971784]);
        let zeros: &[usize] = &[0,1]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:2,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[1.0,0.0,1.8754,0.042,2.52151894,0.15926025]);
        let zeros: &[usize] = &[1]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,1.0,0.042,1.8754,0.15926025,2.52151894]);
        let zeros: &[usize] = &[0]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:4,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0208,0.042,0.07971784,0.15926025]);
        let zeros: &[usize] = &[0,1]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_14(){
    let model=Model::new(7,&[(0,1,0.03),(0,4,0.03),(1,2,0.03),(2,3,0.03),(3,4,0.03),(5,6,0.01)],0.0).unwrap();
    let sources=[3];let receivers=[0,1,3,4,5,6];let h=3;
    let gens=vec![vec![1,2,3,4,0,5,6],vec![0,4,3,2,1,5,6],vec![0,1,2,3,4,6,5]];
    let events=[Event{source:3,delay:1,gain:-0.6666666666666666},Event{source:3,delay:1,gain:3.0},Event{source:3,delay:2,gain:0.6666666666666666},Event{source:3,delay:0,gain:0.3333333333333333},Event{source:3,delay:0,gain:-0.2}];
    let want=[0.0,0.0,0.13333333333333333,0.0,0.0,0.0,0.0,0.0,2.592,0.004,0.0,0.0,0.00012,0.00012,5.562053333333333,0.08552,0.0,0.0];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,6);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,6);assert_eq!(p.stats().omitted_samples,11);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,4);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,4);assert_eq!(p.stats().omitted_samples,6);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,1.0,0.0,0.0,0.0,0.0,0.0,1.94,0.03,0.0,0.0,0.0009,0.0009,2.7654,0.1164,0.0,0.0]);
        let zeros: &[usize] = &[0,1,3,4,5,6,7,10,11,16,17]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_15(){
    let model=Model::new(8,&[(0,2,0.03),(0,4,0.03),(0,5,0.01),(0,6,0.01),(0,7,0.01),(1,2,0.04),(1,4,0.01),(1,6,0.01),(2,3,0.02),(2,4,0.03),(2,6,0.01),(4,5,0.02),(4,6,0.03),(5,6,0.04),(5,7,0.01),(6,7,0.04)],0.5).unwrap();
    let sources=[0,1,2,3,4,5,7];let receivers=[0,1,2,3,5,7];let h=8;
    let gens=vec![vec![0,1,2,3,4,5,6,7]];
    let events=[Event{source:3,delay:4,gain:-3.0},Event{source:3,delay:0,gain:-0.75},Event{source:0,delay:1,gain:-0.4},Event{source:3,delay:7,gain:0.0},Event{source:0,delay:6,gain:-0.3333333333333333},Event{source:1,delay:2,gain:-0.4},Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.2}];
    let want=[0.13333333333333333,0.0,0.0,-0.75,0.0,0.0,-0.14578833333333333,0.00019333333333333333,-0.011751666666666667,-1.48474,0.0013733333333333334,0.0014,-0.41079467233333333,-0.39936658216666665,-0.05838507366666667,-2.189401814,0.00131000075,0.0012576649166666668,-0.6375043890994166,-0.775172709050075,-0.1746364838648,-2.8503734474426667,-0.002777499557654167,-0.0031031727210125,-0.8084880051478514,-1.108576160486429,-0.3829541105811768,-6.456445358868566,-0.013537711340493875,-0.01408082996314386,-0.9151151818217885,-1.3869558551863561,-0.753709959594174,-9.938329952573737,-0.033874337964095474,-0.03378661214365158,-1.2953573387613277,-1.60896820870637,-1.3288582874910098,-13.232792340142844,-0.06704949970565674,-0.06408404035437569,-1.6033944571583425,-1.7863473437608208,-2.126014254851995,-16.28473870156739,-0.12027496338860802,-0.11026499248092922];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,42);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,42);assert_eq!(p.stats().omitted_samples,40);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,27);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,27);assert_eq!(p.stats().omitted_samples,23);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:0,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[1.0,0.0,0.0,0.0,0.0,0.0,1.9049,-0.0008,0.0328,-0.0003,0.0103,0.0105,2.631092945,-0.001211285,0.12460021,-0.00047058,0.040569165,0.040849715,3.11644274142625,0.00345151179975,0.289620054549,0.001217213275,0.09925086540775,0.09828354686475,3.3274461852037693,0.02200847506472924,0.5269368327472638,0.0080732185838052,0.19303339092562286,0.18729042082088185,3.2626734550420533,0.06696071757720794,0.8201475216467585,0.024905640479095072,0.32640614073882107,0.30940388360999704,2.952101116903121,0.15293621723368755,1.1399506146795102,0.0575686075187076,0.5013108387303403,0.4634178647830073,2.452517944174912,0.2942476955837274,1.4492186504020395,0.11220507924159905,0.716890819424508,0.6459536648639852]);
        let zeros: &[usize] = &[1,2,3,4,5]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:1,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,1.0,0.0,0.0,0.0,0.0,-0.0008,1.9373,0.0436,-0.0004,-0.0003,-0.0002,-0.001211285,2.755249625,0.165957065,-0.00063323,-0.00051176,-0.000344225,0.00345151179975,3.40852997336725,0.38685478125325,0.0015965661645,0.0010294570215,0.00066913304025,0.02200847506472924,3.8670157093889355,0.7065290368262706,0.010706892144657126,0.00766361327239305,0.005056810562659188,0.06696071757720794,4.117777969423795,1.1050049418618293,0.033158095320700735,0.024545651891695754,0.016259758473866133,0.15293621723368755,4.165063122353852,1.5450769791769188,0.07689176473476134,0.05848506351482889,0.03887696960664849,0.2942476955837274,4.028374165720636,1.9784188922175028,0.15036221779843306,0.11747810902391279,0.07843131590950654]);
        let zeros: &[usize] = &[0,2,3,4,5]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:2,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,1.0,0.0,0.0,0.0,0.0328,0.0436,1.8596,0.0215,-0.00065,-0.00035,0.12460021,0.165957065,2.46274876,0.08250458,-0.0009698275,-0.0005660825,0.289620054549,0.38685478125325,2.737768058083,0.194629876184,0.002866664559375,0.001342818827625,0.5269368327472638,0.7065290368262706,2.6695022283922762,0.3613086761705048,0.01800389728506808,0.009252754369064944,0.8201475216467585,1.1050049418618293,2.3014522385877205,0.5773950891736039,0.05445842528466645,0.02892046548722794,1.1399506146795102,1.5450769791769188,1.7275450862602268,0.830223119189866,0.12377300709605478,0.06757284237227093,1.4492186504020395,1.9784188922175028,1.075041188480909,1.1019176316494192,0.23698513758363368,0.1331335807994207]);
        let zeros: &[usize] = &[0,1,3,4,5]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,1.0,0.0,0.0,-0.0003,-0.0004,0.0215,1.9796,0.0,0.0,-0.00047058,-0.00063323,0.08250458,2.91927876,-2.7705e-05,-1.4715e-05,0.001217213275,0.0015965661645,0.194629876184,3.801178632728,-0.00012895696175,-6.965381825e-05,0.0080732185838052,0.010706892144657126,0.3613086761705048,4.609717592937431,-0.0002935271544752125,-0.0001637902310736375,0.024905640479095072,0.033158095320700735,0.5773950891736039,5.3319770543177265,-0.000306643266103372,-0.0001911443370687354,0.0575686075187076,0.07689176473476134,0.830223119189866,5.957849148572228,0.00046154435362197576,0.000177275097396676,0.11220507924159905,0.15036221779843306,1.1019176316494192,6.479963732639791,0.0032951297088595092,0.0016400799308371693]);
        let zeros: &[usize] = &[0,1,2,4,5,10,11]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:4,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,0.0,0.03245,0.01015,0.03295,-0.0003,0.02125,-0.00085,0.1241535975,0.0404138975,0.1247665275,-0.000463925,0.0822266525,-0.0012504375,0.291505771863875,0.100218654548875,0.288701343028625,0.00124663091125,0.196159956514875,0.003827407557125,0.5373663260972905,0.1978286178914756,0.522242889928388,0.008133273453023988,0.36913946692240446,0.02370468661646223,0.8500745883750158,0.33943088941138494,0.8071896614844988,0.02494256920874854,0.599036582530094,0.07131751175370411,1.204788214846715,0.5280314982695968,1.1129173431671924,0.05737238221796908,0.875411891868112,0.1613490379723186,1.566976919717832,0.7623650646681795,1.4022364773933609,0.11128431093812834,1.1804834786273355,0.30749228183122596]);
        let zeros: &[usize] = &[0,1,2,3,4,5]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:5,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,1.0,0.0,0.0103,-0.0003,-0.00065,0.0,1.9157,0.00985,0.040569165,-0.00051176,-0.0009698275,-2.7705e-05,2.6724845,0.0399608625,0.09925086540775,0.0010294570215,0.002866664559375,-0.00012895696175,3.21382899055975,0.101520906537625,0.19303339092562286,0.00766361327239305,0.01800389728506808,-0.0002935271544752125,3.5073391412677037,0.20611039928288638,0.32640614073882107,0.024545651891695754,0.05445842528466645,-0.000306643266103372,3.5476805544391445,0.36461071680190826,0.5013108387303403,0.05848506351482889,0.12377300709605478,0.00046154435362197576,3.356107143252009,0.5854948346486702,0.716890819424508,0.11747810902391279,0.23698513758363368,0.0032951297088595092,2.976778236793591,0.8727700387058528]);
        let zeros: &[usize] = &[0,1,2,3,5,9]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:7,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,1.0,0.0105,-0.0002,-0.00035,0.0,0.00985,1.9373,0.040849715,-0.000344225,-0.0005660825,-1.4715e-05,0.0399608625,2.75525351,0.09828354686475,0.00066913304025,0.001342818827625,-6.965381825e-05,0.101520906537625,3.40854386381875,0.18729042082088185,0.005056810562659188,0.009252754369064944,-0.0001637902310736375,0.20611039928288638,3.867028954939199,0.30940388360999704,0.016259758473866133,0.02892046548722794,-0.0001911443370687354,0.36461071680190826,4.117723908285996,0.4634178647830073,0.03887696960664849,0.06757284237227093,0.000177275097396676,0.5854948346486702,4.1647767617937514,0.6459536648639852,0.07843131590950654,0.1331335807994207,0.0016400799308371693,0.8727700387058528,4.02758968206803]);
        let zeros: &[usize] = &[0,1,2,3,4,9]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_16(){
    let model=Model::new(8,&[(0,4,0.01),(1,5,0.01),(2,6,0.01),(3,7,0.01)],0.25).unwrap();
    let sources=[0,1,2,4,5,6];let receivers=[2,3,6];let h=4;
    let gens=vec![vec![1,2,3,4,5,6,7,0],vec![0,7,6,5,4,3,2,1]];
    let events=[Event{source:1,delay:1,gain:-0.2},Event{source:0,delay:2,gain:0.75},Event{source:2,delay:3,gain:0.0},Event{source:4,delay:1,gain:-0.6},Event{source:6,delay:3,gain:0.25},Event{source:4,delay:3,gain:0.0},Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.2}];
    let want=[0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.25];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,18);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,18);assert_eq!(p.stats().omitted_samples,58);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,5);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,5);assert_eq!(p.stats().omitted_samples,13);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:0,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0]);
        let zeros: &[usize] = &[0,1,2,3,4,5,6,7,8,9,10,11]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:1,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0]);
        let zeros: &[usize] = &[0,1,2,3,4,5,6,7,8,9,10,11]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:2,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[1.0,0.0,0.0,1.98995,0.0,0.01005,2.960002005,0.0,0.039997995,3.9007079696995,0.0,0.0992920303005]);
        let zeros: &[usize] = &[1,2,4,7,10]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:4,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0]);
        let zeros: &[usize] = &[0,1,2,3,4,5,6,7,8,9,10,11]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:5,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0]);
        let zeros: &[usize] = &[0,1,2,3,4,5,6,7,8,9,10,11]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:6,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,1.0,0.01005,0.0,1.98995,0.039997995,0.0,2.960002005,0.0992920303005,0.0,3.9007079696995]);
        let zeros: &[usize] = &[0,1,4,7,10]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_17(){
    let model=Model::new(6,&[(4,5,0.02)],0.25).unwrap();
    let sources=[0,2,4];let receivers=[0,1,2,3,4,5];let h=2;
    let gens=vec![vec![1,2,3,0,4,5],vec![0,3,2,1,4,5],vec![0,1,2,3,5,4]];
    let events=[Event{source:4,delay:1,gain:-0.75},Event{source:0,delay:1,gain:0.5},Event{source:2,delay:0,gain:0.4},Event{source:0,delay:0,gain:-1.0},Event{source:0,delay:1,gain:-3.0},Event{source:4,delay:0,gain:1.5},Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.2}];
    let want=[-0.8666666666666667,0.0,0.4,0.0,1.5,0.0,-4.233333333333333,0.0,0.8,0.0,2.2197,0.0303];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,18);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,18);assert_eq!(p.stats().omitted_samples,29);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,6);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,6);assert_eq!(p.stats().omitted_samples,7);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:0,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[1.0,0.0,0.0,0.0,0.0,0.0,2.0,0.0,0.0,0.0,0.0,0.0]);
        let zeros: &[usize] = &[1,2,3,4,5,7,8,9,10,11]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:2,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,1.0,0.0,0.0,0.0,0.0,0.0,2.0,0.0,0.0,0.0]);
        let zeros: &[usize] = &[0,1,3,4,5,6,7,9,10,11]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:4,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0,0.0,1.9798,0.0202]);
        let zeros: &[usize] = &[0,1,2,3,5,6,7,8,9]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_18(){
    let model=Model::new(5,&[(0,2,0.03),(0,3,0.02),(0,4,0.01),(1,2,0.04),(2,3,0.03),(3,4,0.02)],0.25).unwrap();
    let sources=[0,3];let receivers=[0,1,3];let h=2;
    let gens=vec![vec![0,1,2,3,4]];
    let events=[Event{source:0,delay:1,gain:0.0},Event{source:0,delay:0,gain:0.75},Event{source:3,delay:1,gain:0.6},Event{source:3,delay:0,gain:1.0},Event{source:0,delay:0,gain:0.75},Event{source:0,delay:1,gain:0.0},Event{source:3,delay:1,gain:-2.0},Event{source:3,delay:0,gain:0.0},Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.2}];
    let want=[1.6333333333333333,0.0,1.0,3.187,-0.00079,0.5616291666666666];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,6);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,6);assert_eq!(p.stats().omitted_samples,4);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,5);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,5);assert_eq!(p.stats().omitted_samples,3);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:0,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[1.0,0.0,0.0,1.93875,-0.0003,0.020375]);
        let zeros: &[usize] = &[1,2]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,1.0,0.020375,-0.0003,1.92835]);
        let zeros: &[usize] = &[0,1]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_19(){
    let model=Model::new(7,&[(0,1,0.04),(0,2,0.02),(0,3,0.04),(0,4,0.04),(0,5,0.02),(0,6,0.04),(1,2,0.04),(1,3,0.02),(1,4,0.04),(1,5,0.04),(1,6,0.02),(2,3,0.04),(2,4,0.02),(2,5,0.04),(2,6,0.04),(3,4,0.04),(3,5,0.02),(3,6,0.04),(4,5,0.04),(4,6,0.02),(5,6,0.04)],0.5).unwrap();
    let sources=[0,1,2,3,4,6];let receivers=[1,5,6];let h=3;
    let gens=vec![vec![1,2,3,4,5,6,0],vec![0,6,5,4,3,2,1]];
    let events=[Event{source:1,delay:0,gain:-0.6666666666666666},Event{source:4,delay:2,gain:2.0},Event{source:2,delay:0,gain:-0.5},Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.2}];
    let want=[-0.6666666666666666,0.0,0.0,-1.2009866666666666,-0.05019333333333333,-0.030486666666666665,-1.5047088146666667,-0.18479417066666667,-0.11617415466666667];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,18);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,18);assert_eq!(p.stats().omitted_samples,16);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,4);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,4);assert_eq!(p.stats().omitted_samples,3);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:0,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0456,0.0208,0.0456,0.16785444,0.08200672,0.16785444]);
        let zeros: &[usize] = &[0,1,2]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:1,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[1.0,0.0,0.0,1.7764,0.0454,0.0208,2.16474328,0.1677672,0.08200672]);
        let zeros: &[usize] = &[1,2]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:2,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0456,0.0454,0.0454,0.16785444,0.1677672,0.1677672]);
        let zeros: &[usize] = &[0,1,2]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0208,0.0208,0.0454,0.08200672,0.08200672,0.1677672]);
        let zeros: &[usize] = &[0,1,2]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:4,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0454,0.0456,0.0208,0.1677672,0.16785444,0.08200672]);
        let zeros: &[usize] = &[0,1,2]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:6,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,1.0,0.0208,0.0456,1.7764,0.08200672,0.16785444,2.16474328]);
        let zeros: &[usize] = &[0,1]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_20(){
    let model=Model::new(8,&[(0,2,0.02),(0,3,0.02),(0,4,0.02),(1,3,0.02),(1,4,0.02),(1,5,0.02),(2,4,0.02),(2,5,0.02),(3,5,0.02),(6,7,0.04)],0.5).unwrap();
    let sources=[0,1,2,3,4,5,6,7];let receivers=[0,1,2,4,5,7];let h=6;
    let gens=vec![vec![1,2,3,4,5,0,6,7],vec![0,5,4,3,2,1,6,7],vec![0,1,2,3,4,5,7,6]];
    let events=[Event{source:5,delay:2,gain:0.0},Event{source:3,delay:3,gain:-2.0},Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.2}];
    let want=[0.13333333333333333,0.0,0.0,0.0,0.0,0.0,0.25834666666666667,-5.333333333333333e-05,0.0028,0.0028,-5.333333333333333e-05,0.0,0.367416736,-9.019733333333334e-05,0.01090712,0.01090712,-9.019733333333334e-05,0.0,0.45425029988053334,0.00018651202986666665,0.026272180816,0.026272180816,0.00018651202986666665,0.0,0.4719966391657041,-0.04063026036096683,0.0508822428348256,0.0508822428348256,-0.04063026036096683,0.0,0.3813522671004152,-0.15923790066394006,0.0839829335822398,0.0839829335822398,-0.15923790066394006,0.0];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,48);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,48);assert_eq!(p.stats().omitted_samples,122);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,7);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,7);assert_eq!(p.stats().omitted_samples,10);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:0,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[1.0,0.0,0.0,0.0,0.0,0.0,1.9376,-0.0004,0.021,0.021,-0.0004,0.0,2.75562552,-0.00067648,0.0818034,0.0818034,-0.00067648,0.0,3.406877249104,0.001398840224,0.19704135612,0.19704135612,0.001398840224,0.0,3.857974793742781,0.0102730472927488,0.375616821261192,0.375616821261192,0.0102730472927488,0.0,4.091951603253114,0.03276674502044957,0.6197248018667985,0.6197248018667985,0.03276674502044957,0.0]);
        let zeros: &[usize] = &[1,2,3,4,5,11,17,23,29,35]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:1,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,1.0,0.0,0.0,0.0,0.0,-0.0004,1.9376,-0.0004,0.0212,0.021,0.0,-0.00067648,2.75562552,-0.00067648,0.08212064,0.0818034,0.0,0.001398840224,3.406877249104,0.001398840224,0.196242358208,0.19704135612,0.0,0.0102730472927488,3.857974793742781,0.0102730472927488,0.3702454691493376,0.375616821261192,0.0,0.03276674502044957,4.091951603253114,0.03276674502044957,0.60306530297239,0.6197248018667985,0.0]);
        let zeros: &[usize] = &[0,2,3,4,5,11,17,23,29,35]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:2,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,1.0,0.0,0.0,0.0,0.021,-0.0004,1.9376,0.021,0.0212,0.0,0.0818034,-0.00067648,2.75562552,0.0818034,0.08212064,0.0,0.19704135612,0.001398840224,3.406877249104,0.19704135612,0.196242358208,0.0,0.375616821261192,0.0102730472927488,3.857974793742781,0.375616821261192,0.3702454691493376,0.0,0.6197248018667985,0.03276674502044957,4.091951603253114,0.6197248018667985,0.60306530297239,0.0]);
        let zeros: &[usize] = &[0,1,3,4,5,11,17,23,29,35]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,0.0,0.0212,0.021,-0.0004,-0.0004,0.021,0.0,0.08212064,0.0818034,-0.00067648,-0.00067648,0.0818034,0.0,0.196242358208,0.19704135612,0.001398840224,0.001398840224,0.19704135612,0.0,0.3702454691493376,0.375616821261192,0.0102730472927488,0.0102730472927488,0.375616821261192,0.0,0.60306530297239,0.6197248018667985,0.03276674502044957,0.03276674502044957,0.6197248018667985,0.0]);
        let zeros: &[usize] = &[0,1,2,3,4,5,11,17,23,29,35]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:4,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,1.0,0.0,0.0,0.021,0.0212,0.021,1.9376,-0.0004,0.0,0.0818034,0.08212064,0.0818034,2.75562552,-0.00067648,0.0,0.19704135612,0.196242358208,0.19704135612,3.406877249104,0.001398840224,0.0,0.375616821261192,0.3702454691493376,0.375616821261192,3.857974793742781,0.0102730472927488,0.0,0.6197248018667985,0.60306530297239,0.6197248018667985,4.091951603253114,0.03276674502044957,0.0]);
        let zeros: &[usize] = &[0,1,2,4,5,11,17,23,29,35]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:5,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,1.0,0.0,-0.0004,0.021,0.0212,-0.0004,1.9376,0.0,-0.00067648,0.0818034,0.08212064,-0.00067648,2.75562552,0.0,0.001398840224,0.19704135612,0.196242358208,0.001398840224,3.406877249104,0.0,0.0102730472927488,0.375616821261192,0.3702454691493376,0.0102730472927488,3.857974793742781,0.0,0.03276674502044957,0.6197248018667985,0.60306530297239,0.03276674502044957,4.091951603253114,0.0]);
        let zeros: &[usize] = &[0,1,2,3,5,11,17,23,29,35]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:6,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0416,0.0,0.0,0.0,0.0,0.0,0.16293888,0.0,0.0,0.0,0.0,0.0,0.395521245184,0.0,0.0,0.0,0.0,0.0,0.7615962427686912,0.0,0.0,0.0,0.0,0.0,1.2723064329550273]);
        let zeros: &[usize] = &[0,1,2,3,4,5,6,7,8,9,10,12,13,14,15,16,18,19,20,21,22,24,25,26,27,28,30,31,32,33,34]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:7,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0,0.0,1.9584,0.0,0.0,0.0,0.0,0.0,2.83706112,0.0,0.0,0.0,0.0,0.0,3.604478754816,0.0,0.0,0.0,0.0,0.0,4.238403757231309,0.0,0.0,0.0,0.0,0.0,4.727693567044973]);
        let zeros: &[usize] = &[0,1,2,3,4,6,7,8,9,10,12,13,14,15,16,18,19,20,21,22,24,25,26,27,28,30,31,32,33,34]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_21(){
    let model=Model::new(7,&[(0,1,0.03),(0,3,0.04),(0,5,0.01),(1,3,0.04),(1,5,0.03),(2,3,0.02),(2,4,0.02),(2,5,0.01),(2,6,0.03),(3,4,0.03),(3,5,0.03),(3,6,0.01),(4,5,0.02),(4,6,0.03),(5,6,0.03)],0.0).unwrap();
    let sources=[3,6];let receivers=[1,2,3,4,6];let h=4;
    let gens=vec![vec![0,1,2,3,4,5,6]];
    let events=[Event{source:6,delay:1,gain:1.0},Event{source:3,delay:0,gain:0.0},Event{source:3,delay:0,gain:0.3333333333333333},Event{source:3,delay:0,gain:-0.2}];
    let want=[0.0,0.0,0.13333333333333333,0.0,0.0,0.005333333333333333,0.0026666666666666666,0.244,0.004,1.0013333333333334,0.020173333333333335,0.04016,0.32392,0.04509333333333333,1.9052933333333333,0.0479136,0.1394312,0.37295226666666664,0.15026013333333332,2.6258756];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,10);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,10);assert_eq!(p.stats().omitted_samples,9);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,9);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,9);assert_eq!(p.stats().omitted_samples,8);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,1.0,0.0,0.0,0.04,0.02,1.83,0.03,0.01,0.1513,0.0762,2.3544,0.1132,0.0397,0.349602,0.177984,2.499392,0.260701,0.098067]);
        let zeros: &[usize] = &[0,1,3,4]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:6,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,1.0,0.0,0.03,0.01,0.03,1.9,0.0013,0.1157,0.0397,0.1155,2.6128,0.007508,0.274775,0.098067,0.273625,3.075082]);
        let zeros: &[usize] = &[0,1,2,3,5]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_22(){
    let model=Model::new(5,&[(0,2,0.03),(0,3,0.03),(1,3,0.03),(1,4,0.03),(2,4,0.03)],0.5).unwrap();
    let sources=[0,1,2,3,4];let receivers=[1,4];let h=8;
    let gens=vec![vec![1,2,3,4,0],vec![0,4,3,2,1]];
    let events=[Event{source:0,delay:7,gain:0.3333333333333333},Event{source:4,delay:5,gain:0.3333333333333333},Event{source:4,delay:5,gain:0.0},Event{source:1,delay:1,gain:0.75},Event{source:2,delay:2,gain:-0.6},Event{source:0,delay:0,gain:0.3333333333333333},Event{source:0,delay:0,gain:-0.2}];
    let want=[0.0,0.0,0.74994,-6e-05,1.45287354,0.02374854,2.06684544565875,0.07351771128375,2.5580687141459446,0.14841433864203843,2.903521841384477,0.5781773154725547,3.103053075310422,1.0026927525157794,3.1677285740245824,1.3956079252959268];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,10);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,10);assert_eq!(p.stats().omitted_samples,8);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,3);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,3);assert_eq!(p.stats().omitted_samples,2);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:0,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,-0.00045,-0.00045,-0.00076095,-0.00076095,0.001573608065625,0.001573608065625,0.011554671321147656,0.011554671321147656,0.03685107690691587,0.03685107690691587,0.08751759033497196,0.08751759033497196,0.1752648340699655,0.1752648340699655]);
        let zeros: &[usize] = &[0,1]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:1,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[1.0,0.0,1.9373,0.0318,2.755154175,0.1231838625,3.4080953617375,0.294378711065625,3.8660700390705736,0.5554103091435656,4.116955821411263,0.9046710123874523,4.167212384168093,1.3288762175809814,4.040622492044433,1.8044239199078183]);
        let zeros: &[usize] = &[1]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:2,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,-0.00045,0.0318,-0.00076095,0.1231838625,0.001573608065625,0.294378711065625,0.011554671321147656,0.5554103091435656,0.03685107690691587,0.9046710123874523,0.08751759033497196,1.3288762175809814,0.1752648340699655,1.8044239199078183]);
        let zeros: &[usize] = &[0,1]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:3,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0318,-0.00045,0.1231838625,-0.00076095,0.294378711065625,0.001573608065625,0.5554103091435656,0.011554671321147656,0.9046710123874523,0.03685107690691587,1.3288762175809814,0.08751759033497196,1.8044239199078183,0.1752648340699655]);
        let zeros: &[usize] = &[0,1]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:4,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,1.0,0.0318,1.9373,0.1231838625,2.755154175,0.294378711065625,3.4080953617375,0.5554103091435656,3.8660700390705736,0.9046710123874523,4.116955821411263,1.3288762175809814,4.167212384168093,1.8044239199078183,4.040622492044433]);
        let zeros: &[usize] = &[0]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
#[test]fn case_23(){
    let model=Model::new(7,&[(0,1,0.01),(0,4,0.01),(1,2,0.01),(2,3,0.01),(3,4,0.01)],0.0).unwrap();
    let sources=[1,4,5];let receivers=[1,2,3,6];let h=4;
    let gens=vec![vec![1,2,3,4,0,5,6],vec![0,4,3,2,1,5,6],vec![0,1,2,3,4,6,5]];
    let events=[Event{source:4,delay:2,gain:1.0},Event{source:5,delay:0,gain:-1.5},Event{source:4,delay:1,gain:0.4},Event{source:1,delay:0,gain:0.3333333333333333},Event{source:1,delay:0,gain:-0.2}];
    let want=[0.13333333333333333,0.0,0.0,0.0,0.264,0.0013333333333333333,0.0,0.0,0.38941333333333333,0.00528,0.004013333333333333,0.0,0.507184,0.013055333333333334,0.025919333333333332,0.0];
    assert_near(&model.direct(&sources,&receivers,h,&events).unwrap(),&want);
    for mode in [Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        assert_near(&p.query(&model,&events).unwrap(),&want);
        match mode{
            Strategy::Dense=>{assert_eq!(p.stats().representative_pairs,12);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Support=>{assert_eq!(p.stats().representative_pairs,12);assert_eq!(p.stats().omitted_samples,32);},
            Strategy::Quotient=>{assert_eq!(p.stats().representative_pairs,5);assert_eq!(p.stats().omitted_samples,0);},
            Strategy::Composed=>{assert_eq!(p.stats().representative_pairs,5);assert_eq!(p.stats().omitted_samples,11);},
            _=>()
        }
    }
    assert_eq!(model.prepare(&sources,&receivers,h,&gens,Strategy::Zero,0,10).is_ok(),false);
    for mode in [Strategy::Direct,Strategy::Support,Strategy::Quotient,Strategy::Composed]{
        let p=model.prepare(&sources,&receivers,h,&gens,mode,1<<20,10).unwrap();
        let got=p.query(&model,&[Event{source:1,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[1.0,0.0,0.0,0.0,1.98,0.01,0.0,0.0,2.9206,0.0396,0.0001,0.0,3.80358,0.097615,0.000595,0.0]);
        let zeros: &[usize] = &[1,2,3,6,7,11,15]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:4,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,0.0,0.01,0.0,0.0001,0.0001,0.0396,0.0,0.000595,0.000595,0.097615,0.0]);
        let zeros: &[usize] = &[0,1,2,3,4,5,7,11,15]; for &i in zeros{assert_eq!(got[i],0.0);}
        let got=p.query(&model,&[Event{source:5,delay:0,gain:1.0}]).unwrap();
        assert_near(&got,&[0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0]);
        let zeros: &[usize] = &[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15]; for &i in zeros{assert_eq!(got[i],0.0);}
    }
}
