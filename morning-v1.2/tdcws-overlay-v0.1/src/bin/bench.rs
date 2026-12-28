use tdcws_overlay::{Schedule,direct,observe,Cache,Overlay,Query};
use std::{hint::black_box,time::Instant};
type E=(usize,usize,i64);
fn base(n:usize,h:usize)->Vec<Vec<E>>{(0..h).map(|q|(0..n).flat_map(|r|[(r,r,5+(q%2)as i64),(r,(r+n-1)%n,1),(r,(r+1)%n,if q%3==0{-1}else{2})]).collect()).collect()}
fn edit(mut seq:Vec<Vec<E>>,n:usize,h:usize,kind:&str)->Vec<Vec<E>>{
 match kind{
 "late"=>{let q=h-3;let r=n/2;seq[q].retain(|&(i,j,_)|!(i==r&&j==(r+1)%n));seq[q].iter_mut().find(|e|e.0==r&&e.1==r).unwrap().2-=1;}
 "early"=>{seq[1].push((n/2,0,1));}
 "large"=>{for q in 0..h{for e in &mut seq[q]{if e.0%2==q%2{e.2=if e.2==1{-1}else{e.2-1};if e.2==0{e.2=1}}}}}
 _=>unreachable!()
 }seq
}
fn measured<T>(mut f:impl FnMut()->T)->(f64,T){let mut times=Vec::new();let mut last=None;for _ in 0..7{let st=Instant::now();let x=black_box(f());times.push(st.elapsed().as_secs_f64()*1e6);last=Some(x)}times.sort_by(f64::total_cmp);(times[3],last.unwrap())}
fn read(c:&Cache,q:&[Query])->Vec<i128>{q.iter().map(|&(s,d,r,t)|c.get(s,d,r,t).unwrap()).collect()}
fn over(c:&Overlay,q:&[Query])->Vec<i128>{q.iter().map(|&(s,d,r,t)|c.get(s,d,r,t).unwrap()).collect()}
fn random_queries(keys:&[(usize,usize)],n:usize,h:usize,count:usize)->Vec<Query>{
 let mut z=57201u64;let mut rng=||{z=z.wrapping_mul(6364136223846793005).wrapping_add(1);(z>>32)as usize};
 (0..count).map(|_|{let(s,d)=keys[rng()%keys.len()];(s,d,rng()%n,d+rng()%(h-d+1))}).collect()
}
fn main(){
 println!("case,n,h,launches,queries,root_prepare_us,fresh_build_us,clone_update_us,overlay_update_us,direct_observe_us,fresh_plus_query_us,clone_plus_query_us,overlay_plus_query_us,cold_fresh_us,cold_clone_us,cold_overlay_us,query_fresh_us,query_clone_us,query_overlay_us,repeat16_direct_us,repeat16_fresh_us,repeat16_overlay_us,base_bytes,clone_pair_bytes,overlay_pair_payload_bytes,overlay_pair_capacity_bytes,patches,reused_nonzero,possible_changed,changed");
 for (n,h,count,kind,query_count)in [(192,24,32,"late",64),(192,24,32,"late",4096),(192,24,32,"early",4096),(192,24,32,"large",4096),(192,24,2,"late",4),(32,12,16,"large",4096)]{
  let braw=base(n,h);let araw=edit(braw.clone(),n,h,kind);let b=Schedule::new(n,braw.clone()).unwrap();let a=Schedule::new(n,araw.clone()).unwrap();
  let keys=(0..count).map(|i|((i*17)%n,i%5)).collect::<Vec<_>>();let q=random_queries(&keys,n,h,query_count);
  let old=direct(&b,&keys).unwrap();let(root_prep,root)=measured(||Overlay::from_cache(direct(&b,&keys).unwrap()));
  let(fresh_build,fresh)=measured(||direct(&a,&keys).unwrap());let(clone_time,(cloned,cs))=measured(||old.update(&b,&a).unwrap());let(overlay_time,(overlay,os))=measured(||root.update(&b,&a).unwrap());
  let(direct_obs,reference)=measured(||observe(&a,&q).unwrap());
  let(fresh_plus,ref2)=measured(||read(&direct(&a,&keys).unwrap(),&q));
  let(clone_plus,ref3)=measured(||read(&old.update(&b,&a).unwrap().0,&q));
  let(overlay_plus,ref4)=measured(||over(&root.update(&b,&a).unwrap().0,&q));
  let(cold_fresh,_)=measured(||{let a=Schedule::new(n,araw.clone()).unwrap();read(&direct(&a,&keys).unwrap(),&q)});
  let(cold_clone,_)=measured(||{let b=Schedule::new(n,braw.clone()).unwrap();let a=Schedule::new(n,araw.clone()).unwrap();let c=direct(&b,&keys).unwrap();read(&c.update(&b,&a).unwrap().0,&q)});
  let(cold_overlay,_)=measured(||{let b=Schedule::new(n,braw.clone()).unwrap();let a=Schedule::new(n,araw.clone()).unwrap();let c=Overlay::from_cache(direct(&b,&keys).unwrap());over(&c.update(&b,&a).unwrap().0,&q)});
  let(qf,_)=measured(||read(&fresh,&q));let(qc,_)=measured(||read(&cloned,&q));let(qo,_)=measured(||over(&overlay,&q));
  let(rd,_)=measured(||{for _ in 0..16{black_box(observe(&a,&q).unwrap());}});let(rf,_)=measured(||{for _ in 0..16{black_box(read(&fresh,&q));}});let(ro,_)=measured(||{for _ in 0..16{black_box(over(&overlay,&q));}});
  assert_eq!(reference,ref2);assert_eq!(reference,ref3);assert_eq!(reference,ref4);
  for &(s,d)in &keys{for t in d..=h{for r in 0..n{assert_eq!(overlay.get(s,d,r,t),fresh.get(s,d,r,t));}}}
  assert_eq!(cs.changed,os.changed);assert_eq!(cs.possible_changed,os.possible_changed);assert_eq!(cs.reused_nonzero,os.reused_nonzero);
  let m=overlay.memory();
  println!("{kind},{n},{h},{count},{query_count},{root_prep:.3},{fresh_build:.3},{clone_time:.3},{overlay_time:.3},{direct_obs:.3},{fresh_plus:.3},{clone_plus:.3},{overlay_plus:.3},{cold_fresh:.3},{cold_clone:.3},{cold_overlay:.3},{qf:.3},{qc:.3},{qo:.3},{rd:.3},{rf:.3},{ro:.3},{},{},{},{},{},{},{},{}",m.base_value_bytes,2*m.base_value_bytes,m.base_value_bytes+m.chain_patch_payload_bytes,m.base_value_bytes+m.chain_patch_capacity_bytes,m.chain_patch_entries,os.reused_nonzero,os.possible_changed,os.changed);
 }
 eprintln!("Chain test: depth,patches,capacity_bytes,query_us,materialize_us");
 let(n,h)=(192,24);let braw=base(n,h);let a=Schedule::new(n,braw.clone()).unwrap();let b=Schedule::new(n,edit(braw.clone(),n,h,"late")).unwrap();let c=Schedule::new(n,edit(braw.clone(),n,h,"early")).unwrap();
 let keys=(0..32).map(|i|((i*17)%n,i%5)).collect::<Vec<_>>();let q=random_queries(&keys,n,h,4096);
 let root=Overlay::from_cache(direct(&a,&keys).unwrap());
 let one=root.update(&a,&b).unwrap().0;let two=one.update(&b,&c).unwrap().0;let three=two.update(&c,&b).unwrap().0;
 for (o,s)in [(&root,&a),(&one,&b),(&two,&c),(&three,&b)]{
  let reference=observe(s,&q).unwrap();let(qt,out)=measured(||over(o,&q));assert_eq!(out,reference);
  let(mt,materialized)=measured(||o.materialize());assert_eq!(over(&materialized,&q),reference);
  let m=o.memory();eprintln!("{},{},{},{:.3},{:.3}",m.depth,m.chain_patch_entries,m.chain_patch_capacity_bytes,qt,mt);
 }
}
