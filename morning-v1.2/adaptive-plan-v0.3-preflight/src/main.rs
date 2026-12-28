#![forbid(unsafe_code)]
use dcws_exact_trial::{Q,Event,D,MAX_H,MAX_EVENTS,MAX_GAIN,direct};
use dcws_exact_trial::difference::{SupportDirect,ExactCache};
use std::{collections::{VecDeque,BTreeSet},time::Instant,hint::black_box,fs};

const W: usize=16; const N:usize=W*W;
fn vertex(x:usize,y:usize)->usize{y*W+x}
fn us(t:Instant)->f64{t.elapsed().as_secs_f64()*1e6}
struct Rand(u64);
impl Rand{fn next(&mut self,n:usize)->usize{self.0=self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);((self.0>>32)as usize)%n}}
struct Model{dense:Vec<Vec<i128>>,q:Q}
fn edge(a:&mut [Vec<i128>],i:usize,j:usize,w:i128){
    a[i][i]-=w;a[j][j]-=w;a[i][j]+=w;a[j][i]+=w;
}
fn graph(seed:u64,layout:&str)->Model{
    let mut rng=Rand(seed);
    let mut a=vec![vec![0;N];N];for i in 0..N{a[i][i]=2*D;}
    for y in 0..W{for x in 0..W{
        for (nx,ny) in [(x+1,y),(x,y+1)]{
            if nx>=W||ny>=W{continue}
            if x==7&&nx==8 {
                let open=match layout{"closed"=>false,"far-open"|"weak-shortcut"=>y==0,_=>(7..=9).contains(&y)};
                if !open{continue}
            }
            edge(&mut a,vertex(x,y),vertex(nx,ny),(1+rng.next(3))as i128);
        }
    }}
    if layout=="weak-shortcut"{edge(&mut a,vertex(2,13),vertex(13,13),1);}
    let q=Q::from_dense(&a).expect("same validated matrix");
    Model{dense:a,q}
}

/// This index and its source model cannot be mutated or supplied separately.
/// Off-diagonal support is read from the exact matrix that constructed Q.
struct Index<'a>{model:&'a Model,adj:Vec<Vec<usize>>}
impl<'a> Index<'a>{
    fn new(model:&'a Model)->Self{
        let adj=model.dense.iter().enumerate().map(|(i,row)|row.iter().enumerate()
            .filter_map(|(j,&a)|if i!=j&&a!=0{Some(j)}else{None}).collect()).collect();
        Self{model,adj}
    }
    fn payload(&self)->usize{self.adj.iter().map(|v|v.len()).sum::<usize>()*std::mem::size_of::<usize>()}
    fn reach<'b>(&'b self,h:usize,receivers:&'b[usize])->Result<Reach<'b,'a>,&'static str>{
        if h==0||h>MAX_H||receivers.is_empty()||receivers.len()>self.adj.len()||
           receivers.iter().any(|&r|r>=self.adj.len()) {return Err("invalid receivers/h")}
        // Truncated distance sentinel h (not a general infinity). Symmetric Q.
        let mut d=vec![h;self.adj.len()];let mut queue=VecDeque::with_capacity(self.adj.len());
        for &r in receivers{if d[r]!=0{d[r]=0;queue.push_back(r)}}
        while let Some(u)=queue.pop_front(){
            if d[u]+1>=h{continue}
            for &v in &self.adj[u]{if d[v]==h{d[v]=d[u]+1;queue.push_back(v)}}
        }
        Ok(Reach{index:self,receivers,h,d})
    }
}
struct Reach<'r,'m>{index:&'r Index<'m>,receivers:&'r[usize],h:usize,d:Vec<usize>}
impl Reach<'_,'_>{
    fn proves_zero(&self,ev:&[Event])->Result<bool,&'static str>{
        if ev.len()>MAX_EVENTS||ev.iter().any(|e|e.source>=self.d.len()||e.delay>=self.h||
            e.gain< -MAX_GAIN||e.gain>MAX_GAIN){return Err("invalid event")}
        Ok(ev.iter().all(|e|e.gain==0||self.d[e.source]>=self.h-e.delay))
    }
    fn query(&self,e:&[Event])->(Vec<i128>,bool){
        if self.proves_zero(e).unwrap(){(vec![0;self.h*self.receivers.len()],false)}
        else{(direct(&self.index.model.q,self.h,e,self.receivers).unwrap(),true)}
    }
}

#[derive(Clone)]
struct Work{layout:&'static str,seed:u64,h:usize,s:Vec<usize>,r:Vec<usize>,q:Vec<Vec<Event>>}
fn work(seed:u64,layout:&'static str,q:usize)->Work{
    let h=16;let mut rng=Rand(seed^0x70daddaa);
    let mut r=match layout {
        "closed"|"far-open"|"weak-shortcut"=>(0..4).map(|_|vertex(10+rng.next(5),12+rng.next(4))).collect::<Vec<_>>(),
        "near"|"mixed"=>vec![vertex(9,8),vertex(10,8),vertex(9,9),vertex(11,9)],
        "full-field"=>(0..N).collect(),
        _=>unreachable!()
    };
    if layout=="weak-shortcut"{r.push(vertex(13,13));}
    r.sort_unstable();r.dedup();
    let mut queries=vec![];
    for k in 0..q{
        let near=layout=="near"||layout=="full-field"||(layout=="mixed"&&k%2==0);
        let mut ev=vec![];
        for j in 0..4{
            // For mixed, far queries are genuinely far from the opening and
            // right-side receivers. Late start further restricts support.
            let (x,y)=if near{(5+rng.next(3),7+rng.next(3))}
                else if layout=="mixed"{(rng.next(3),13+rng.next(3))}
                else {(rng.next(6),12+rng.next(4))};
            ev.push(Event{source:vertex(x,y),delay:if layout=="mixed"&&!near{8+rng.next(5)}else{rng.next(4)},gain:if j%2==0{256}else{-128}});
        }
        // A weak edge cannot be omitted: exact nonzero support at final
        // samples is checked separately in the negative test.
        if layout=="weak-shortcut"&&k%2==0{ev.push(Event{source:vertex(2,13),delay:0,gain:256});}
        queries.push(ev);
    }
    let s=queries.iter().flatten().map(|e|e.source).collect::<BTreeSet<_>>().into_iter().collect();
    Work{layout,seed,h,s,r,q:queries}
}

fn run(w:&Work,model:&Model,ready:&Index<'_>,mode:&str)->(Vec<Vec<i128>>,usize,f64,f64,usize){
    let prep=Instant::now();
    let (result,solves,prep_time,query_time,logical)=match mode{
       "direct"=>{let p=us(prep);let t=Instant::now();
          let v=w.q.iter().map(|e|direct(&model.q,w.h,e,&w.r).unwrap()).collect::<Vec<_>>();
          (v,w.q.len(),p,us(t),0)}
       "support"=>{let plan=SupportDirect::prepare(&model.q,&w.s,&w.r,w.h).unwrap();let p=us(prep);let t=Instant::now();
          let mut solves=0;let v=w.q.iter().map(|e|{let (v,s)=plan.query_values(e).unwrap();solves+=usize::from(s);v}).collect::<Vec<_>>();
          (v,solves,p,us(t),plan.logical_bytes())}
       "A-bank"=>{let plan=ExactCache::prepare(&model.q,&w.s,&w.r,w.h,None).unwrap();let p=us(prep);let t=Instant::now();
          let v=w.q.iter().map(|e|plan.query(e).unwrap()).collect::<Vec<_>>();
          (v,plan.solves(),p,us(t),plan.logical_bytes())}
       "preflight-cold"=>{let ix=Index::new(model);let plan=ix.reach(w.h,&w.r).unwrap();let p=us(prep);let t=Instant::now();
          let mut solves=0;let v=w.q.iter().map(|e|{let (v,s)=plan.query(e);solves+=usize::from(s);v}).collect::<Vec<_>>();
          (v,solves,p,us(t),ix.payload()+2*N*std::mem::size_of::<usize>())}
       "preflight-ready"=>{let plan=ready.reach(w.h,&w.r).unwrap();let p=us(prep);let t=Instant::now();
          let mut solves=0;let v=w.q.iter().map(|e|{let (v,s)=plan.query(e);solves+=usize::from(s);v}).collect::<Vec<_>>();
          (v,solves,p,us(t),ready.payload()+2*N*std::mem::size_of::<usize>())}
       _=>unreachable!()
    };
    black_box(&result);
    (result,solves,prep_time,query_time,logical)
}

fn main(){
    let mut csv=String::from("layout,seed,h,sources,receivers,queries,repeat,mode,prep_us,query_us,total_us,solves,extra_requested_array_bytes,zero_queries,observations,nonzero_observations\n");
    let modes=["direct","support","A-bank","preflight-cold","preflight-ready"];
    for seed in [71,83,97]{for layout in ["closed","far-open","near","mixed","weak-shortcut","full-field"]{
      for count in [1,16]{
        let w=work(seed,layout,count);let model=graph(seed,layout);let ready=Index::new(&model);
        let reach=ready.reach(w.h,&w.r).unwrap();let truth=w.q.iter().map(|e|direct(&model.q,w.h,e,&w.r).unwrap()).collect::<Vec<_>>();
        let zero=w.q.iter().filter(|e|reach.proves_zero(e).unwrap()).count();
        for (ev,z) in w.q.iter().zip(&truth){if reach.proves_zero(ev).unwrap(){assert!(z.iter().all(|&x|x==0));}}
        let nonzero=truth.iter().flatten().filter(|&&x|x!=0).count();
        for rep in 0..5{
          for k in 0..modes.len(){let mode=modes[(k+rep)%modes.len()];
            let (v,solves,p,t,b)=run(&w,&model,&ready,mode);assert_eq!(v,truth);
            if mode.starts_with("preflight"){assert_eq!(solves,count-zero);}
            csv.push_str(&format!("{},{},{},{},{},{},{rep},{mode},{p:.6},{t:.6},{:.6},{solves},{b},{zero},{},{nonzero}\n",w.layout,w.seed,w.h,w.s.len(),w.r.len(),count,p+t,truth.iter().map(|x|x.len()).sum::<usize>()));
          }
        }
      }
    }}
    fs::write(std::env::args().nth(1).unwrap_or("run.csv".to_string()),csv).unwrap();
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn boundary_delay_and_weak_edge(){
  let m=graph(101,"weak-shortcut");let ix=Index::new(&m);
  let r=[vertex(13,13)];let p=ix.reach(8,&r).unwrap();
  let e=|s,d,g|vec![Event{source:s,delay:d,gain:g}];
  let weak=e(vertex(2,13),6,256);
  assert!(!p.proves_zero(&weak).unwrap());assert_ne!(direct(&m.q,8,&weak,&r).unwrap()[7],0);
  assert!(p.proves_zero(&e(vertex(2,13),7,256)).unwrap());
  assert!(!p.proves_zero(&e(r[0],7,256)).unwrap());
  assert!(p.proves_zero(&e(r[0],0,0)).unwrap());
  assert!(p.proves_zero(&e(N,0,0)).is_err());assert!(p.proves_zero(&e(r[0],8,0)).is_err());
  assert!(p.proves_zero(&e(r[0],0,MAX_GAIN+1)).is_err());
  assert!(ix.reach(0,&r).is_err());assert!(ix.reach(8,&[]).is_err());
 }
 #[test] fn disconnected_and_signed_cancellation(){
  let m=graph(111,"closed");let ix=Index::new(&m);
  let r=[vertex(13,13)];let p=ix.reach(16,&r).unwrap();
  assert!(p.proves_zero(&[Event{source:vertex(1,13),delay:0,gain:256}]).unwrap());
  let ev=[Event{source:r[0],delay:0,gain:256},Event{source:r[0],delay:0,gain:-256}];
  assert!(!p.proves_zero(&ev).unwrap());assert!(direct(&m.q,16,&ev,&r).unwrap().iter().all(|&x|x==0));
 }
}
