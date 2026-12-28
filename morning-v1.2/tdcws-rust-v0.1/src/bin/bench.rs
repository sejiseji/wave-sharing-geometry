use tdcws::{Schedule,direct,observe,Cache,Query,Stats};
use std::{hint::black_box,time::Instant,sync::Arc};
type E=(usize,usize,i64);
fn base(n:usize,h:usize)->Vec<Vec<E>>{
 (0..h).map(|q|(0..n).flat_map(|r|{
 let left=(r+n-1)%n;let right=(r+1)%n;
 // Time-varying asymmetric, weak signed coupling and changed diagonal.
 [(r,r,5+(q%2)as i64),(r,left,1),(r,right,if q%3==0{-1}else{2})]
 }).collect()).collect()
}
fn edit(mut seq:Vec<Vec<E>>,n:usize,h:usize,kind:&str)->Vec<Vec<E>>{
 match kind{
 "sparse_late"=>{let q=h-3;let r=n/2;seq[q].retain(|&(i,j,_)|!(i==r&&j==(r+1)%n));seq[q].iter_mut().find(|e|e.0==r&&e.1==r).unwrap().2-=1;}
 "sparse_early"=>{let q=1;let r=n/2;seq[q].push((r,0,1));}
 "large"=>{for q in 0..h{for e in &mut seq[q]{if e.0%2==q%2{e.2=if e.2==1{-1}else{e.2-1};if e.2==0{e.2=1}}}}}
 _=>unreachable!()
 }seq
}
fn measured<T>(mut f:impl FnMut()->T)->(f64,T){
 let mut times=Vec::new();let mut last=None;
 for _ in 0..7{let st=Instant::now();let x=black_box(f());times.push(st.elapsed().as_secs_f64()*1e6);last=Some(x);}
 times.sort_by(f64::total_cmp);(times[3],last.unwrap())
}
fn outputs(c:&Cache,q:&[Query])->Vec<i128>{q.iter().map(|&(s,d,r,t)|c.get(s,d,r,t).unwrap()).collect()}
fn main(){
 println!("case,n,h,launches,queries,compile_new_us,old_cache_us,warm_direct_us,warm_fresh_us,warm_update_us,cold_direct_us,cold_fresh_us,cold_update_us,cache_bytes,reused_nonzero,reused_zero,possible_changed,changed,delta_entries");
 for (n,h,count,kind,query_kind) in [(192,24,32,"sparse_late","full"),(192,24,32,"sparse_early","full"),(192,24,32,"large","full"),(192,24,32,"sparse_late","sparse"),(192,24,2,"sparse_late","sparse"),(32,12,16,"large","full")]{
 let braw=base(n,h);let araw=edit(braw.clone(),n,h,kind);
 let (compile,a)=measured(||Schedule::new(n,araw.clone()).unwrap());
 let b=Schedule::new(n,braw.clone()).unwrap();
 let keys=(0..count).map(|i|((i*17)%n,i%5)).collect::<Vec<_>>();
 let queries=if query_kind=="full"{keys.iter().flat_map(|&(s,d)|(d..=h).flat_map(move|t|(0..n).map(move|r|(s,d,r,t)))).collect::<Vec<_>>()}else{keys.iter().flat_map(|&(s,d)|[(s,d,s,h),(s,d,(s+7)%n,h/2)]).collect()};
 let (old_time,old)=measured(||direct(&b,&keys).unwrap());
 let (direct_time,reference)=measured(||observe(&a,&queries).unwrap());
 let (fresh_time,(fresh,reference2))=measured(||{let c=direct(&a,&keys).unwrap();let x=outputs(&c,&queries);(c,x)});
 let (update_time,(updated,st,reference3))=measured(||{let(c,s)=old.update(&b,&a).unwrap();let x=outputs(&c,&queries);(c,s,x)});
 let (cold_direct,_)=measured(||{let a=Schedule::new(n,araw.clone()).unwrap();observe(&a,&queries).unwrap()});
 let (cold_fresh,_)=measured(||{let a=Schedule::new(n,araw.clone()).unwrap();let c=direct(&a,&keys).unwrap();outputs(&c,&queries)});
 let (cold_time,_)=measured(||{let b:Arc<Schedule>=Schedule::new(n,braw.clone()).unwrap();let a=Schedule::new(n,araw.clone()).unwrap();let c=direct(&b,&keys).unwrap();let (u,_)=c.update(&b,&a).unwrap();outputs(&u,&queries)});
 assert_eq!(reference,reference2);assert_eq!(reference,reference3);
 for &(s,d) in &keys{for t in d..=h{for r in 0..n{assert_eq!(updated.get(s,d,r,t),fresh.get(s,d,r,t))}}}
 let Stats{reused_nonzero,reused_zero,possible_changed,changed,delta_entries,..}=st;
 println!("{kind}_{query_kind},{n},{h},{count},{},{compile:.3},{old_time:.3},{direct_time:.3},{fresh_time:.3},{update_time:.3},{cold_direct:.3},{cold_fresh:.3},{cold_time:.3},{},{reused_nonzero},{reused_zero},{possible_changed},{changed},{delta_entries}",queries.len(),updated.logical_value_bytes());
 }
}
