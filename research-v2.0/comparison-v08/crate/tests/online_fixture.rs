//! Independent Fraction oracle fixture. Same runtime session sees successive
//! observation switches and signed inputs; reference not derived from Rust model functions.
use wsg_dynamic_observation::{Rat,Matrix,Model,Timeline,ObservationPlan};
use wsg_dynamic_observation::runtime::{Runtime,Retention,Policy,SwitchOptions};
use std::sync::Arc;

const M:usize=8;
const H:usize=7;
fn q(n:i128,d:i128)->Rat{Rat::new(n,d).unwrap()}
fn parse(s:&str)->Rat{
    if let Some((n,d))=s.split_once('/') {q(n.parse().unwrap(),d.parse().unwrap())}
    else {q(s.parse().unwrap(),1)}
}
fn values(s:&str)->Vec<Rat>{if s.is_empty(){vec![]}else{s.split(',').map(parse).collect()}}
fn abs(x:Rat)->Rat{let(n,d)=x.parts();q(n.abs(),d)}
fn le(a:Rat,b:Rat)->bool{let(an,ad)=a.parts();let(bn,bd)=b.parts();an.checked_mul(bd).unwrap()<=bn.checked_mul(ad).unwrap()}
fn timeline()->Arc<Timeline>{
    let n=2*M;let mut a=vec![Rat::ZERO;n*n];
    for i in 0..M{
        a[i*n+i]=q(3,2);a[i*n+(i+1)%M]=q(1,4);a[i*n+(i+M-1)%M]=q(1,4);
        a[i*n+M+i]=q(-1,1);a[(M+i)*n+i]=Rat::ONE;
    }
    let a=Matrix::new(n,n,a).unwrap();let mut b=vec![Rat::ZERO;n*2];b[0]=Rat::ONE;b[(M/2)*2+1]=Rat::ONE;
    let b=Matrix::new(n,2,b).unwrap();
    Timeline::new(Model::new(vec![a;H],vec![b;H],vec![Matrix::zeros(0,n).unwrap();H+1]).unwrap())
}
fn plan(t:&Arc<Timeline>,sensor:usize)->Arc<ObservationPlan>{
    let mut r=vec![Rat::ZERO;2*M];r[sensor]=Rat::ONE;
    t.compile(vec![Matrix::new(1,2*M,r).unwrap();H+1]).unwrap()
}
#[test]
fn online_ring_fraction_oracle(){
    let timeline=timeline();let mut runtime:Option<Runtime>=None;let mut active:Option<Arc<ObservationPlan>>=None;
    let mut checks=0;let mut bounded=0;let mut modes=std::collections::BTreeMap::<String,usize>::new();
    for line in include_str!("online-cases.txt").lines(){
        let f:Vec<_>=line.split('|').collect();let s=f[1].parse::<usize>().unwrap();
        if f[0]=="start"{
            let p=plan(&timeline,0);runtime=Some(Runtime::start(p.clone(),&values(f[2]),Retention::Replay).unwrap());active=Some(p);continue
        }
        assert_eq!(f.len(),7);
        let t=f[2].parse::<usize>().unwrap();let sensor=f[3].parse::<usize>().unwrap();
        let mode=f[4].parse::<usize>().unwrap();let expected=parse(f[5]);let u=values(f[6]);
        let p=if mode==2{active.as_ref().unwrap().clone()}else{plan(&timeline,sensor)};
        let mode_policy=match mode{0=>Policy::PartialReplayOnly,1=>Policy::DirectReplayOnly,2=>Policy::RebindOnly,3=>Policy::ApproxOnly,4=>Policy::AutoExact,5=>Policy::AutoBounded,_=>unreachable!()};
        let tolerance=if [0,1,4].contains(&mode){Rat::ZERO}else{q(1_000_000,1)};
        let rt=runtime.as_mut().unwrap();
        assert_eq!(rt.time(),t);
        let report=rt.switch(p.clone(),SwitchOptions{tolerance,policy:mode_policy,max_work:u64::MAX})
            .unwrap_or_else(|e|panic!("scenario {s} tick {t} policy={mode}: {e:?}"));
        let obs=rt.observe().unwrap();assert_eq!(obs.values.len(),1);assert_eq!(obs.abs_error.len(),1);
        let error=abs(expected.minus(obs.values[0]).unwrap());
        assert!(le(error,obs.abs_error[0]),"scenario {s} tick {t}: error={error:?} certificate={:?}",obs.abs_error[0]);
        assert!(le(obs.abs_error[0],tolerance));
        if [0,1,4].contains(&mode){assert_eq!(obs.values[0],expected);assert_eq!(obs.abs_error[0],Rat::ZERO);}
        if !obs.abs_error[0].is_zero(){bounded+=1;}
        checks+=1;*modes.entry(format!("{:?}",report.route)).or_default()+=1;
        active=Some(p);
        if t<H{rt.advance(&u).unwrap();}
    }
    assert_eq!(checks,256);assert!(bounded>0);
    println!("independent online Fraction fixture: {checks} observation comparisons, {bounded} bounded nonzero cap observations, route counts={modes:?}");
}
