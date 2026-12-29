use std::{sync::Arc,time::Instant,hint::black_box};
use wsg_dynamic_observation::{Rat,Matrix,Model,Timeline,ObservationPlan};
use wsg_dynamic_observation::runtime::{Runtime,Retention,Policy,SwitchOptions};
use std::collections::BTreeMap;
fn q(n:i128)->Rat{Rat::new(n,1).unwrap()}
fn m(rows:usize,cols:usize,values:&[i128])->Matrix{Matrix::new(rows,cols,values.iter().copied().map(q).collect()).unwrap()}
fn plan(t:&Arc<Timeline>,n:usize,h:usize,r:&[i128])->Arc<ObservationPlan>{
 t.compile(vec![m(r.len()/n,n,r);h+1]).unwrap()
}
const N:usize=24;
const H:usize=6;
const COUNT:usize=500;
fn main(){
 println!("profile,round,policy,iterations,median_switch_ns,mean_switch_ns,selected_work_proxy,selected_route");
 let mut id=vec![0;N*N];for i in 0..N{id[i*N+i]=1}
 let tl=Timeline::new(Model::new(vec![m(N,N,&id);H],vec![m(N,0,&[]);H],vec![m(0,N,&[]);H+1]).unwrap());
 let mut e1=vec![0;N];e1[0]=1;
 let mut e2=vec![0;N];e2[1]=1;
 let mut w=vec![0;N];w[0]=3;
 let sum=vec![1;N];
 let one=plan(&tl,N,H,&e1);
 let two=plan(&tl,N,H,&e2);
 let three=plan(&tl,N,H,&w);
 let full=plan(&tl,N,H,&id);
 let sum=plan(&tl,N,H,&sum);
 let initial=(1..=N as i128).map(q).collect::<Vec<_>>();
 let profiles=[("same_arc",one.clone(),one.clone(),4,q(1)),("equal_basis",one.clone(),three,4,q(3)),
               ("contained_dense",full,sum,0,q((N*(N+1)/2) as i128)),
               ("incompatible",one,two,4,q(2))];
 for (name,old,new,t,y) in profiles{
  for rep in 0..5{
   let policies=if rep%2==0{[Policy::AutoExact,Policy::FastExact]}else{[Policy::FastExact,Policy::AutoExact]};
   for policy in policies{
    let mut ns=Vec::with_capacity(COUNT);
    let mut work=Vec::with_capacity(COUNT);
    let mut routes=BTreeMap::new();
    for _ in 0..COUNT{
     let mut rt=Runtime::start(old.clone(),&initial,Retention::Replay).unwrap();
     for _ in 0..t{rt.advance(&[]).unwrap()}
     // Scope: already compiled target and source state, neither compile nor
     // state setup nor output inspection included. Exact current-observation
     // preflight inside switch IS timed, as is candidate preparation/dispatch.
     let begin=Instant::now();
     let out=black_box(rt.switch(black_box(new.clone()),SwitchOptions{policy,tolerance:Rat::ZERO,max_work:u64::MAX}).unwrap());
     ns.push(begin.elapsed().as_nanos()); work.push(out.work);
     assert!(out.exact_state);assert_eq!(rt.observe().unwrap().values,[y]);assert_eq!(rt.observe().unwrap().abs_error,[Rat::ZERO]);
     *routes.entry(format!("{:?}",out.route)).or_insert(0usize)+=1;
    }
    ns.sort_unstable();work.sort_unstable();
    assert_eq!(routes.len(),1);
    println!("{name},{rep},{policy:?},{COUNT},{},{},{},{}",ns[COUNT/2],ns.iter().sum::<u128>()/(COUNT as u128),work[COUNT/2],routes.keys().next().unwrap());
   }
  }
 }
}
