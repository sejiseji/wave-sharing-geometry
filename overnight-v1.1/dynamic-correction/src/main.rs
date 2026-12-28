//! Exploratory finite-horizon game/graph experiment, beta=0 only.
//! Time-varying edge updates through a fixed baseline impulse response.
//! Not a physical disaster model, not a claim of new Duhamel principle.
use std::{collections::{BTreeMap,BTreeSet},hint::black_box,time::Instant};
use wsg_core::{Event,Model,Strategy};

const W:f64=0.12;
const BUDGET:usize=64*1024*1024;

#[derive(Clone,Copy,Debug)]
struct Edge { a:usize,b:usize,w0:f64 }
#[derive(Clone,Copy,Debug)]
struct Switch { step:usize,edge:usize,weight:f64 }
#[derive(Clone,Debug)]
struct Fixture {
    n:usize, h:usize, edges:Vec<Edge>, switches:Vec<Switch>,
    sources:Vec<usize>, receivers:Vec<usize>, name:&'static str,
}
impl Fixture{
    fn validate(&self)->Result<(),&'static str>{
        if self.n==0||self.h<2||self.sources.is_empty()||self.receivers.is_empty(){return Err("empty")}
        let mut mx:Vec<_>=self.edges.iter().map(|e|e.w0).collect();
        let mut seen=BTreeSet::new();
        for e in &self.edges{
            if e.a>=self.n||e.b>=self.n||e.a==e.b||!e.w0.is_finite()||e.w0<0.{return Err("edge")}
            if !seen.insert((e.a.min(e.b),e.a.max(e.b))){return Err("duplicate edge")}
        }
        let mut times=BTreeSet::new();
        for a in &self.switches{
            if a.step>=self.h-1||a.edge>=self.edges.len()||!a.weight.is_finite()||a.weight<0.{return Err("switch")}
            if !times.insert((a.step,a.edge)){return Err("duplicate switch")}
            mx[a.edge]=mx[a.edge].max(a.weight);
        }
        // Conservative shared upper bound across all allowed weights.
        let mut d:Vec<f64>=vec![0.;self.n];
        for (e,w) in self.edges.iter().zip(mx){d[e.a]+=w;d[e.b]+=w;}
        if 2.*d.into_iter().fold(0.,f64::max)>=4.{return Err("CFL upper bound")}
        if self.sources.iter().chain(&self.receivers).any(|&p|p>=self.n){return Err("node")}
        Ok(())
    }
    fn by_step(&self)->Vec<Vec<Switch>>{
        let mut t=vec![vec![];self.h];
        for &s in &self.switches{t[s.step].push(s)}
        t
    }
    fn changed_edges(&self)->Vec<usize>{
        self.switches.iter().map(|s|s.edge).collect::<BTreeSet<_>>().into_iter().collect()
    }
    fn augmented_sites(&self)->(Vec<usize>,Vec<usize>){
        let mut s:BTreeSet<_>=self.sources.iter().copied().collect();
        let mut r:BTreeSet<_>=self.receivers.iter().copied().collect();
        for i in self.changed_edges(){let e=self.edges[i];s.insert(e.a);s.insert(e.b);r.insert(e.a);r.insert(e.b);}
        (s.into_iter().collect(),r.into_iter().collect())
    }
    fn valid_events(&self,e:&[Event])->bool{
        e.iter().all(|x|self.sources.contains(&x.source)&&x.delay<self.h&&x.gain.is_finite())
    }
}

fn wall_case(name:&'static str,width:usize,height:usize,h:usize)->Fixture{
    let mid=width/2-1;
    let mut edges=vec![];
    let mut doors=vec![usize::MAX;height];
    for y in 0..height{for x in 0..width{
        let p=y*width+x;
        if x+1<width {
            let w0=if x==mid{
                doors[y]=edges.len();
                if (name=="close-reopen"||name=="multi")&&y==height/2{W}else{0.}
            }else{W};
            edges.push(Edge{a:p,b:p+1,w0});
        }
        if y+1<height{edges.push(Edge{a:p,b:p+width,w0:W});}
    }}
    let mut sw=vec![];
    let mut add=|step:usize,y:usize,w:f64|sw.push(Switch{step,edge:doors[y],weight:w});
    match name{
        "open-close" => {add(10,height/2,W);add(90,height/2,0.);}
        "close-reopen" => {add(0,height/2,0.);add(70,height/2,W);}
        "multi"=>{
            add(0,height/2,0.);
            add(12,height/2-3,W);
            add(38,height/2-3,0.5*W);
            add(54,height/2+3,W);
            add(78,height/2-3,0.);
            add(84,height/2,W);
            add(101,height/2+3,0.);
        }
        "many" | "long"=>{
            for y in 0..height{
                add(8,y,W);
                if y%2==0{add(h/2,y,0.);add(3*h/4,y,0.5*W);}
            }
        }
        "full" => {add(8,height/2,W);add(75,height/2,0.);}
        _=>panic!("unknown case")
    }
    let s=vec![height/2*width+5,(height/2-3)*width+7];
    let r=if name=="full"{(0..width*height).collect()}else{
        vec![height/2*width+width-5,(height/2-4)*width+width-7,(height/2+4)*width+width-5,height/2*width+7]
    };
    let f=Fixture{n:width*height,h,edges,switches:sw,sources:s,receivers:r,name};
    f.validate().unwrap();f
}

fn external(f:&Fixture,k:usize)->Vec<Event>{
    let mut e=vec![];
    for i in 0..(1+k%2){
        let p=f.sources[(i+k)%f.sources.len()];
        let d=1+(k*7+i*4)%15;
        let scale=(0.07+0.01*(k%5) as f64)*if k%3==0{-1.}else{1.};
        for j in 0..9{
            let z=(j as f64-4.)/1.5;
            e.push(Event{source:p,delay:d+j,gain:scale*(1.-z*z)*(-0.5*z*z).exp()});
        }
    }e
}

/// Independent direct reference: compute time-dependent weighted edge fluxes
/// from actual edge weights at each transition. Does not use baseline H.
fn direct(f:&Fixture,r:&[usize],events:&[Event],dynamic:bool)->Vec<f64>{
    assert!(f.valid_events(events));
    let mut by_source=vec![vec![];f.h];
    for &e in events{by_source[e.delay].push(e);}
    let by_step=f.by_step();
    let mut weights:Vec<_>=f.edges.iter().map(|e|e.w0).collect();
    let mut u=vec![0.;f.n];let mut old=u.clone();let mut next=u.clone();let mut l=u.clone();
    let mut out=Vec::with_capacity(f.h*r.len());
    // t=0 is the record immediately after external t=0 events.
    for e in &by_source[0]{u[e.source]+=e.gain;}
    out.extend(r.iter().map(|&p|u[p]));
    for t in 0..f.h-1{
        if dynamic{for a in &by_step[t]{weights[a.edge]=a.weight;}}
        l.fill(0.);
        for (e,&w) in f.edges.iter().zip(&weights){
            if w!=0.{let flux=w*(u[e.b]-u[e.a]);l[e.a]+=flux;l[e.b]-=flux;}
        }
        for p in 0..f.n{next[p]=2.*u[p]-old[p]+l[p];}
        for e in &by_source[t+1]{next[e.source]+=e.gain;}
        out.extend(r.iter().map(|&p|next[p]));
        std::mem::swap(&mut old,&mut u);std::mem::swap(&mut u,&mut next);
    }
    out
}

struct BaselineRows{
    h:usize,s:Vec<usize>,r:Vec<usize>,row_for_vertex:Vec<Option<usize>>,
    receiver_for_vertex:Vec<Option<usize>>,
    trace:Vec<Vec<f64>>,core_logical:usize,core_retained:usize,solves:usize,
    // The extraction is intentionally simple. Retained numerical payload only
    // is reported; indices, Vec headers, allocator & working arrays excluded.
}
impl BaselineRows{
    fn build(f:&Fixture)->Self{
        f.validate().unwrap();
        let(s,r)=f.augmented_sites();
        let base:Vec<_>=f.edges.iter().filter(|e|e.w0>0.).map(|e|(e.a,e.b,e.w0)).collect();
        let m=Model::new(f.n,&base,0.).unwrap();
        let prepared=m.prepare(&s,&r,f.h,&[],Strategy::Composed,BUDGET,s.len()).unwrap();
        let st=prepared.stats();
        let(core_logical,core_retained,solves)=(st.logical_bytes,st.retained_capacity_bytes,st.solves);
        let mut trace=vec![];
        let mut row_for_vertex=vec![None;f.n];let mut receiver_for_vertex=vec![None;f.n];
        for (i,&p) in s.iter().enumerate(){
            row_for_vertex[p]=Some(i);
            trace.push(prepared.query(&m,&[Event{source:p,delay:0,gain:1.}]).unwrap());
        }
        for (i,&p) in r.iter().enumerate(){receiver_for_vertex[p]=Some(i);}
        Self{h:f.h,s,r,row_for_vertex,receiver_for_vertex,trace,core_logical,core_retained,solves}
    }
    fn payload(&self)->usize{self.trace.iter().map(|v|v.len()*8).sum()}
    fn add(&self,out:&mut[f64],p:usize,delay:usize,gain:f64){
        assert!(gain.is_finite()&&delay<self.h);
        if gain==0.{return;}
        let row=&self.trace[self.row_for_vertex[p].expect("unknown baseline source")];
        let nr=self.r.len();let offset=delay*nr;
        // Write future observations only. No overwrite before delay.
        for (v,&k) in out[offset..].iter_mut().zip(row){*v+=gain*k;}
    }
    fn static_query(&self,es:&[Event])->Vec<f64>{
        let mut out=vec![0.;self.h*self.r.len()];
        for e in es{self.add(&mut out,e.source,e.delay,e.gain);}
        out
    }
    fn user_only(&self, f:&Fixture, all:&[f64])->Vec<f64>{
        let mut out=Vec::with_capacity(self.h*f.receivers.len());
        for t in 0..self.h{
            for &p in &f.receivers {out.push(all[t*self.r.len()+self.receiver_for_vertex[p].unwrap()]);}
        }out
    }
    fn corrected(&self,f:&Fixture,events:&[Event])->(Vec<f64>,usize){
        assert!(f.valid_events(events));
        let mut out=self.static_query(events);
        let nr=self.r.len();
        let by_step=f.by_step();
        let mut active=BTreeMap::<usize,f64>::new();
        let mut n=0;
        for t in 0..self.h-1 {
            for a in &by_step[t]{
                let delta=a.weight-f.edges[a.edge].w0;
                if delta==0.{active.remove(&a.edge);}else{active.insert(a.edge,delta);}
            }
            // Every correction computed from the already-known t record.
            // Even if one correction is accumulated immediately, it starts
            // at t+1, so cannot affect any other correction's t input.
            for (&idx,&delta) in &active{
                let e=f.edges[idx];
                let a=out[t*nr+self.receiver_for_vertex[e.a].unwrap()];
                let b=out[t*nr+self.receiver_for_vertex[e.b].unwrap()];
                let gain=delta*(b-a);
                assert!(gain.is_finite());
                if gain!=0.{
                    self.add(&mut out,e.a,t+1,gain);
                    self.add(&mut out,e.b,t+1,-gain);
                    n+=2;
                }
            }
        }
        (out,n)
    }
}
fn peak(a:&[f64])->f64{a.iter().map(|x|x.abs()).fold(0.,f64::max)}
fn err(a:&[f64],b:&[f64])->f64{assert_eq!(a.len(),b.len());a.iter().zip(b).map(|(&x,&y)|{assert!(x.is_finite()&&y.is_finite());(x-y).abs()}).fold(0.,f64::max)}
fn ms(t:Instant)->f64{t.elapsed().as_secs_f64()*1000.}

fn timings(f:&Fixture,nq:usize){
    let es:Vec<_>=(0..nq).map(|i|external(f,i)).collect();
    for rep in 0..3{
        let t=Instant::now();let b=black_box(BaselineRows::build(f));let prep=ms(t);
        let mut direct_ms=0.;let mut corrected_ms=0.;let mut direct_peak=0_f64;let mut diff=0_f64;
        let mut stale_err=0_f64;let mut stale_user=0_f64;let mut base_err=0_f64;let mut user_err=0_f64;let mut events=0;
        for e in &es{
            // Time direct user observations only and corrected augmented
            // computation + user extraction. Audit all endpoints outside.
            let (v,user,ref_user,n)=if rep%2==0{
                let t=Instant::now();let public=black_box(direct(f,&f.receivers,e,true));direct_ms+=ms(t);
                let t=Instant::now();let(v,n)=black_box(b.corrected(f,e));let user=black_box(b.user_only(f,&v));corrected_ms+=ms(t);
                (v,user,public,n)
            }else{
                let t=Instant::now();let(v,n)=black_box(b.corrected(f,e));let user=black_box(b.user_only(f,&v));corrected_ms+=ms(t);
                let t=Instant::now();let public=black_box(direct(f,&f.receivers,e,true));direct_ms+=ms(t);
                (v,user,public,n)
            };
            let refv=direct(f,&b.r,e,true);
            let stale=b.static_query(e);let false_base=direct(f,&b.r,e,false);
            base_err=base_err.max(err(&stale,&false_base));
            stale_err=stale_err.max(err(&stale,&refv));
            stale_user=stale_user.max(err(&b.user_only(f,&stale),&ref_user));
            diff=diff.max(err(&v,&refv));user_err=user_err.max(err(&user,&ref_user));direct_peak=direct_peak.max(peak(&refv));events+=n;
        }
        assert!(diff<1e-9&&user_err<1e-9&&base_err<1e-9,"dynamic difference {diff}");
        assert!(stale_err>1e-5&&stale_user>1e-5,"fixture did not distinguish stale static cache");
        if f.name=="open-close" {assert!(events>0);}
        println!("{},{},{},{},{},{},{},{},{},{},{},{},{:.9},{:.9},{:.9},{:.9},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}",
                 f.name,f.n,f.h,f.changed_edges().len(),f.receivers.len(),b.r.len(),f.sources.len(),b.s.len(),nq,rep,b.payload(),b.solves,prep,direct_ms,corrected_ms,prep+corrected_ms,diff,user_err,base_err,stale_err,stale_user,direct_peak);
        println!("# {} rep{} core-logical={} core-retained={} correction_events={}",f.name,rep,b.core_logical,b.core_retained,events);
    }
}

fn two_vertex(){
    let f=Fixture{n:2,h:3,edges:vec![Edge{a:0,b:1,w0:0.}],switches:vec![Switch{step:0,edge:0,weight:0.2}],sources:vec![0],receivers:vec![1],name:"two"};
    f.validate().unwrap();let b=BaselineRows::build(&f);
    let e=[Event{source:0,delay:0,gain:1.}];
    let r=direct(&f,&b.r,&e,true);
    let (corr,_)=b.corrected(&f,&e);
    assert!(err(&r,&corr)<1e-14);
    let expected=[1.,0.,1.8,0.2,2.28,0.72];
    assert!(err(&corr,&expected)<1e-14);
    let mut invalid=f.clone();invalid.switches[0].edge=99;assert!(invalid.validate().is_err());
    invalid=f.clone();invalid.switches[0].weight=2.1;assert!(invalid.validate().is_err());
    invalid=f.clone();invalid.switches.push(invalid.switches[0]);assert!(invalid.validate().is_err());
    println!("# two-vertex first-transition analytic causal check passed, invalid edge/CFL/duplicate switch rejected");
}

fn nonreciprocal_and_simultaneous(){
    let mut f=Fixture{n:3,h:3,edges:vec![Edge{a:0,b:1,w0:0.},Edge{a:1,b:2,w0:0.}],
        switches:vec![Switch{step:0,edge:0,weight:0.2},Switch{step:1,edge:0,weight:0.},Switch{step:1,edge:1,weight:0.2}],
        sources:vec![0,1,2],receivers:vec![0,1,2],name:"three"};
    f.validate().unwrap();
    let b=BaselineRows::build(&f);
    let es=[Event{source:0,delay:0,gain:1.}];
    let rev=[Event{source:2,delay:0,gain:1.}];
    let d=direct(&f,&b.r,&es,true);let r=direct(&f,&b.r,&rev,true);
    let (a,_)=b.corrected(&f,&es);let (ar,_)=b.corrected(&f,&rev);
    assert!(err(&d,&a)<1e-14&&err(&r,&ar)<1e-14);
    let forward=a[8];let backward=ar[6];
    assert!((forward-0.04).abs()<1e-14&&backward==0.);
    println!("# temporal_nonreciprocity forward_t2={forward:.12e} reverse_t2={backward:.12e}");
    f.switches=vec![Switch{step:0,edge:0,weight:0.2},Switch{step:0,edge:1,weight:0.2}];
    let b=BaselineRows::build(&f);let es=[Event{source:1,delay:0,gain:1.}];
    let (a,_)=b.corrected(&f,&es);let d=direct(&f,&b.r,&es,true);
    assert!(err(&a,&d)<1e-14&&err(&a[3..6],&[0.2,1.6,0.2])<1e-14);
    f.switches.reverse();
    let (rev,_)=b.corrected(&f,&es);
    assert_eq!(err(&a,&rev),0.0);
    println!("# simultaneous_neighbor_switches same t old-state and ordering check passed");
}
fn parametric_growth(){
    // Two-vertex antisymmetric mode: q=2-2w. The period q sequence
    // (7/4,7/4,1/4) gives monodromy trace -191/64, determinant 1.
    // Every frozen update passes 2*w<4, but the changing system is unstable.
    let mut f=Fixture{n:2,h:31,edges:vec![Edge{a:0,b:1,w0:0.125}],switches:vec![],
        sources:vec![0,1],receivers:vec![0,1],name:"parametric"};
    for t in 0..f.h-1{f.switches.push(Switch{step:t,edge:0,weight:if t%3==2{0.875}else{0.125}});}
    f.validate().unwrap();
    let es=[Event{source:0,delay:0,gain:1.},Event{source:1,delay:0,gain:-1.}];
    let b=BaselineRows::build(&f);let (a,_)=b.corrected(&f,&es);let d=direct(&f,&b.r,&es,true);
    let peak=peak(&d);let e=err(&d,&a);
    assert!(peak>1000.);
    assert!(e/peak<1e-10);
    println!("# parametric_growth individually-CFL-valid peak={peak:.12e} max_abs_error={e:.12e} peak_normalized={:.12e}",e/peak);
}
fn main(){
    two_vertex();nonreciprocal_and_simultaneous();parametric_growth();
    println!("case,vertices,horizon,changed_edges,user_observations,augmented_observations,external_sources,augmented_sources,queries,rep,extracted_payload_B,core_precompute_solves,prep_ms,direct_user_query_total_ms,corrected_with_user_extraction_query_total_ms,corrected_including_prep_ms,max_dynamic_augmented_abs_error,max_dynamic_user_abs_error,max_static_ref_error,max_stale_static_augmented_error,max_stale_static_user_error,reference_peak");
    if std::env::args().any(|x|x=="--single"){
        timings(&wall_case("open-close",26,18,140),1);
        return;
    }
    for (name,w,h,t,q) in [
        ("open-close",26,18,140,8),
        ("close-reopen",26,18,140,8),
        ("multi",26,18,140,8),
        ("many",26,18,140,8),
        ("long",26,18,280,4),
        ("full",22,16,100,4),
    ]{timings(&wall_case(name,w,h,t),q);}
}
