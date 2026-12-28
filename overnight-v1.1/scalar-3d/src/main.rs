//! Synthetic 3D fixed scalar graph experiment. No elastic/vector, real-world hazard,
//! electromagnetic or acoustic physical validation. Independent Cartesian stencil.
use std::{collections::VecDeque,f64::consts::PI,hint::black_box,time::Instant};
use wsg_core::{Model,Strategy,Event};
const X:usize=16;const Y:usize=12;const Z:usize=10;const N:usize=X*Y*Z;const H:usize=64;const W:f64=0.1;const BUDGET:usize=64<<20;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Fixture{Flat,Aperture,Asymmetric,Closed}
fn id(x:usize,y:usize,z:usize)->usize{(z*Y+y)*X+x}
fn xyz(i:usize)->(usize,usize,usize){(i%X,(i/X)%Y,i/(X*Y))}
fn open(f:Fixture,i:usize)->bool {let (x,y,z)=xyz(i); if f==Fixture::Flat{return true}
    let aperture=(4..8).contains(&y)&&(3..7).contains(&z);
    if x==8 && (f==Fixture::Closed||!aperture) {return false}
    // Fixed 3D block past the aperture, symmetric in y/z.
    !((10..12).contains(&x)&&(5..7).contains(&y)&&(4..6).contains(&z))
}
fn weight(f:Fixture,p:usize,q:usize)->f64{if f==Fixture::Asymmetric&&(p==id(5,2,1)||q==id(5,2,1)){0.06}else{W}}
fn neighbors(i:usize)->[Option<usize>;6]{let (x,y,z)=xyz(i);[
    if x>0{Some(i-1)}else{None},if x+1<X{Some(i+1)}else{None},
    if y>0{Some(i-X)}else{None},if y+1<Y{Some(i+X)}else{None},
    if z>0{Some(i-X*Y)}else{None},if z+1<Z{Some(i+X*Y)}else{None}]}
fn graph(f:Fixture)->Model{let mut es=vec![];
    for z in 0..Z{for y in 0..Y{for x in 0..X{let p=id(x,y,z);if !open(f,p){continue}
        for q in [if x+1<X{Some(id(x+1,y,z))}else{None},if y+1<Y{Some(id(x,y+1,z))}else{None},if z+1<Z{Some(id(x,y,z+1))}else{None}].into_iter().flatten(){if open(f,q){es.push((p,q,weight(f,p,q)))}}
    }}} Model::new(N,&es,0.).unwrap()}
fn generator(axis:usize)->Vec<usize>{(0..N).map(|i|{let(x,y,z)=xyz(i);match axis{0=>id(X-1-x,y,z),1=>id(x,Y-1-y,z),_=>id(x,y,Z-1-z)}}).collect()}
fn gens(f:Fixture)->Vec<Vec<usize>>{match f{Fixture::Flat=>vec![generator(0),generator(1),generator(2)],Fixture::Asymmetric=>vec![],_=>vec![generator(1),generator(2)]}}
fn points(xs:[usize;2])->Vec<usize>{let mut o=vec![];for x in xs{for y in [2,Y-3]{for z in [1,Z-2]{o.push(id(x,y,z));}}}o}
fn source()->Vec<usize>{points([2,4])}
fn receiver()->Vec<usize>{points([11,13])}
fn queries(s:&[usize],n:usize)->Vec<Vec<Event>>{(0..n).map(|k|(0..3+k%3).map(|j|Event{source:s[(k*3+j*5)%s.len()],delay:(3*k+5*j)%12,gain:if (k+j)%2==0{0.7/(1+j)as f64}else{-0.35/(1+j)as f64}}).collect()).collect()}
// Separate scalar Cartesian solver: does not construct or use core edges/adjacency/cache.
struct Ref{nbr:Vec<[Option<(usize,f64)>;6]>}
impl Ref{fn new(f:Fixture)->Self{let nbr=(0..N).map(|i|{let mut row=[None;6];if open(f,i){for(j,p)in neighbors(i).into_iter().enumerate(){if let Some(q)=p{if open(f,q){row[j]=Some((q,weight(f,i,q)));}}}}row}).collect();Self{nbr}}
fn run(&self,e:&[Event],r:&[usize],h:usize)->Vec<f64>{let mut old=vec![0.;N];let mut u=old.clone();let mut next=old.clone();let mut out=Vec::with_capacity(h*r.len());let mut by=vec![Vec::new();h];for &x in e{by[x.delay].push(x);}
    for row in by {for i in 0..N{let d=self.nbr[i].iter().flatten().map(|&(j,w)|w*(u[j]-u[i])).sum::<f64>();next[i]=2.*u[i]-old[i]+d;}
        for x in row{next[x.source]+=x.gain;}for &p in r{out.push(next[p]);}std::mem::swap(&mut old,&mut u);std::mem::swap(&mut u,&mut next);}
    out}
fn distance(&self,s:usize)->Vec<usize>{let mut d=vec![usize::MAX;N];let mut q=VecDeque::from([s]);d[s]=0;while let Some(i)=q.pop_front(){for &(j,_) in self.nbr[i].iter().flatten(){if d[j]==usize::MAX{d[j]=d[i]+1;q.push_back(j);}}}d}}
fn error(a:&[f64],b:&[f64])->f64{assert_eq!(a.len(),b.len());a.iter().zip(b).map(|(&u,&v)|{assert!(u.is_finite()&&v.is_finite());(u-v).abs()}).fold(0.,f64::max)}
fn peak(a:&[f64])->f64{a.iter().map(|v|v.abs()).fold(0.,f64::max)}
fn checks(f:Fixture){let m=graph(f);let r=receiver();let s=source();let rf=Ref::new(f);let gg=gens(f);
    let p=m.prepare(&s,&r,H,&gg,Strategy::Composed,BUDGET,8).unwrap();let mut zeros=0;let mut err=0_f64;let mut rec_err=0_f64;let mut max_pe=0_f64;
    for &si in &s{let e=[Event{source:si,delay:0,gain:1.}];let a=rf.run(&e,&r,H);let b=p.query(&m,&e).unwrap();err=err.max(error(&a,&b));max_pe=max_pe.max(peak(&a));let d=rf.distance(si);
        for (j,&ri) in r.iter().enumerate(){let rev=rf.run(&[Event{source:ri,delay:0,gain:1.}],&[si],H);
            for t in 0..H{rec_err=rec_err.max((a[t*r.len()+j]-rev[t]).abs());if t<d[ri].min(H){assert_eq!(a[t*r.len()+j],0.);assert_eq!(b[t*r.len()+j],0.);zeros+=1;}}}}
    assert!(err<1e-12&&rec_err<1e-12);if f==Fixture::Closed{assert_eq!(max_pe,0.);assert_eq!(p.stats().solves,0);}else{assert!(max_pe>0.);assert!(m.prepare(&s,&r,H,&gg,Strategy::Zero,0,8).is_err());}
    if f==Fixture::Asymmetric{for axis in [1,2]{for mode in [Strategy::Direct,Strategy::Composed,Strategy::Auto]{assert!(m.prepare(&s,&r,H,&[generator(axis)],mode,BUDGET,8).is_err());}}
        let e=[Event{source:s[0],delay:0,gain:1.}];let g=generator(1);let e2=[Event{source:g[s[0]],delay:0,gain:1.}];let ar=rf.run(&e,&r,H);let br=rf.run(&e2,&r.iter().map(|&i|g[i]).collect::<Vec<_>>(),H);assert!(error(&ar,&br)>1e-12);eprintln!("Asymmetric mirrored actual response difference={:.9e}",error(&ar,&br));}
    eprintln!("{f:?}: edges={} group={} reps={} solves={} strict zeros={} max_error={:.9e} reciprocity_error={:.9e} independent peak={:.9e}",m.edge_count(),p.stats().automorphism_group_size,p.stats().representative_pairs,p.stats().solves,zeros,err,rec_err,max_pe);
}
fn analytic(){let m=graph(Fixture::Flat);let r=(0..N).collect::<Vec<_>>();let rf=Ref::new(Fixture::Flat);let h=48;
    for (kx,ky,kz) in [(1,2,3),(3,2,1)]{let phi=(0..N).map(|i|{let(x,y,z)=xyz(i);(PI*kx as f64*(x as f64+0.5)/X as f64).cos()*(PI*ky as f64*(y as f64+0.5)/Y as f64).cos()*(PI*kz as f64*(z as f64+0.5)/Z as f64).cos()}).collect::<Vec<_>>();let lam=2.*W*((1.-(PI*kx as f64/X as f64).cos())+(1.-(PI*ky as f64/Y as f64).cos())+(1.-(PI*kz as f64/Z as f64).cos()));let omega=(1.-lam/2.).acos();
        let mut events=vec![];for i in 0..N{events.push(Event{source:i,delay:0,gain:phi[i]});events.push(Event{source:i,delay:1,gain:-omega.cos()*phi[i]});} // Q phi=2 cos(omega) phi; target u[1]=cos(omega)phi
        let a=rf.run(&events,&r,h);let b=m.direct(&r,&r,h,&events).unwrap();let exact=(0..h).flat_map(|t|phi.iter().map(move |v|v*(omega*t as f64).cos())).collect::<Vec<_>>();let ea=error(&a,&exact);let eb=error(&b,&exact);assert!(ea<1e-11&&eb<1e-11);eprintln!("3D discrete mode ({kx},{ky},{kz}) all {} values: reference error={ea:.9e}, core error={eb:.9e}",h*N);
    }}
fn bench(f:Fixture,full:bool,nq:usize){let m=graph(f);let rf=Ref::new(f);let mut s=source();let r=if full{s.truncate(2);(0..N).filter(|&p|open(f,p)).collect()}else{receiver()};let gg=gens(f);let qs=queries(&s,nq);let refs=qs.iter().map(|e|rf.run(e,&r,H)).collect::<Vec<_>>();let mut modes=if full{vec![Strategy::Direct,Strategy::Composed,Strategy::Auto]}else{vec![Strategy::Direct,Strategy::Dense,Strategy::Support,Strategy::Quotient,Strategy::Composed,Strategy::Auto]};if f==Fixture::Closed&&!full{modes.push(Strategy::Zero);}
    for rep in 0..3{for k in 0..modes.len(){let mode=modes[(k+rep)%modes.len()];let t=Instant::now();let p=black_box(m.prepare(&s,&r,H,&gg,mode,BUDGET,nq).unwrap());let ptime=t.elapsed().as_secs_f64()*1000.;let st=p.stats();let mut qtime=0.;let mut err=0_f64;for (i,q) in qs.iter().enumerate(){let t=Instant::now();let a=black_box(p.query(&m,q).unwrap());qtime+=t.elapsed().as_secs_f64()*1000.;err=err.max(error(&a,&refs[i]));}assert!(err<1e-12&&st.logical_bytes<=BUDGET);if full&&mode==Strategy::Auto{assert_eq!(st.strategy,Strategy::Direct)}
    println!("{f:?},{full},{nq},{rep},{mode:?},{:?},{},{},{},{},{},{},{},{},{},{ptime:.9},{qtime:.9},{:.9},{err:.12e}",st.strategy,s.len(),r.len(),st.automorphism_group_size,st.solves,st.representative_pairs,st.logical_bytes,st.retained_capacity_bytes,st.working_bytes_upper_bound,st.cache_build_workspace_bytes_upper_bound,ptime+qtime);}}}
fn main(){for f in [Fixture::Flat,Fixture::Aperture,Fixture::Asymmetric,Fixture::Closed]{checks(f)}analytic();println!("fixture,full_field,queries,rep,requested,chosen,sources,receivers,group,solves,representative_pairs,logical_bytes,retained_bytes,query_arrays_upper_bound,build_workspace_upper_bound,prepare_ms,query_ms,total_ms,max_abs_error");for f in [Fixture::Flat,Fixture::Aperture,Fixture::Asymmetric,Fixture::Closed]{for q in [1,8]{bench(f,false,q);}}for q in [1,8]{bench(Fixture::Aperture,true,q);}}
