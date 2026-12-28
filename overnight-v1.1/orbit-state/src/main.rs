//! OQWS exploratory external-equitable partition of a finite weighted graph.
//! Exact certificate uses small integer ticks (1 tick = 1/64), not arbitrary
//! floating point sums. Constant-class initial values (zero here) and forcing.
//! Distinct from the fixed sparse pair-response cache in wsg-core.
use std::{collections::{BTreeMap,BTreeSet},hint::black_box,time::Instant};

const SCALE:f64=1./64.;

#[derive(Clone)]
struct Graph {
    w:usize,h:usize,d:usize,edges:Vec<(usize,usize,u32)>,
    adj:Vec<Vec<(usize,u32)>>,
}
impl Graph{
    fn n(&self)->usize{self.w*self.h*self.d}
    fn p(&self,x:usize,y:usize,z:usize)->usize{(z*self.h+y)*self.w+x}
    fn xyz(&self,p:usize)->[usize;3]{[p%self.w,p/self.w%self.h,p/(self.w*self.h)]}
    fn canonical(&self,p:usize)->[usize;3]{
        let [x,y,z]=self.xyz(p);
        [x.min(self.w-1-x),y.min(self.h-1-y),z.min(self.d-1-z)]
    }
    fn new(w:usize,h:usize,d:usize)->Self{
        assert!(w>=2&&h>=2&&d>=1);
        let mut g=Self{w,h,d,edges:vec![],adj:vec![vec![];w*h*d]};
        for z in 0..d{for y in 0..h{for x in 0..w{
            let p=g.p(x,y,z);
            for (axis,q) in [(0,(x+1<w).then(||g.p(x+1,y,z))),
                             (1,(y+1<h).then(||g.p(x,y+1,z))),
                             (2,(z+1<d).then(||g.p(x,y,z+1)))]{
                if let Some(q)=q{
                    // Slightly heterogeneous, dyadic, reflection-symmetric weights.
                    // Endpoint scores depend on each coordinate's reflected distance,
                    // and the sum is unchanged by reversal of the edge.
                    let score=g.canonical(p).into_iter().sum::<usize>()+g.canonical(q).into_iter().sum::<usize>();
                    let ticks=match axis{0=>8,1=>6,_=>4}+((score%3)as u32);
                    g.edges.push((p,q,ticks));
                }
            }
        }}}
        g.rebuild_adj().unwrap();g
    }
    fn rebuild_adj(&mut self)->Result<(),&'static str>{
        self.adj=vec![vec![];self.n()];
        let mut seen=BTreeSet::new();let mut degree=vec![0u64;self.n()];
        for &(p,q,w) in &self.edges{
            if p>=self.n()||q>=self.n()||p==q||w==0||!seen.insert((p.min(q),p.max(q))){return Err("invalid edge")}
            degree[p]+=w as u64;degree[q]+=w as u64;
            self.adj[p].push((q,w));self.adj[q].push((p,w));
        }
        // Exact integer check for beta=0: 2*degree*SCALE < 4.
        if 2*degree.into_iter().max().unwrap_or(0)>=256{return Err("CFL")}
        Ok(())
    }
    fn partition(&self)->Vec<usize>{
        let mut classes=BTreeMap::<[usize;3],usize>::new();
        (0..self.n()).map(|p|{let k=self.canonical(p);let next=classes.len();*classes.entry(k).or_insert(next)}).collect()
    }
}

#[derive(Clone,Copy,Debug)]
struct Event{p:usize,t:usize,gain:f64}
fn grouped(n:usize,h:usize,es:&[Event])->Result<Vec<BTreeMap<usize,f64>>,&'static str>{
    if h==0{return Err("horizon")}
    let mut by=vec![BTreeMap::new();h];
    for e in es{
        if e.p>=n||e.t>=h||!e.gain.is_finite(){return Err("event")}
        let a=by[e.t].entry(e.p).or_insert(0.);
        *a+=e.gain;
        if !a.is_finite(){return Err("event sum overflow")}
    }Ok(by)
}
fn direct(g:&Graph,es:&[Event],h:usize)->Result<Vec<f64>,&'static str>{
    let by=grouped(g.n(),h,es)?;
    let mut old=vec![0.;g.n()];let mut u=old.clone();let mut next=old.clone();let mut out=Vec::with_capacity(g.n()*h);
    for input in by {
        for i in 0..g.n(){
            let mut l=0.;for &(j,w) in &g.adj[i]{l+=w as f64*SCALE*(u[j]-u[i]);}
            next[i]=2.*u[i]-old[i]+l;
        }
        for (p,v) in input{next[p]+=v;}
        if next.iter().any(|v|!v.is_finite()){return Err("nonfinite")}
        out.extend_from_slice(&next);
        std::mem::swap(&mut old,&mut u);std::mem::swap(&mut u,&mut next);
    }Ok(out)
}

struct Orbit {
    class:Vec<usize>, members:Vec<Vec<usize>>, rows:Vec<Vec<(usize,u64)>>,
    asymmetric_directed_entries:usize,
}
impl Orbit{
    fn certify(g:&Graph,class:&[usize])->Result<Self,&'static str>{
        if class.len()!=g.n(){return Err("class length")}
        let n=class.iter().copied().max().ok_or("empty")?+1;
        if n>g.n(){return Err("class range")}
        let mut members=vec![vec![];n];
        for (p,&c) in class.iter().enumerate(){members[c].push(p);}
        if members.iter().any(|m|m.is_empty()){return Err("empty class")}
        let mut rows=vec![];
        for (c,sites) in members.iter().enumerate(){
            let mut expected=None::<Vec<(usize,u64)>>;
            // For graph Laplacian external class sums suffice (internal
            // edge flux from a common state is zero). Integer tick sums.
            for &p in sites{
                let mut m=BTreeMap::<usize,u64>::new();
                for &(q,w) in &g.adj[p]{
                    if class[q]!=c{*m.entry(class[q]).or_default()+=w as u64;}
                }
                let r:Vec<_>=m.into_iter().collect();
                if let Some(e)=&expected{if *e!=r{return Err("external equitable condition")}}
                else {expected=Some(r);}
            }
            rows.push(expected.unwrap());
        }
        let mut asym=0;
        for (i,es) in rows.iter().enumerate(){
            for &(j,qij) in es{
                let qji=rows[j].iter().find(|&&(c,_)|c==i).map(|&(_,w)|w).ok_or("no reciprocal edge")?;
                assert_eq!(members[i].len() as u64*qij,members[j].len() as u64*qji);
                if qij!=qji{asym+=1;}
            }
        }
        Ok(Self{class:class.to_vec(),members,rows,asymmetric_directed_entries:asym})
    }
    fn n(&self)->usize{self.members.len()}
    fn input(&self,es:&[Event],h:usize)->Result<Vec<BTreeMap<usize,f64>>,&'static str>{
        let original=grouped(self.class.len(),h,es)?;
        let mut reduced=Vec::with_capacity(h);
        for input in original{
            let mut cval=BTreeMap::<usize,(f64,usize)>::new();
            for (p,v) in input{
                let c=self.class[p];
                let e=cval.entry(c).or_insert((v,0));
                // Strict equality of aggregated point forcing; absent points
                // implicitly zero. Equal class total by itself is not enough.
                if v!=e.0{return Err("nonconstant class forcing")}
                e.1+=1;
            }
            let mut a=BTreeMap::new();
            for (c,(v,count)) in cval{
                if v!=0.&&count!=self.members[c].len(){return Err("incomplete class forcing")}
                if v!=0.{a.insert(c,v);}
            }
            reduced.push(a);
        }Ok(reduced)
    }
    /// Returns a fully expanded t-major output, and includes compression
    /// input certification, reduced step and expansion in measured query time.
    fn solve(&self,es:&[Event],h:usize)->Result<(Vec<f64>,f64,f64),&'static str>{
        let verify=Instant::now();let by=self.input(es,h)?;let verify_ms=ms(verify);
        let start=Instant::now();
        let mut old=vec![0.;self.n()];let mut u=old.clone();let mut next=old.clone();
        let mut reduced=Vec::with_capacity(h*self.n());
        for input in by{
            for i in 0..self.n(){
                let mut l=0.;for &(j,w) in &self.rows[i]{l+=w as f64*SCALE*(u[j]-u[i]);}
                next[i]=2.*u[i]-old[i]+l;
            }
            for(p,v)in input{next[p]+=v;}
            if next.iter().any(|v|!v.is_finite()){return Err("nonfinite")}
            reduced.extend_from_slice(&next);
            std::mem::swap(&mut old,&mut u);std::mem::swap(&mut u,&mut next);
        }
        let step_ms=ms(start);
        let mut expanded=Vec::with_capacity(h*self.class.len());
        for t in 0..h{for &c in &self.class{expanded.push(reduced[t*self.n()+c]);}}
        Ok((expanded,verify_ms,step_ms))
    }
}
fn ms(t:Instant)->f64{t.elapsed().as_secs_f64()*1000.}
fn maxerr(a:&[f64],b:&[f64])->f64{assert_eq!(a.len(),b.len());a.iter().zip(b).map(|(&x,&y)|{assert!(x.is_finite()&&y.is_finite());(x-y).abs()}).fold(0.,f64::max)}

fn events(g:&Graph,o:&Orbit,k:usize)->Vec<Event>{
    let mut vertices=vec![g.p(3+k%4,3+k%5,if g.d>1{2+k%3}else{0})];
    // Include a central orbit where odd dimensions allow smaller orbit size.
    vertices.push(g.p(g.w/2,g.h/2,g.d/2));
    let mut events=vec![];
    for (i,p) in vertices.into_iter().enumerate(){
        let c=o.class[p];
        for t in 0..11{
            let z=(t as f64-5.)/1.7;
            let v=(0.08+0.01*(i+k)as f64)*if (i+k)%3==0{-1.}else{1.}*(1.-z*z)*(-0.5*z*z).exp();
            for &q in &o.members[c]{events.push(Event{p:q,t:t+i*7+k%8,gain:v});}
        }
    }
    events
}
fn benchmark(label:&str,w:usize,h:usize,d:usize,steps:usize,queries:usize){
    let g=Graph::new(w,h,d);
    // Inputs prepared outside measurement, both methods use identical events.
    let mapping=|| if label=="2D-identity" {(0..g.n()).collect()} else {g.partition()};
    let initial=Orbit::certify(&g,&mapping()).unwrap();
    let inputs:Vec<_>=(0..queries).map(|i|events(&g,&initial,i)).collect();
    for rep in 0..3{
        let t=Instant::now();let o=black_box(Orbit::certify(&g,&mapping()).unwrap());let prep=ms(t);
        if w%2!=0||h%2!=0||(d>1&&d%2!=0){assert!(o.asymmetric_directed_entries>0);}
        let mut direct_ms=0.;let mut reduced_ms=0.;let mut input_ms=0.;let mut step_ms=0.;let mut err=0_f64;
        for e in &inputs{
            let (ref_,out,verify,step)=if rep%2==0{
                let t=Instant::now();let ref_=black_box(direct(&g,e,steps).unwrap());direct_ms+=ms(t);
                let t=Instant::now();let (out,v,s)=black_box(o.solve(e,steps).unwrap());reduced_ms+=ms(t);(ref_,out,v,s)
            }else{
                let t=Instant::now();let (out,v,s)=black_box(o.solve(e,steps).unwrap());reduced_ms+=ms(t);
                let t=Instant::now();let ref_=black_box(direct(&g,e,steps).unwrap());direct_ms+=ms(t);(ref_,out,v,s)
            };
            input_ms+=verify;step_ms+=step;
            err=err.max(maxerr(&ref_,&out));
        }
        assert!(err<1.0e-10, "state mismatch {err}");
        println!("{label},{w},{h},{d},{steps},{queries},{rep},{},{},{},{},{},{},{},{},{prep:.9},{direct_ms:.9},{reduced_ms:.9},{:.9},{input_ms:.9},{step_ms:.9},{:.12e}",
                 g.n(),o.n(),o.asymmetric_directed_entries,o.members.iter().map(Vec::len).min().unwrap(),o.members.iter().map(Vec::len).max().unwrap(),
                 24*g.n(),24*o.n(),8*steps*g.n(),prep+reduced_ms,err);
        println!("# {label} intermediate_reduced_full_trace_B={} (extra); reduced row weights use mass-weighted relation",8*steps*o.n());
    }
}
fn negatives(){
    let g=Graph::new(9,7,1);let o=Orbit::certify(&g,&g.partition()).unwrap();
    let e=[Event{p:g.p(0,0,0),t:0,gain:1.}];
    assert!(o.solve(&e,8).is_err());
    let a=direct(&g,&e,8).unwrap();
    let p=g.p(0,0,0);let q=g.p(8,0,0);assert_eq!(o.class[p],o.class[q]);assert_eq!((a[p]-a[q]).abs(),1.);
    println!("# nonconstant class: rejected, direct t0 orbit spread=1");
    let balanced=[Event{p:g.p(0,0,0),t:0,gain:1.},Event{p:g.p(8,0,0),t:0,gain:-1.}];
    assert!(o.solve(&balanced,8).is_err());
    let all:Vec<_>=o.members[o.class[p]].iter().map(|&p0|Event{p:p0,t:0,gain:if p0==p{2.}else{1.}}).collect();
    assert!(o.solve(&all,8).is_err());
    println!("# class-total zero and all-members-present-but-inconsistent gain both rejected");
    let mut bad=g.clone();bad.edges[0].2+=1;bad.rebuild_adj().unwrap();
    assert!(Orbit::certify(&bad,&g.partition()).is_err());
    println!("# inequitable altered edge: certificate rejected");
    let invalid=[Event{p:g.n(),t:0,gain:1.}];
    assert!(o.solve(&invalid,8).is_err());
    let overflow=[Event{p:0,t:0,gain:f64::MAX},Event{p:0,t:0,gain:f64::MAX}];
    assert!(o.solve(&overflow,8).is_err());
    // Valid aggregate duplicates can cancel on a subset: implicit zero
    // is equal to explicitly aggregated zero, so reject only actual mismatch.
    let zeros=[Event{p:0,t:0,gain:1.},Event{p:0,t:0,gain:-1.}];
    let (out,_,_)=o.solve(&zeros,8).unwrap();assert!(out.iter().all(|v|*v==0.));
    println!("# invalid/overflow event rejected; duplicate zero aggregate accepted");
    // Odd width gives distinct orbit sizes and ordinary row asymmetry.
    assert!(o.members.iter().map(Vec::len).min().unwrap()<o.members.iter().map(Vec::len).max().unwrap());
    assert!(o.asymmetric_directed_entries>0);
    for (i,es) in o.rows.iter().enumerate(){
        for &(j,qij) in es{
            let qji=o.rows[j].iter().find(|&&(c,_)|c==i).unwrap().1;
            if qij!=qji{
                println!("# ordinary quotient asymmetry qij={qij} qji={qji} mi={} mj={}",o.members[i].len(),o.members[j].len());
                return;
            }
        }
    }
    unreachable!()
}
fn main(){
    negatives();
    println!("case,w,h,d,horizon,queries,rep,vertices,classes,quotient_asymmetric_directed_entries,min_class,max_class,direct_state_B,quotient_state_B,expanded_trace_B,prep_ms,direct_query_total_ms,quotient_query_total_ms,quotient_including_prep_ms,input_cert_query_total_ms,reduced_evolution_query_total_ms,max_full_field_abs_error");
    for (name,w,h,d,t,q) in [
        ("2D-even",64,48,1,120,1),("2D-even",64,48,1,120,8),
        ("2D-odd",65,49,1,120,8),("3D-odd",17,15,13,100,8),
        ("3D-even",18,16,14,100,8),("2D-short",64,48,1,20,1),("2D-identity",64,48,1,120,8),
    ]{benchmark(name,w,h,d,t,q);}
}
