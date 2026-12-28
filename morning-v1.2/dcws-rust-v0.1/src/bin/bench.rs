use dcws_exact_trial::*;
use dcws_exact_trial::difference::*;
use std::{time::Instant,hint::black_box,collections::{BTreeSet,BTreeMap},fs::File,io::{BufWriter,Write}};
fn us(t:Instant)->f64{t.elapsed().as_secs_f64()*1e6}
fn real(x:i128,t:usize)->f64{x as f64/(denom(t).unwrap()*(1<<G))as f64}
struct Work{
 id:&'static str,family:&'static str,lineage:&'static str,n:usize,h:usize,
 s:Vec<usize>,r:Vec<usize>,q:usize,budget:i128,edges:Vec<(usize,usize,i128)>,diag:Vec<(usize,i128)>,reflect:Option<usize>,
 step:usize,weight:i128,
}
fn graph(w:&Work)->(Q,Q,Vec<(usize,usize,f64)>){
 let mut e=BTreeMap::<(usize,usize),i128>::new();
 for i in 0..w.n{let j=(i+w.step)%w.n;*e.entry((i.min(j),i.max(j))).or_default()+=w.weight;}
 let make=|m:&BTreeMap<(usize,usize),i128>,diag:&[(usize,i128)]|{
  let mut a=vec![vec![0i128;w.n];w.n];for i in 0..w.n{a[i][i]=2*D;}
  for (&(u,v),&c) in m{assert!(c>=0);if c!=0{a[u][u]-=c;a[v][v]-=c;a[u][v]+=c;a[v][u]+=c;}}
  for &(i,c)in diag{a[i][i]+=c;}Q::from_dense(&a).unwrap()
 };
 let b=make(&e,&[]);
 for &(u,v,c)in &w.edges{*e.entry((u.min(v),u.max(v))).or_default()+=c;}
 let a=make(&e,&w.diag);
 let f=e.into_iter().filter(|(_,v)|*v>0).map(|((u,v),c)|(u,v,c as f64/D as f64)).collect();
 (a,b,f)
}
fn variants(w:&Work)->Vec<Vec<Event>>{
 (0..w.q).map(|q|w.s.iter().enumerate().map(|(i,&s)|Event{
  source:s,delay:(i*3+q%3)%w.h,gain:if (i+q)%2==0{256}else{-128},
 }).collect()).collect()
}
fn unique(v:&[Vec<Event>])->usize{v.iter().map(|e|e.iter().map(|x|(x.source,x.delay,x.gain)).collect::<Vec<_>>()).collect::<BTreeSet<_>>().len()}
#[derive(Clone,Copy,Debug)]
enum M{Direct,Support,ExactCache,Brr,Cutoff,CutoffBrr,Cone,WarmCutoff,WarmCutoffBrr,WarmCone}
impl M{
 fn name(self)->&'static str{match self{
  Self::Direct=>"Direct",Self::Support=>"SupportDirect",Self::ExactCache=>"ExactCache",
  Self::Brr=>"BRR",Self::Cutoff=>"DCWS",Self::CutoffBrr=>"DCWS_BRR",Self::Cone=>"CCR",
  Self::WarmCutoff=>"DCWS_warm",Self::WarmCutoffBrr=>"DCWS_BRR_warm",Self::WarmCone=>"CCR_warm",
 }}
 fn is_warm(self)->bool{matches!(self,Self::WarmCutoff|Self::WarmCutoffBrr|Self::WarmCone)}
}
struct Run{
 values:Vec<i128>,bounds:Vec<Option<i128>>,fallback:usize,fallback_solve:usize,direct_solve:usize,cutoff:usize,
}
impl Run{fn exact(values:Vec<i128>,direct_solve:usize)->Self{Self{values,bounds:vec![],fallback:0,fallback_solve:0,direct_solve,cutoff:0}}}
struct Batch{prep:f64,query:f64,logical:usize,solves:usize,runs:Vec<Run>}
fn batch(w:&Work,a:&Q,b:&Q,v:&[Vec<Event>],warm:&WarmKernel<'_>,p:Option<&[usize]>,m:M)->Batch{
 let mut prep=0.;let logical;let solves;let runs;let t=Instant::now();
 match m{
 M::Direct=>{
   logical=0;solves=0;let q=Instant::now();
   runs=v.iter().map(|e|Run::exact(direct(a,w.h,e,&w.r).unwrap(),1)).collect::<Vec<_>>();
   black_box(&runs);return Batch{prep,query:us(q),logical,solves,runs}
 },
 M::Support=>{
   let plan=SupportDirect::prepare(a,&w.s,&w.r,w.h).unwrap();logical=plan.logical_bytes();solves=0;prep=us(t);let q=Instant::now();
   runs=v.iter().map(|e|{let (x,solve)=plan.query_values(e).unwrap();Run::exact(x,usize::from(solve))}).collect::<Vec<_>>();
   black_box(&runs);return Batch{prep,query:us(q),logical,solves,runs}
 },
 M::ExactCache=>{
   let plan=ExactCache::prepare(a,&w.s,&w.r,w.h,p).unwrap();logical=plan.logical_bytes();solves=plan.solves();prep=us(t);let q=Instant::now();
   runs=v.iter().map(|e|Run::exact(plan.query(e).unwrap(),0)).collect::<Vec<_>>();
   black_box(&runs);return Batch{prep,query:us(q),logical,solves,runs}
 },
 M::Brr=>{
   let plan=Plan::prepare_bidir(a,b,&w.s,&w.r,w.h).unwrap();logical=plan.logical_bytes();solves=1;prep=us(t);let q=Instant::now();
   runs=v.iter().map(|e|{let x=plan.query(e,&w.r,w.budget,Strategy::Bidirectional).unwrap();
    Run{values:x.values,bounds:x.bounds.into_iter().map(Some).collect(),fallback:x.fallback_values,fallback_solve:usize::from(x.fallback_ticks>0),direct_solve:usize::from(x.fallback_ticks>0),cutoff:0}
   }).collect::<Vec<_>>();
   black_box(&runs);return Batch{prep,query:us(q),logical,solves,runs}
 },
 _=>{
   let mode=match m{M::Cutoff|M::WarmCutoff=>Mode::Cutoff,M::CutoffBrr|M::WarmCutoffBrr=>Mode::CutoffBrr,_=>Mode::Cone};
   let plan=if m.is_warm(){DPlan::prepare_warm(a,b,&w.s,&w.r,w.h,mode,warm).unwrap()}else{DPlan::prepare(a,b,&w.s,&w.r,w.h,mode).unwrap()};
   logical=plan.logical_bytes();solves=usize::from(!m.is_warm());prep=us(t);let q=Instant::now();
   runs=v.iter().map(|e|{let x=plan.query(e,w.budget).unwrap();Run{values:x.values,bounds:x.raw_bounds,
    fallback:x.fallback_values,fallback_solve:usize::from(x.fallback_ticks>0),direct_solve:usize::from(x.fallback_ticks>0),cutoff:x.cutoff_values}
   }).collect::<Vec<_>>();
   black_box(&runs);return Batch{prep,query:us(q),logical,solves,runs}
 }}
}
// Conservative requested numeric-array estimate, not measured RSS/allocator bound.
// Model/arguments shared and excluded. Data diagnostics and all q outputs retained in harness.
fn estimate(w:&Work,m:M,logical:usize,diff_nnz:usize)->usize{
 let n=w.n;let h=w.h;let pairs=w.s.len()*w.r.len();let ends=(w.s.len()+w.r.len()).min(n);let out=h*w.r.len();
 let bound_output=if matches!(m,M::Direct|M::Support|M::ExactCache){0}else{32*out*w.q};
 let query=out*w.q*16+bound_output+3*n*16+out*16+MAX_EVENTS*32;
 let prep=match m{
  M::Direct=>0,
  M::Support=>n*24+pairs*8,
  M::ExactCache=>2*n*n*16+h*n*16+pairs*96+n*32,
  M::Brr=>3*n*n*16+h*n*16+diff_nnz*64+ends*h*32,
  _=>{
   let cold=if m.is_warm(){0}else{n*n*16+h*n*16};
   cold+diff_nnz*64+ends*n*16+ends*h*32+ends*h*diff_nnz.max(1)*32+pairs*h*16
  }
 };
 logical+prep.max(query)
}
fn exact_work(w:&Work,a:&Q,b:&Q,v:&[Vec<Event>],truth:&[Vec<i128>],p:Option<&[usize]>,out:&mut impl Write){
 let t=Instant::now();let warm=WarmKernel::prepare(b,w.h).unwrap();let warm_prep=us(t);let wb=warm.logical_bytes();
 let count=truth.iter().flatten().filter(|&&x|x!=0).count();let obs=w.h*w.r.len()*w.q;
 let supp=SupportDirect::prepare(a,&w.s,&w.r,w.h).unwrap();
 let zero=v.iter().map(|e|supp.query(e).unwrap().2).sum::<usize>(); // diagnostics outside timed trials.
 let diff_nnz=DPlan::prepare_warm(a,b,&w.s,&w.r,w.h,Mode::Cutoff,&warm).unwrap().diff_nnz();
 let modes=[M::Direct,M::Support,M::ExactCache,M::Brr,M::Cutoff,M::CutoffBrr,M::Cone,M::WarmCutoff,M::WarmCutoffBrr,M::WarmCone];
 for rep in 0..3{
  for k in 0..modes.len(){let m=modes[(k+rep*3)%modes.len()];
   let row=batch(w,a,b,v,&warm,p,m);
   let mut maxerr=0f64;let mut maxbound=0f64;let mut fall=0;let mut fsolve=0;let mut dsolve=0;let mut cut=0;
   for (x,z) in row.runs.iter().zip(truth){
    assert_eq!(x.values.len(),z.len());fall+=x.fallback;fsolve+=x.fallback_solve;dsolve+=x.direct_solve;cut+=x.cutoff;
    for i in 0..z.len(){let t=i/w.r.len();let er=(x.values[i]-z[i]).abs();let budget=w.budget*denom(t).unwrap();assert!(er<=budget);
     if x.bounds.is_empty(){assert_eq!(er,0);}else{
      if let Some(p)=x.bounds[i]{assert!(er<=p);if p<=budget{maxbound=maxbound.max(real(p,t));}else{assert_eq!(er,0);}}
      else{assert_eq!(er,0);}
     }
     maxerr=maxerr.max(real(er,t));
    }
   }
   let peak=estimate(w,m,row.logical,diff_nnz);
   writeln!(out,"{},{},{},{},{rep},{},{},{},{},{},{},{},{},{:.9},{:.6},{:.6},{},{},{},{:.6},{obs},{count},{fall},{fsolve},{dsolve},{},{zero},{cut},{maxerr:.9e},{maxbound:.9e},true",
    w.id,w.family,w.lineage,m.name(),w.n,w.h,w.s.len(),w.r.len(),w.q,unique(v),w.s.len(),diff_nnz,w.budget as f64/256.,
    row.prep,row.query,row.logical,if m.is_warm(){wb}else{0},peak,if m.is_warm(){warm_prep}else{0.},row.solves).unwrap();
  }
 }
}
fn public_work(w:&Work,edges:&[(usize,usize,f64)],v:&[Vec<Event>],truth:&[Vec<i128>],p:Option<&[usize]>,out:&mut impl Write){
 if !w.diag.is_empty(){writeln!(out,"{},{},{},unavailable,0,{},0,0,0,0,0,0,0,0,0,false,diagonal_operator_not_graph_core",w.id,w.family,w.lineage,w.q).unwrap();return}
 let model=wsg_core::Model::new(w.n,edges,0.).unwrap();
 let fv=v.iter().map(|e|e.iter().map(|x|wsg_core::Event{source:x.source,delay:x.delay,gain:x.gain as f64/256.}).collect::<Vec<_>>()).collect::<Vec<_>>();
 let auto=if let Some(reflect)=p{vec![reflect.to_vec()]}else if w.edges.is_empty(){vec![(0..w.n).map(|x|(x+1)%w.n).collect::<Vec<_>>()]}else{vec![]};
 use wsg_core::Strategy as S;
 let strategies=[S::Direct,S::Support,S::Composed,S::Auto,S::Zero];
 for rep in 0..2{for k in 0..strategies.len(){
  let st=strategies[(k+rep*2)%strategies.len()];
  let t=Instant::now();
  let plan=match model.prepare(&w.s,&w.r,w.h,&auto,st,16*1024*1024,w.q){
   Ok(p)=>p,Err(e)=>{writeln!(out,"{},{},{},{st:?},{rep},{},0,0,0,0,0,0,0,0,0,false,{e:?}",w.id,w.family,w.lineage,w.q).unwrap();continue}
  };
  let prep=us(t);let t=Instant::now();let yy=fv.iter().map(|e|plan.query(&model,e).unwrap()).collect::<Vec<_>>();black_box(&yy);let qt=us(t);
  let mut err=0f64;for (x,z) in yy.iter().zip(truth){for (i,&p) in x.iter().enumerate(){err=err.max((p-real(z[i],i/w.r.len())).abs());}}
  assert!(err<1e-9);
  let s=plan.stats();
  writeln!(out,"{},{},{},{st:?},{rep},{},{prep:.6},{qt:.6},{},{},{},{},{},{},{err:.9e},true,{:?}",w.id,w.family,w.lineage,w.q,
   s.logical_bytes,s.retained_capacity_bytes,s.working_bytes_upper_bound,s.cache_build_workspace_bytes_upper_bound,s.solves,s.omitted_samples,s.strategy).unwrap();
 }}
}
fn make(id:&'static str,family:&'static str,lineage:&'static str,n:usize,h:usize,s:&[usize],r:&[usize],q:usize,budget:i128,edge:&[(usize,usize,i128)],diag:&[(usize,i128)],reflect:Option<usize>,step:usize)->Work{
 Work{id,family,lineage,n,h,s:s.to_vec(),r:r.to_vec(),q,budget,edges:edge.to_vec(),diag:diag.to_vec(),reflect,step,weight:2}
}
fn main(){
 let mut aout=BufWriter::new(File::create("results/benchmark-runs.csv").unwrap());
 writeln!(aout,"workload_id,family,lineage,mode,repeat,n,h,sources,receivers,queries,unique_queries,events_per_query,diff_nnz,budget,prep_us,query_us,retained_logical_B,warm_shared_B,logical_peak_estimate_B,warm_initial_build_us,observations,nonzero_truth,fallback_observations,fallback_solves,direct_solves,prep_unit_solves,support_zero,cutoff_values,max_actual_error,max_returned_bound,certified").unwrap();
 let mut pout=BufWriter::new(File::create("results/public-core-runs.csv").unwrap());
 writeln!(pout,"workload_id,family,lineage,requested_mode,repeat,queries,prep_us,query_us,logical_cache_B,retained_capacity_B,query_arrays_upper_B,cache_build_arrays_upper_B,prep_unit_solves,omitted_samples,max_f64_error,empirical_match,actual_mode_or_reason").unwrap();
 let e=[(0,37,1)];let rfull=(0..128).collect::<Vec<_>>();
 let ws=vec![
 make("long_far_24","long_defect","ring128_long037",128,16,&[58,63,70,85],&[15,40,63,70],24,0,&e,&[],Some(37),1),
 make("long_nonzero_24","long_defect","ring128_long037",128,16,&[10,27],&[16,18,20,21],24,0,&e,&[],Some(37),1),
 make("long_zero_24","zero_support","ring128_long037",128,16,&[0,37],&[63,70,85,92],24,0,&e,&[],Some(37),1),
 make("long_mixed_24","long_defect","ring128_long037",128,16,&[0,37,63,70],&[0,37,63,70],24,32,&e,&[],Some(37),1),
 make("long_mixed_1","long_defect","ring128_long037",128,16,&[0,37,63,70],&[0,37,63,70],1,32,&e,&[],Some(37),1),
 make("long_full_4","full_field","ring128_long037",128,16,&[0,37,63,70],&rfull,4,32,&e,&[],Some(37),1),
 make("local_near_12","local_defect","ring96_local01",96,12,&[0,1,2,3],&[0,1,2,3],12,32,&[(0,1,1)],&[],Some(1),1),
 make("local_offsite_12","local_defect","ring96_local01",96,12,&[20,31],&[19,22,30,33],12,0,&[(0,1,1)],&[],Some(1),1),
 make("removed_12","edge_removed","ring64_remove01",64,16,&[0,5,10,22],&[0,1,8,25],12,16,&[(0,1,-2)],&[],Some(1),1),
 make("diagonal_12","diagonal_defect","ring64_diag0",64,16,&[0,1,4,31],&[0,1,4,31],12,256,&[],&[(0,-1)],Some(0),1),
 make("disconnected_B_6","new_connection","ring64_step2_add01",64,16,&[0,5,10,15],&[1,7,12,19],6,32,&[(0,1,1)],&[],Some(1),2),
 make("homogeneous_6","homogeneous","ring64_base",64,16,&[0,5,10,15],&[1,7,12,19],6,0,&[],&[],None,1),
 make("short_single","local_defect","ring32_short",32,4,&[0,1],&[0,2],1,0,&[(0,1,1)],&[],Some(1),1),
 ];
 for w in &ws{
  let (a,b,edges)=graph(w);let v=variants(w);
  let truth=v.iter().map(|e|direct(&a,w.h,e,&w.r).unwrap()).collect::<Vec<_>>();
  let p=w.reflect.map(|c|(0..w.n).map(|x|(c+w.n-x)%w.n).collect::<Vec<_>>());
  exact_work(w,&a,&b,&v,&truth,p.as_deref(),&mut aout);
  public_work(w,&edges,&v,&truth,p.as_deref(),&mut pout);
  println!("{} {} exact values done",w.id,w.h*w.r.len()*w.q);
 }
 aout.flush().unwrap();pout.flush().unwrap();
}
