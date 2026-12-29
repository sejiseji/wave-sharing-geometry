use wsg_exact_bounded_bridge::Bridge;
use wsg_dynamic_observation::{Matrix,Rat,Strategy};
use wsg_dynamic_observation::runtime::{BoundMode,Policy,SwitchOptions};
fn rat(s:&str)->Rat{let(n,d)=s.split_once('/').unwrap();Rat::new(n.parse().unwrap(),d.parse().unwrap()).unwrap()}
fn m(r:usize,c:usize,a:&[Rat])->Matrix{Matrix::new(r,c,a.to_vec()).unwrap()}
fn fmt(v:Rat)->String{let(n,d)=v.parts();format!("{n}/{d}")}
fn output(run:&Bridge,c:&Matrix,label:&str,t:usize,kind:&str,exact:bool)->bool{
 let before=run.receipt().unwrap();match run.observe(c){Ok(o)=>{assert_eq!(o.values.len(),o.abs_error.len());for(i,(&v,&e))in o.values.iter().zip(&o.abs_error).enumerate(){if exact{assert!(e.is_zero())}println!("OBS,{label},{t},{kind},{i},{},{},{}",fmt(v),fmt(e),exact as u8)};true},Err(e)=>{assert_eq!(run.receipt().unwrap(),before);println!("REF,{label},observe-{t}-{kind},{e:?}");false}}
}
#[test]
fn arbitrary_precision_fixture_bridge(){let fixture=std::fs::read_to_string(std::env::var("WSG_RATIONAL_FIXTURE").unwrap_or_else(|_|concat!(env!("CARGO_MANIFEST_DIR"),"/tests/fraction-fixture/fixtures.txt").to_string())).unwrap();let mut complete=0;let mut refused=0;
'case: for line in fixture.lines(){let mut tokens=line.split_whitespace();let label=tokens.next().unwrap();let v:Vec<_>=tokens.map(rat).collect();assert_eq!(v.len(),18);let h=4;let a=m(2,2,&v[..4]);let b=m(2,1,&v[4..6]);let x=&v[6..8];let us=&v[8..12];let c0=m(1,2,&v[12..14]);let c1=m(2,2,&v[14..18]);let full=m(2,2,&[Rat::ONE,Rat::ZERO,Rat::ZERO,Rat::ONE]);let mut r=Bridge::start(vec![a;h],vec![b;h],vec![Matrix::zeros(0,2).unwrap();h+1],x,100).unwrap();
 macro_rules! call {($stage:expr,$body:expr)=>{{let before=r.receipt().unwrap();match $body{Ok(x)=>x,Err(e)=>{assert_eq!(r.receipt().unwrap(),before);println!("REF,{label},{},{e:?}",$stage);refused+=1;continue 'case}}}}}
 let initial=call!("compile-first",r.compile(0,vec![c0.clone();h+1],Strategy::Coordinate));let early=label.contains("after-entry")||label.contains("limit-hidden");
 if !output(&r,&full,label,0,"full",true){refused+=1;continue;}
 if early{call!("enter-bounded-0",r.enter_bounded(&initial,BoundMode::Disabled));if !output(&r,&c0,label,0,"first",true){refused+=1;continue;}call!("advance-early",r.advance(&us[..1]));if !output(&r,&c0,label,1,"first",true){refused+=1;continue;}call!("native-replay-1",r.enter_direct());call!("advance-native-1",r.advance(&us[1..2]));if !output(&r,&full,label,2,"full",true){refused+=1;continue;}call!("advance-native-2",r.advance(&us[2..3]));if !output(&r,&full,label,3,"full",true){refused+=1;continue;}call!("advance-native-3",r.advance(&us[3..]));if !output(&r,&full,label,4,"full",true){refused+=1;continue;}}
 else{call!("advance-0",r.advance(&us[..1]));if !output(&r,&full,label,1,"full",true){refused+=1;continue;}
 call!("enter-bounded-1",r.enter_bounded(&initial,BoundMode::Lazy));if !output(&r,&c0,label,1,"first",true){refused+=1;continue;}
 let target=call!("compile-second",r.compile(1,vec![c1.clone();h],Strategy::Coordinate));call!("replace-approx",r.replace_bounded(&target,SwitchOptions{policy:Policy::ApproxOnly,tolerance:Rat::new(1<<40,1).unwrap(),max_work:u64::MAX}));if !output(&r,&c1,label,1,"second",false){refused+=1;continue;}
 call!("advance-1",r.advance(&us[1..2]));if !output(&r,&c1,label,2,"second",false){refused+=1;continue;}call!("advance-2",r.advance(&us[2..3]));if !output(&r,&c1,label,3,"second",false){refused+=1;continue;}
 call!("native-replay-3",r.enter_direct());if !output(&r,&full,label,3,"full",true){refused+=1;continue;}call!("advance-native-3",r.advance(&us[3..]));if !output(&r,&full,label,4,"full",true){refused+=1;continue;}}
 complete+=1;println!("DONE,{label}");
}println!("SUMMARY,{complete},{refused}");assert_eq!(complete+refused,136);assert!(complete>=120);}
