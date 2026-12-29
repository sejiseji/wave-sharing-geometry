mod holdout;
use holdout::*;
use std::{collections::HashMap,time::Instant};
use wsg_rolling_safety::{Gain,Transition,SafetySchedule,Decision};
fn evolve(e:u128,tr:T)->u128{let (n,d,a)=tr;(n*e+d-1)/d+a}
fn guard(c:Case,e:u128)->u8{
let f=family(c).iter().map(|&(n,d,a)|Transition::new(Gain::new(n,d).unwrap(),a)).collect::<Vec<_>>();
let sc=SafetySchedule::new(vec![c.tol;c.lead+2],vec![f;c.lead+1]).unwrap();
let independent=|k:usize|{let mut v=e;if v>c.tol{return false}for _ in 0..k{v=family(c).into_iter().map(|tr|evolve(v,tr)).max().unwrap();if v>c.tol{return false}}true};
let expected=if independent(c.lead+1){0}else if independent(c.lead){1}else{2};
let got=match sc.decide(0,e,c.lead){Decision::Continue{..}=>0,Decision::StartRecovery{..}=>1,Decision::FailClosed{..}=>2};assert_eq!(got,expected);got
}
#[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)]enum S{D,Q(u128),R(u128,usize)}
struct Stats{cost:u64,viol:u64,miss:u64,late:u64,enters:u64,recovers:u64,max_error:u128,checks:u64,trace:Vec<String>}
fn run(c:Case,seed:usize,p:&str)->Stats{
let mut s=S::D;let mut rent=0u64;let mut m=Stats{cost:0,viol:0,miss:0,late:0,enters:0,recovers:0,max_error:0,checks:0,trace:vec![]};let robust=p.starts_with("guard_");
for t in 0..c.h{
let (d,q)=cost(c,t);let tr=actual(c,t,seed);let mut enter=false;
if s==S::D&&p!="direct"{
let saving=d.saturating_sub(q);let k=c.setup+c.exit;
let buy=if p.ends_with("forecast"){saving>0&&saving*c.forecast>k}else{saving>0&&rent+saving>=k};
let admissible=if robust{m.checks+=1;guard(c,0)==0}else{true};
if buy&&admissible{s=S::Q(0);m.cost+=k;m.enters+=1;rent=0;enter=true}else{rent+=saving}
}
if let S::Q(e)=s{
let alarm=if robust{m.checks+=1;let g=guard(c,e);if g==2{m.late+=1};g!=0}else if p=="reactive_threshold"{evolve(e,tr)>c.tol}else{false};
if alarm||q>d{s=S::R(e,c.lead);m.recovers+=1;rent=0;}
}
let e=match s{S::D=>{m.cost+=d;0},S::Q(e)|S::R(e,_)=>{m.cost+=q;e}};
m.max_error=m.max_error.max(e);
if e>c.tol{if robust{m.miss+=1}else{m.viol+=1}}
m.trace.push(format!("{t}:{s:?}:{enter}"));
s=match s{S::D=>S::D,S::Q(e)=>S::Q(evolve(e,tr)),S::R(_,0)=>S::D,S::R(e,l)=>S::R(evolve(e,tr),l-1)};
}
m
}
fn opt(c:Case,seed:usize,t:usize,s:S,m:&mut HashMap<(usize,S),u64>)->u64{
const INF:u64=u64::MAX/4;if t==c.h{return 0}if let Some(&v)=m.get(&(t,s)){return v}
let(d,q)=cost(c,t);let tr=actual(c,t,seed);
let result=match s{
S::D=> (d+opt(c,seed,t+1,S::D,m)).min(c.setup+c.exit+q+opt(c,seed,t+1,S::Q(evolve(0,tr)),m)).min(c.setup+c.exit+q+if c.lead==0{opt(c,seed,t+1,S::D,m)}else{opt(c,seed,t+1,S::R(evolve(0,tr),c.lead-1),m)}),
S::Q(e) if e<=c.tol=>{(q+opt(c,seed,t+1,S::Q(evolve(e,tr)),m)).min(q+if c.lead==0{opt(c,seed,t+1,S::D,m)}else{opt(c,seed,t+1,S::R(evolve(e,tr),c.lead-1),m)})},
S::R(e,l) if e<=c.tol=>q+if l==0{opt(c,seed,t+1,S::D,m)}else{opt(c,seed,t+1,S::R(evolve(e,tr),l-1),m)},
_=>INF};
m.insert((t,s),result);result
}
fn main(){println!("case,seed,policy,cost_proxy,clairvoyant_opt,violation_outputs,refused_outputs,late_recovery,entries,recoveries,max_error,guard_checks,policy_loop_us,trace");
for c in CASES{for seed in 0..4{
let oracle=opt(c,seed,0,S::D,&mut HashMap::new());let baseline=(0..c.h).map(|t|cost(c,t).0).sum::<u64>();assert!(oracle<=baseline);
for p in ["direct","reactive_threshold","cost_forecast","guard_threshold","guard_forecast"]{let w=Instant::now();let m=run(c,seed,p);let elapsed=w.elapsed().as_secs_f64()*1e6;if m.viol==0&&m.miss==0{assert!(m.cost>=oracle)}if p.starts_with("guard_")&&c.pattern!=5{assert_eq!((m.viol,m.miss,m.late),(0,0,0),"{} {}",c.id,p)}println!("{},{seed},{p},{},{oracle},{},{},{},{},{},{},{},{elapsed:.5},{}",c.id,m.cost,m.viol,m.miss,m.late,m.enters,m.recovers,m.max_error,m.checks,m.trace.join("|").replace(',',";"));}}}}
